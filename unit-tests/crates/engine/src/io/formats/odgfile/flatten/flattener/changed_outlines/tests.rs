use diacraft_doc::{Cell, CellName, ShapeList};
use diacraft_odg::{ShapeIndex, WriteOptions};
use serde_json::json;

use super::*;
use crate::Session;
use crate::io::formats::odgfile::flatten::{Basis, Flat, Flattened, MAX_STEPS, flatten_on};

/// A new drawing of two Tasks of the BPMN stencil, each a group of shapes that stand for the shapes of its master.
fn drawing() -> Document {
    let mut s = Session::isolated();
    s.execute("file.new", &json!({})).unwrap();
    for x in [1.0, 3.0] {
        s.execute("shape.drop", &json!({ "master": "bpmn.task", "page": 1, "x": x, "y": 2.0 })).unwrap();
    }
    Document::clone(s.document().unwrap())
}

fn flatten(doc: &Document, basis: Basis<'_>) -> Flat {
    flatten_on(doc, basis, &Flattened::default(), &mut Work::new(MAX_STEPS, u64::MAX)).unwrap()
}

/// The drawing written as an `.odg` of its own and read: what a person opens.
fn opened(doc: &Document) -> (Document, ShapeIndex) {
    let flat = flatten(doc, Basis::Model);
    let options =
        WriteOptions { left_sections: Arc::clone(&flat.left_sections), group_figures: Arc::clone(&flat.figures), ..WriteOptions::default() };
    let written = diacraft_odg::write_with(flat.doc.as_ref().unwrap(), None, &options).unwrap();
    let (doc, report) = diacraft_odg::read(&written.bytes, &Default::default()).unwrap();
    (doc, report.index)
}

/// The shapes of the first page that hold no shape themselves.
fn leaves(doc: &Document) -> Vec<Arc<Shape>> {
    shapes_of(&doc.pages.get(0).unwrap().shapes).into_iter().filter(|shape| shape.children.is_empty()).cloned().collect()
}

fn inherits(shape: &Shape) -> bool {
    let sections = shape.sheet.sections.iter().filter(|section| section.name.as_str() == GEOMETRY);
    sections.flat_map(|section| section.rows.iter()).flat_map(|row| row.cells.values()).any(|cell| cell.formula == FormulaSlot::Inherit)
}

/// Changes the first shape of `list`, or of a group in it, that `is` says, as `edit` does.
fn edit(list: &mut ShapeList, is: &dyn Fn(&Shape) -> bool, change: &dyn Fn(&mut Shape)) -> Option<u32> {
    for at in 0..list.len() {
        let shape = list.get_mut(at)?;
        if is(shape) {
            let shape = Arc::make_mut(shape);
            change(shape);
            return Some(shape.id);
        }
        if !shape.children.is_empty()
            && let Some(id) = edit(&mut Arc::make_mut(shape).children, is, change)
        {
            return Some(id);
        }
    }
    None
}

fn edit_page(doc: &mut Document, is: &dyn Fn(&Shape) -> bool, change: &dyn Fn(&mut Shape)) -> u32 {
    edit(&mut Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes, is, change).unwrap()
}

fn set(name: &'static str, value: &'static str) -> impl Fn(&mut Shape) {
    move |shape| {
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), Cell::read(None, Some(value), None, None, &mut 100));
    }
}

/// The shapes with no shapes in them that the save gives the writer otherwise than the drawing holds them.
fn made_anew(doc: &Document, index: &ShapeIndex, was: &Document) -> Vec<Arc<Shape>> {
    let Some(copy) = flatten(doc, Basis::File(index, false, Some(was))).doc else { return Vec::new() };
    leaves(doc).iter().zip(leaves(&copy)).filter(|(own, copy)| !Arc::ptr_eq(own, copy)).map(|(_, copy)| copy).collect()
}

/// Takes the outlines out of a shape, which then shows its master's.
fn hold_none(shape: &mut Shape) {
    Arc::make_mut(&mut shape.sheet).sections.retain(|section| section.name.as_str() != GEOMETRY);
}

/// A shape of the first master with no shape in it and an outline of more than two rows, one with a formula in its `X`, and the number of that outline.
fn drawn_member(doc: &Document) -> (u32, Option<u32>) {
    let by_formula = |row: &Arc<Row>| row.cells.get("X").is_some_and(|x| matches!(x.formula, FormulaSlot::Local(_)));
    let shapes = shapes_of(&doc.masters.get(0).unwrap().shapes);
    let drawn = shapes.into_iter().filter(|shape| shape.children.is_empty()).find_map(|shape| {
        let mut outlines = shape.sheet.sections.iter().filter(|section| section.name.as_str() == GEOMETRY);
        Some((shape.id, outlines.find(|section| section.rows.len() > 2 && section.rows.iter().any(by_formula))?.ix))
    });
    drawn.unwrap()
}

fn outline(shape: &Shape, ix: Option<u32>) -> &Arc<Section> {
    shape.sheet.sections.iter().find(|section| section.name.as_str() == GEOMETRY && section.ix == ix).unwrap()
}

