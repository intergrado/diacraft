use diacraft_doc::{Document, Value};
use diacraft_sheetxml::model::held_bytes_of;
use serde_json::json;

use super::answer::cell;
use super::*;
use crate::Session;
use crate::io::formats::odgfile::flatten::{Basis, Flat, Flattened, MAX_STEPS, flatten_on};

/// A new drawing of `count` Tasks of the BPMN stencil.
fn tasks(count: u32) -> Session {
    let mut s = Session::isolated();
    s.execute("file.new", &json!({})).unwrap();
    for at in 0..count {
        let (x, y) = (f64::from(at % 20) * 1.5, f64::from(at / 20) * 1.25);
        s.execute("shape.drop", &json!({ "master": "bpmn.task", "page": 1, "x": x, "y": y })).unwrap();
    }
    s
}

/// The drawing flattened for a file of its own, and the steps that took.
fn flat(doc: &Document) -> (Flat, u64) {
    let mut work = Work::new(MAX_STEPS, u64::MAX);
    let flat = flatten_on(doc, Basis::Model, &Flattened::default(), &mut work).unwrap();
    (flat, work.steps)
}

/// The `Geometry` sections of every shape of the first page, a group before its members.
fn outlines(doc: &Document) -> Vec<Arc<Section>> {
    fn put(shape: &Shape, out: &mut Vec<Arc<Section>>) {
        out.extend(shape.sheet.sections.iter().filter(|section| section.name.as_str() == GEOMETRY).cloned());
        shape.children.iter().for_each(|child| put(child, out));
    }
    let mut out = Vec::new();
    doc.pages.get(0).unwrap().shapes.iter().for_each(|shape| put(shape, &mut out));
    out
}

/// The drawing with what `edit` leaves of each sheet of its shapes and of its masters' shapes.
fn each_sheet(doc: &Document, edit: fn(&mut Sheet)) -> Document {
    fn of(shapes: &mut diacraft_doc::ShapeList, edit: fn(&mut Sheet)) {
        for at in 0..shapes.len() {
            let shape = Arc::make_mut(shapes.get_mut(at).unwrap());
            edit(Arc::make_mut(&mut shape.sheet));
            of(&mut shape.children, edit);
        }
    }
    let mut doc = doc.clone();
    of(&mut Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes, edit);
    for at in 0..doc.masters.len() {
        of(&mut Arc::make_mut(doc.masters.get_mut(at).unwrap()).shapes, edit);
    }
    doc
}

/// The outlines of the copies are the drawing's own, where they held each member's made again. The cells of the frames are left out, for their formulas name the group on the page and so are
/// made again for each copy.
#[test]
fn the_outlines_of_three_hundred_copies_hold_little_beside_the_drawing() {
    let s = tasks(300);
    let doc = s.document().unwrap();
    let copy = each_sheet(flat(doc).0.doc.as_ref().unwrap(), |sheet| sheet.cells = Cells::new());
    let beside = held_bytes_of([doc, &copy], u64::MAX) - held_bytes_of([doc], u64::MAX);
    assert!(beside < 8_000_000, "{beside} bytes beside the drawing");
}

/// The cells of an outline are looked at once for all the shapes that hold it: a Task more takes few steps for its outlines, beside what it takes with none.
#[test]
fn a_task_more_takes_few_steps_for_its_outlines() {
    let without = |doc: &Document| each_sheet(doc, |sheet| sheet.sections.retain(|section| section.name.as_str() != GEOMETRY));
    let (few, many) = (tasks(20), tasks(40));
    let (few, many) = (few.document().unwrap(), many.document().unwrap());
    let all = (flat(many).1 - flat(few).1) / 20;
    let beside = (flat(&without(many)).1 - flat(&without(few)).1) / 20;
    assert!(all - beside < 100, "{} steps for the outlines of a Task more, of {all}", all - beside);
}

/// A copy holds the shape's own section, and for shapes that hold none one that they share: with the cells inherited, and said to be the master's.
#[test]
fn a_copy_holds_the_shapes_own_section_or_one_made_once() {
    let s = tasks(2);
    let doc = s.document().unwrap();
    let (held, _) = flat(doc);
    let (own, copies) = (outlines(doc), outlines(held.doc.as_ref().unwrap()));
    assert_eq!(own.len(), copies.len());
    let kept = own.iter().zip(&copies).filter(|(own, copy)| Arc::ptr_eq(own, copy)).count();
    assert!(kept * 10 >= own.len() * 9, "{kept} of {}", own.len());
    assert!(held.left_sections.is_empty(), "{:?}", held.left_sections);
    // The same drawing with none of them held.
    let mut bare = doc.clone();
    let page = Arc::make_mut(bare.pages.get_mut(0).unwrap());
    for at in 0..2 {
        let task = Arc::make_mut(page.shapes.get_mut(at).unwrap());
        for member in 0..task.children.len() {
            let member = Arc::make_mut(task.children.get_mut(member).unwrap());
            Arc::make_mut(&mut member.sheet).sections.retain(|section| section.name.as_str() != GEOMETRY);
        }
    }
    let (shown, _) = flat(&bare);
    let made = outlines(shown.doc.as_ref().unwrap());
    assert_eq!(made.len(), copies.len());
    assert!(!shown.left_sections.is_empty());
    let (first, second) = made.split_at(made.len() / 2);
    let shared = first.iter().zip(second).filter(|(a, b)| Arc::ptr_eq(a, b)).count();
    assert_eq!(shared, shown.left_sections.len() / 2, "each is made once for the two Tasks");
}

fn read(formula: Option<&str>, value: Option<&str>) -> Cell {
    Cell::read(formula, value, Some("IN"), None, &mut 1_000)
}

#[test]
fn a_cell_is_the_masters_when_the_file_gives_it_back_from_the_masters() {
    let formula = read(Some("Width*0.5"), Some("1"));
    let constant = read(None, Some("2"));
    let nothing = Cell::default();
    let mut faulty = read(Some("Inh"), Some("3"));
    faulty.error = Some(Arc::from("#DIV/0!"));
    let mut in_other_units = read(Some("Inh"), Some("3"));
    in_other_units.unit = Some(Arc::from("MM"));
    let mut in_no_unit = read(Some("Inh"), Some("3"));
    in_no_unit.unit = None;
    let cases = [
        (Some(read(Some("Inh"), Some("3"))), &formula, Answer::Whole),
        (Some(in_no_unit), &formula, Answer::Whole),
        (Some(read(Some("Inh"), None)), &formula, Answer::Short),
        (None, &formula, Answer::Short),
        (Some(read(Some("Width*0.5"), Some("1"))), &formula, Answer::Own),
        (Some(read(None, Some("1"))), &formula, Answer::Own),
        (Some(faulty), &formula, Answer::Own),
        (Some(in_other_units), &formula, Answer::Own),
        (Some(read(None, Some("2"))), &constant, Answer::Whole),
        (Some(read(Some("Inh"), Some("2"))), &constant, Answer::Short),
        (Some(read(Some("Inh"), None)), &constant, Answer::Short),
        (Some(read(Some("Inh"), Some("3"))), &constant, Answer::Own),
        (Some(read(None, Some("3"))), &constant, Answer::Own),
        (None, &constant, Answer::Short),
        (None, &nothing, Answer::Whole),
        (Some(Cell { value: Some(Value::from_text("1")), ..Cell::default() }), &nothing, Answer::Own),
    ];
    for (own, master, answer) in cases {
        assert_eq!(cell(own.as_ref(), master), answer, "{own:?} over {master:?}");
    }
}

/// Rows of other numbers, out of their order or of another type, and anything else a row or the section holds, make a section the shape's own.
#[test]
fn a_section_of_other_rows_is_the_shapes_own() {
    let row = |ix: u32, kind: &str| {
        let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(kind)), ..Row::default() };
        row.cells.insert(CellName::new("X"), read(Some("Inh"), Some("1")));
        Arc::new(row)
    };
    let section = |rows: &[(u32, &str)]| {
        let mut section = Section::new(GEOMETRY, Some(0));
        section.rows = rows.iter().map(|(ix, kind)| row(*ix, kind)).collect();
        section
    };
    let theirs = section(&[(1, "MoveTo"), (2, "LineTo")]);
    let judge = |own: &Section, theirs: &Section| judged(own, theirs, false, &mut Work::new(1_000, u64::MAX)).unwrap();
    assert_eq!(judge(&theirs, &theirs), Answer::Whole);
    for rows in [&[(1, "MoveTo")][..], &[(1, "MoveTo"), (3, "LineTo")], &[(1, "MoveTo"), (2, "ArcTo")]] {
        assert_eq!(judge(&section(rows), &theirs), Answer::Own, "{rows:?}");
    }
    let turned = section(&[(2, "LineTo"), (1, "MoveTo")]);
    assert_eq!(judge(&turned, &turned), Answer::Own, "rows out of their order");
    let deleted = Section { del: true, ..theirs.clone() };
    assert_eq!(judge(&deleted, &theirs), Answer::Own);
    let mut named = theirs.clone();
    Arc::make_mut(named.rows.first_mut().unwrap()).local_name = Some(Arc::from("n"));
    assert_eq!(judge(&named, &theirs), Answer::Own);
}