/// The two Tasks opened from a file in which the member of the first that stands for [`drawn_member`] holds none of its outline, and that member's `ID`.
fn opened_with_a_bare_member() -> (Document, ShapeIndex, u32) {
    let mut doc = drawing();
    let (of, _) = drawn_member(&doc);
    let id = edit_page(&mut doc, &|shape| shape.master_shape == Some(of), &hold_none);
    let (was, index) = opened(&doc);
    let member = leaves(&was).into_iter().find(|shape| shape.id == id).unwrap();
    assert!(!member.sheet.sections.iter().any(|section| section.name.as_str() == GEOMETRY), "the file says that it holds none");
    (was, index, id)
}

/// The outlines of an opened drawing are their masters', and so they stay whatever of a shape changes: a save gives the writer the shape's own, with the values the shape has.
#[test]
fn a_shape_of_the_file_keeps_its_outline_inherited_when_its_frame_is_another() {
    let (was, index) = opened(&drawing());
    let theirs = leaves(&was).iter().filter(|shape| inherits(shape)).count();
    assert!(theirs >= 10, "{theirs} outlines are the masters'");
    assert!(made_anew(&was, &index, &was).is_empty());
    let edits = [("PinX", "9"), ("FillForegnd", "#ff0000"), ("Width", "9"), ("Height", "9"), ("Rounding", "0.1"), ("FlipX", "1"), ("Angle", "1")];
    for (name, value) in edits {
        let mut doc = was.clone();
        edit_page(&mut doc, &inherits, &set(name, value));
        assert!(made_anew(&doc, &index, &was).iter().all(|copy| inherits(copy)), "{name}: an outline of it is no longer the master's");
    }
}

/// A shape that holds none of its outline has no values for the writer to draw. Once its frame, or a group round it, is another, it is given what it shows, each cell inherited, and the save knows
/// that the shape leaves it to its master.
#[test]
fn a_shape_that_holds_no_outline_is_given_what_it_shows_once_its_frame_is_another() {
    let (was, index, id) = opened_with_a_bare_member();
    assert!(made_anew(&was, &index, &was).is_empty());
    let is_it = |shape: &Shape| shape.id == id;
    let holds_it = |shape: &Shape| shape.has_members() && shapes_of(&shape.children).iter().any(|member| member.id == id);
    type Holds<'a> = &'a dyn Fn(&Shape) -> bool;
    let edits: [(&str, &str, Holds<'_>); 6] = [
        ("Width", "9", &is_it),
        ("Height", "9", &is_it),
        ("Rounding", "0.1", &is_it),
        ("FlipX", "1", &is_it),
        ("Angle", "1", &is_it),
        ("FlipX", "1", &holds_it),
    ];
    for (name, value, of) in edits {
        let mut doc = was.clone();
        edit_page(&mut doc, of, &set(name, value));
        let made = made_anew(&doc, &index, &was);
        assert_eq!(made.iter().map(|shape| shape.id).collect::<Vec<_>>(), [id], "{name}");
        assert!(made.iter().all(|copy| inherits(copy)), "{name}: the outline it is given is the master's");
        let left = flatten(&doc, Basis::File(&index, false, Some(&was))).left_sections;
        assert!(!left.is_empty() && left.iter().all(|(_, shape, _)| *shape == id), "{name}: {left:?} of {id}");
    }
}

/// Each outline of the master's is a step for every shape of a group that was edited, also where another shape asked for its answer.
#[test]
fn every_outline_looked_at_is_counted() {
    let (was, index, id) = opened_with_a_bare_member();
    let steps = |doc: &Document| flatten(doc, Basis::File(&index, false, Some(&was))).steps;
    let mut doc = was.clone();
    let other = edit_page(&mut doc, &|shape| shape.has_members() && !shape.children.iter().any(|member| member.id == id), &set("PinX", "9"));
    let group = doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == other).unwrap();
    let outlines: usize =
        shapes_of(&group.children).iter().map(|shape| shape.sheet.sections.iter().filter(|s| s.name.as_str() == GEOMETRY).count()).sum();
    let more = steps(&doc) - steps(&was);
    assert!(outlines >= 20 && more >= 2 * outlines as u64, "{more} steps more for {outlines} outlines of the shapes and as many of the master's");
}