/// A look at a section is a step for each cell and row of it, the first time.
#[test]
fn a_look_is_counted_once() {
    let mut section = Section::new(GEOMETRY, Some(0));
    for ix in 1..=10 {
        let mut row = Row { ix: Some(ix), row_type: Some(Arc::from("LineTo")), ..Row::default() };
        row.cells.insert(CellName::new("X"), read(Some("Inh"), Some("1")));
        section.rows.push(Arc::new(row));
    }
    let section = Arc::new(section);
    let mut work = Work::new(1_000, u64::MAX);
    assert_eq!(answer(&section, &section, false, &mut work), Ok(Answer::Whole));
    assert_eq!(work.steps, 20);
    assert_eq!(answer(&section, &section, false, &mut work), Ok(Answer::Whole));
    assert_eq!(work.steps, 20);
    assert!(answer(&Arc::new(Section::clone(&section)), &section, false, &mut Work::new(5, u64::MAX)).is_err());
}

/// A flat file holds no masters: the copy for one has each outline of a Task whole, with the formulas it resolves to, and leaves none to a master.
#[test]
fn a_flat_drawing_carries_the_geometry_whole() {
    let index =
        diacraft_odg::read(&diacraft_odg::write_with(tasks(0).document().unwrap(), None, &Default::default()).unwrap().bytes, &Default::default());
    let index = index.unwrap().1.index;
    let s = tasks(20);
    let doc = s.document().unwrap();
    let inherited = |copy: &Document| {
        let cells = |section: &Section| section.rows.iter().flat_map(|row| row.cells.values()).any(|cell| cell.formula == FormulaSlot::Inherit);
        outlines(copy).iter().filter(|section| cells(section)).count()
    };
    let flat =
        |flat_file: bool| flatten_on(doc, Basis::File(&index, flat_file, None), &Flattened::default(), &mut Work::new(MAX_STEPS, u64::MAX)).unwrap();
    let (whole, package) = (flat(true), flat(false));
    let (of_whole, of_package) = (whole.doc.unwrap(), package.doc.unwrap());
    assert_eq!((outlines(&of_whole).len(), inherited(&of_whole), whole.left_sections.len()), (outlines(doc).len(), 0, 0));
    assert!(inherited(&of_package) >= 20, "{} outlines of a package are the masters'", inherited(&of_package));
}

/// An outline that follows the size of its shape alone is told from one that another cell shows, hides or moves. Each is looked at once.
#[test]
fn an_outline_that_other_cells_draw_is_told_from_one_that_follows_the_size() {
    let section = |formulas: &[&str]| {
        let mut section = Section::new(GEOMETRY, Some(0));
        for (at, formula) in formulas.iter().enumerate() {
            let mut row = Row { ix: Some(u32::try_from(at + 1).unwrap()), ..Row::default() };
            row.cells.insert(CellName::new("X"), Cell::read(Some(formula), Some("0"), None, None, &mut 1_000));
            section.rows.push(Arc::new(row));
        }
        Arc::new(section)
    };
    let mut work = Work::new(MAX_STEPS, u64::MAX);
    for of_the_size in [&["Width*0.5", "MIN(Height,width)*-1", "50%"][..], &[], &["Inh"]] {
        assert!(!work.is_drawn_by_other_cells(&section(of_the_size)).unwrap(), "{of_the_size:?}");
    }
    for others in ["Sheet.5!Prop.Kind=1", "Prop.Kind", "Scratch.X1+Width", "NOT(Sheet.5!User.Shown)", "LineWeight", "Width+", "Sheet.5!Width"] {
        assert!(work.is_drawn_by_other_cells(&section(&["Width*0.5", others])).unwrap(), "{others}");
    }
    let one = section(&["Width*0.5", "Prop.Kind"]);
    work.is_drawn_by_other_cells(&one).unwrap();
    let steps = work.steps;
    work.is_drawn_by_other_cells(&one).unwrap();
    assert_eq!(work.steps, steps);
}