/// An outline of which the shape holds one cell is no outline without its master's: the writer is given both, with the formula of the shape's own, and in the next save too.
#[test]
fn an_outline_of_which_a_shape_holds_a_part_is_merged_with_its_masters() {
    let (was, index, id) = opened_with_a_bare_member();
    let (of, ix) = drawn_member(&was);
    let master = shapes_of(&was.masters.get(0).unwrap().shapes).into_iter().find(|shape| shape.id == of).unwrap();
    let theirs = Arc::clone(outline(master, ix));
    let key = theirs.rows.get(1).unwrap().ix;
    let mut doc = was.clone();
    edit_page(&mut doc, &|shape| shape.id == id, &|shape| {
        let mut row = Row { ix: key, ..Row::default() };
        row.cells.insert(CellName::new("X"), Cell::read(Some("Width*0.3125"), Some("0.3"), None, None, &mut 100));
        let mut section = Section::new(GEOMETRY, ix);
        section.rows.push(Arc::new(row));
        Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(section));
    });
    let made = made_anew(&doc, &index, &was);
    let [copy] = made.as_slice() else { panic!("{} shapes", made.len()) };
    let whole = outline(copy, ix);
    assert_eq!(
        whole.rows.iter().map(|row| (row.ix, row.cells.len())).collect::<Vec<_>>(),
        theirs.rows.iter().map(|row| (row.ix, row.cells.len())).collect::<Vec<_>>()
    );
    assert_eq!(whole.rows.get(1).unwrap().cells.get("X").unwrap().formula.text(), Some("Width*0.3125"));
    // What the shape holds is a part still once the file has the whole.
    let part = leaves(&doc).into_iter().find(|shape| shape.id == id).unwrap();
    let mut work = Work::new(MAX_STEPS, u64::MAX);
    let mut is_a_part = |was: Option<&Arc<Section>>| super::is_a_part(outline(&part, ix), Some(&theirs), was, &mut work).unwrap();
    assert!(is_a_part(None) && is_a_part(Some(whole)));
    assert!(!is_a_part(Some(outline(&part, ix))), "an outline that the file has so is all that the shape has");
}

/// The masters' shapes whose outlines are others are known, and every shape that stands for one and holds no outline is given the new one; a master with another word is no change.
#[test]
fn the_shapes_of_a_changed_master_are_given_its_outline_as_it_is_now() {
    let (was, index, id) = opened_with_a_bare_member();
    let (of, ix) = drawn_member(&was);
    let mut work = Work::new(MAX_STEPS, u64::MAX);
    let changed = |doc: &Document, work: &mut Work| changed_masters(doc, Some(&was), work).unwrap();
    assert_eq!((changed(&was, &mut work), work.steps), (ChangedMasters::new(), 0));
    let other = |change: &dyn Fn(&mut Shape)| {
        let mut doc = was.clone();
        let master = Arc::make_mut(doc.masters.get_mut(0).unwrap());
        edit(&mut master.shapes, &|shape| shape.id == of, change).unwrap();
        (master.id, doc)
    };
    let (_, doc) = other(&set("LineWeight", "0.5"));
    assert_eq!(changed(&doc, &mut work), ChangedMasters::new());
    // A formula in the place of a formula, as a person types one: the cell keeps its unit. (Over a constant it would be none that the other Task inherits, which holds the constant itself.)
    let theirs = shapes_of(&was.masters.get(0).unwrap().shapes).into_iter().find(|shape| shape.id == of).unwrap();
    let is_formula = |row: &Arc<Row>| row.cells.get("X").is_some_and(|x| matches!(x.formula, FormulaSlot::Local(_)));
    let at = outline(theirs, ix).rows.iter().position(is_formula).unwrap();
    let number = |cell: &Cell| cell.value.as_ref().unwrap().number().unwrap();
    let value = (number(theirs.sheet.cell("Width").unwrap()) * 0.3125).to_string();
    let (master, doc) = other(&|shape| {
        let sheet = Arc::make_mut(&mut shape.sheet);
        let section = sheet.sections.iter_mut().find(|section| section.name.as_str() == GEOMETRY && section.ix == ix).unwrap();
        let x = Arc::make_mut(Arc::make_mut(section).rows.get_mut(at).unwrap()).cells.get_mut("X").unwrap();
        let typed = Cell::read(Some("Width*0.3125"), Some(&value), x.unit.as_deref(), None, &mut 100);
        *x = typed;
    });
    assert_eq!(changed(&doc, &mut work), ChangedMasters::from([(master, of)]));
    assert_eq!(changed_masters(&doc, None, &mut work), Ok(ChangedMasters::new()));
    let made = made_anew(&doc, &index, &was);
    assert_eq!(made.iter().map(|shape| shape.id).collect::<Vec<_>>(), [id], "the other Task holds the outline, with cells that inherit the formula");
    assert!(made.iter().all(|copy| inherits(copy)));
    let (x, width) = (number(outline(&made[0], ix).rows.get(at).unwrap().cells.get("X").unwrap()), number(made[0].sheet.cell("Width").unwrap()));
    assert!((x - width * 0.3125).abs() < 1e-6, "{x} of {width}");
}

/// A drawing that was read from a file and is written as a file of its own says its masters' outlines in a few words again: a shape that holds none of its own is given what it shows.
#[test]
fn a_shape_read_from_a_file_is_written_into_a_new_one_as_a_new_shape_is() {
    let (mut doc, _) = opened(&drawing());
    let id = edit_page(&mut doc, &inherits, &hold_none);
    let flat = flatten(&doc, Basis::Model);
    let left: Vec<u32> = flat.left_sections.iter().map(|(_, shape, _)| *shape).collect();
    assert!(!left.is_empty() && left.iter().all(|shape| *shape == id), "{left:?} of {id}");
    let copy = leaves(flat.doc.as_ref().unwrap()).into_iter().find(|shape| shape.id == id).unwrap();
    assert!(inherits(&copy));
}
