//! **A shape of a master that says the formulas of its frame are the master's**, read. Every file is written by hand from the vectors, and most are read beside
//! the same file with the formulas in `cells`: the two read as one drawing but for the slot of the formulas.

mod another_program;
mod hostile;
mod lost_links;
mod near_the_precision;
mod turned_elsewhere;
pub(crate) mod two_members;

use diacraft_doc::{CellAddr, Document, FormulaSlot, Owner, Resolver, Shape, ShapeRef, SheetRef};
use diacraft_odg::ReadReport;
use two_members::{Form, PATH_AS_WRITTEN, SEVEN, TwoMembers, member};

use crate::support::drawing::Drawing;

/// The cells of a frame, in the order of the item.
const FRAME: [&str; 9] = ["PinX", "PinY", "LocPinX", "LocPinY", "Width", "Height", "Angle", "FlipX", "FlipY"];

/// What stands in the place of the formula of a cell.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Slot {
    Inherited,
    Number,
    Own(String),
}

/// The frame of a shape: each cell it holds, with its slot and its value.
fn frame(shape: &Shape) -> Vec<(&'static str, Slot, f64)> {
    let held = |name: &'static str| {
        let cell = shape.sheet.cells.get(name)?;
        let slot = match &cell.formula {
            FormulaSlot::Inherit => Slot::Inherited,
            FormulaSlot::Absent => Slot::Number,
            FormulaSlot::Local(formula) => Slot::Own(formula.source.to_string()),
            FormulaSlot::NoFormula => Slot::Own("No Formula".to_owned()),
        };
        let value = cell.value.as_ref().and_then(diacraft_doc::Value::number).unwrap_or(f64::NAN);
        // Two millionths of an inch are past what the markup's hundredths of a millimetre tell apart.
        Some((name, slot, (value * 1e5).round() / 1e5))
    };
    FRAME.into_iter().filter_map(held).collect()
}

/// The six cells of a frame that inherit, with these values.
fn inherited(values: [f64; 6]) -> Vec<(&'static str, Slot, f64)> {
    FRAME.into_iter().zip(values).map(|(name, value)| (name, Slot::Inherited, value)).collect()
}

/// `frame` with this slot in the place of that of the cells `names`.
fn with(mut frame: Vec<(&'static str, Slot, f64)>, names: &[&str], slot: &Slot) -> Vec<(&'static str, Slot, f64)> {
    for (name, held, _) in &mut frame {
        if names.contains(name) {
            held.clone_from(slot);
        }
    }
    frame
}

/// The numbers of the two warnings an item can give.
fn warned(report: &ReadReport) -> (u64, u64) {
    let of = |class: &str| report.warning_counts.get(class).copied().unwrap_or(0);
    (of("diacraft_stale"), of("diacraft_tier2_unreadable"))
}

/// Reads the drawing in both forms, and holds the item's to the long form's: the shapes are the same, but that a cell whose formula the long form has from the master inherits.
fn read_in_both(drawing: &TwoMembers) -> (Document, ReadReport) {
    let ((doc, report), (long, of_long)) = (drawing.read(Form::Item), drawing.read(Form::Long));
    for at in 0..drawing.members.len() {
        let (is, was) = (member(&doc, at), member(&long, at));
        assert_eq!((is.id, is.master, is.master_shape), (was.id, was.master, was.master_shape));
        for (name, cell) in &was.sheet.cells {
            let held = is.sheet.cells.get(name.as_str()).unwrap_or_else(|| panic!("{name:?} of {} is missing", was.id));
            assert_eq!((&held.value, &held.unit, &held.error), (&cell.value, &cell.unit, &cell.error), "{name:?} of {}", was.id);
            let of_the_master = matches!(cell.formula, FormulaSlot::Local(_)) && FRAME.contains(&name.as_str());
            if of_the_master && held.formula == FormulaSlot::Inherit {
                continue;
            }
            assert_eq!(held.formula, cell.formula, "{name:?} of {}", was.id);
        }
        assert_eq!(is.sheet.cells.len(), was.sheet.cells.len());
        assert_eq!(is.sheet.sections, was.sheet.sections);
    }
    assert_eq!(warned(&report), warned(&of_long));
    (doc, report)
}

/// The text of the formula that a cell of the member at `at` has, its own or its master's.
fn formula(doc: &Document, at: usize, name: &str) -> String {
    let page = Owner::Page(doc.pages.get(0).unwrap().id);
    let path = ShapeRef { owner: page, path: vec![0, u32::try_from(at).unwrap()] };
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(path), &CellAddr::direct(name)).expect("the cell");
    found.formula.cell.and_then(|cell| cell.formula.text()).unwrap_or_default().to_owned()
}

/// `n` members that have the formulas of their frames from the master, each with a place of its own.
pub(crate) fn many(n: usize) -> Drawing {
    drawing_of(n, PATH_AS_WRITTEN)
}

/// `n` members whose link went with an outline that another program changed: each has the formulas itself.
#[cfg(target_os = "linux")]
pub(crate) fn many_that_lost_their_link(n: usize) -> Drawing {
    drawing_of(n, &PATH_AS_WRITTEN.replacen("21600", "21000", 1))
}

fn drawing_of(n: usize, path: &str) -> Drawing {
    let mut drawing = TwoMembers::new();
    let eleven = drawing.members.get(1).unwrap().clone();
    drawing.members.truncate(1);
    for at in 0..n {
        let item = eleven.item.replace("c.PinX=1.7", &format!("c.PinX=1.7000{:05}1", at));
        drawing.members.push(two_members::Member { id: 11 + u32::try_from(at).unwrap(), item, path: path.to_owned(), ..eleven.clone() });
    }
    drawing.drawing(Form::Item)
}

/// V207.
#[test]
fn a_member_inherits_the_formulas_of_its_frame_and_has_its_values() {
    let (doc, report) = read_in_both(&TwoMembers::new());
    assert_eq!(frame(member(&doc, 0)), inherited([1.0, 0.5, 1.0, 0.5, 2.0, 1.0]));
    assert_eq!(frame(member(&doc, 1)), inherited([1.7, 0.7, 0.0, 0.0, 0.2, 0.2]));
    assert_eq!(formula(&doc, 1, "PinX"), "Sheet.6!Width-0.3");
    assert_eq!(formula(&doc, 0, "LocPinX"), "Width*0.5");
    assert_eq!(warned(&report), (0, 0), "{:?}", report.warnings);
}

/// A turn and a flip for which the shape holds no cell have no token, and none is made. The master's formulas for them are in its stamp.
#[test]
fn a_cell_of_the_master_that_no_token_names_is_the_markups() {
    let turns = [two_members::cell("Angle", "0", "GUARD(0 deg)"), two_members::cell("FlipX", "0", "GUARD(0)")].concat();
    let mut drawing = TwoMembers::new().with(1, |m| m.item = m.item.replace(two_members::SEVEN, "2fba6a6dd4e4e478"));
    drawing.master = two_members::master(&(two_members::seventh("Sheet.6!Width-0.3") + &turns));
    let (doc, report) = read_in_both(&drawing);
    assert_eq!(frame(member(&doc, 1)), inherited([1.7, 0.7, 0.0, 0.0, 0.2, 0.2]));
    assert_eq!(warned(&report), (0, 0));
    // Another program flips the member, which is the markup's to say.
    let flipped = drawing.with(1, |m| m.geometry = r#" draw:mirror-horizontal="true""#.to_owned());
    let (doc, _) = read_in_both(&flipped);
    assert!(frame(member(&doc, 1)).contains(&("FlipX", Slot::Number, 1.0)), "{:?}", frame(member(&doc, 1)));
}

/// The unit of a cell that an item names is said as that of any other: by the markup, and by the list of units over it.
#[test]
fn a_unit_of_a_named_cell_is_the_lists() {
    let (doc, _) = TwoMembers::new().with(1, |m| m.more = r#" diacraft:units="Width=IN PinY=PT LocPinX=-""#.to_owned()).read(Form::Item);
    let units = ["PinX", "PinY", "LocPinX", "Width", "Height"].map(|name| member(&doc, 1).sheet.cells.get(name).unwrap().unit.clone());
    assert_eq!(
        units.map(|unit| unit.map(|unit| unit.to_string())),
        [Some("CM"), Some("PT"), None, Some("IN"), Some("CM")].map(|unit| unit.map(str::to_owned))
    );
}

/// What the data carries of a cell wins over a token of its name, and what it says is gone stands behind one.
#[test]
fn a_cell_of_the_shapes_own_wins_over_a_token() {
    let typed = r#"<Cell N="Width" V="0.2" F="GUARD(0.2)"/><Cell N="Height" V="0.25"/>"#;
    let drawing = TwoMembers::new().with(1, |m| {
        m.own = typed.to_owned();
        m.item = m.item.replace(" c.Height=0.2", "");
        (m.at[3], m.written) = (0.635, Some((1.8, 0.775)));
    });
    let (doc, report) = drawing.read(Form::Item);
    let held = frame(member(&doc, 1));
    assert_eq!(held.get(4), Some(&("Width", Slot::Own("GUARD(0.2)".to_owned()), 0.2)));
    assert_eq!(held.get(5), Some(&("Height", Slot::Number, 0.25)));
    assert_eq!(warned(&report), (0, 0), "{:?}", report.warnings);
    // The names of the item among those that are gone.
    let gone = TwoMembers::new().with(1, |m| m.more = r#" diacraft:gone="c.PinX c.LocPinX c.Height""#.to_owned());
    let (doc, _) = gone.read(Form::Item);
    assert_eq!(frame(member(&doc, 1)), inherited([1.7, 0.7, 0.0, 0.0, 0.2, 0.2]));
}

/// A shape at the top level of a page stands for its master's one shape. The markup says its place, and the place of its pin follows a size that another program gave it.
#[test]
fn an_instance_at_the_top_level_has_its_masters_frame() {
    let one = [two_members::cell("LocPinX", "2", "Width*1"), two_members::cell("LocPinY", "0", "Height*0")].concat();
    let sizes = r#"<diacraft:Cell N="Width" V="2"/><diacraft:Cell N="Height" V="1"/>"#;
    let mut drawing = TwoMembers::new();
    drawing.members.truncate(1);
    drawing.master = format!(
        r#"<diacraft:master id="1" name="Box"><diacraft:shape id="5" type="Shape"><diacraft:sheet>{sizes}{one}</diacraft:sheet></diacraft:shape></diacraft:master>"#
    );
    let drawing = drawing.with(0, |m| {
        m.link = r#"diacraft:master="1""#.to_owned();
        m.item = "1 m.82b5197b8dfb51db c.LocPinX=2 c.LocPinY=0".to_owned();
        m.written = None;
    });
    let read = |drawing: &TwoMembers| {
        let mut file = drawing.drawing(Form::Item);
        file.pages = file.pages.replace(r#"<draw:g draw:name="Box">"#, "").replace("</draw:g>", "");
        file.read()
    };
    let (doc, report) = read(&drawing);
    let shape = crate::support::drawing::shape(&doc, 0, 0);
    let held = frame(shape);
    assert_eq!((held.first(), held.get(4)), (Some(&("PinX", Slot::Number, 5.0)), Some(&("Width", Slot::Number, 2.0))));
    assert_eq!((held.get(2), held.get(3)), (Some(&("LocPinX", Slot::Inherited, 2.0)), Some(&("LocPinY", Slot::Inherited, 0.0))));
    assert_eq!(warned(&report), (0, 0), "{:?}", report.warnings);
    // Made 3 in wide from its left side.
    let (doc, _) = read(&drawing.with(0, |m| m.at[2] = 7.62));
    let held = frame(crate::support::drawing::shape(&doc, 0, 0));
    assert_eq!((held.first(), held.get(4)), (Some(&("PinX", Slot::Number, 6.0)), Some(&("Width", Slot::Number, 3.0))));
    assert_eq!(held.get(2), Some(&("LocPinX", Slot::Inherited, 3.0)));
}

/// A member of an instance that is in an instance of another master stands for the shape of the nearest one.
#[test]
fn a_member_stands_for_the_shape_of_the_nearest_instance() {
    let other = |id: u32, cells: &str| format!(r#"<diacraft:shape id="{id}" type="Shape"><diacraft:sheet>{cells}</diacraft:sheet></diacraft:shape>"#);
    let mut file = TwoMembers::new().drawing(Form::Item);
    let second = format!(
        r#"<diacraft:master id="2" name="Outer"><diacraft:shape id="5" type="Group">{}{}</diacraft:shape></diacraft:master><diacraft:group page="page1" name="Outer" id="20" master="2"/>"#,
        other(6, &two_members::seventh("Sheet.7!Width-9")),
        other(7, &two_members::seventh("Sheet.6!Width-8"))
    );
    let (_, document) = file.files.first_mut().unwrap();
    let text = String::from_utf8(document.clone()).unwrap();
    // The entries of the groups stand behind the masters.
    let (masters, entry) = text.split_once("<diacraft:group ").unwrap();
    let (second_master, second_entry) = second.split_once("<diacraft:group ").unwrap();
    *document = format!("{masters}{second_master}<diacraft:group {second_entry}<diacraft:group {entry}").into_bytes();
    file.pages = file
        .pages
        .replace(r#"<draw:g draw:name="Box">"#, r#"<draw:g draw:name="Outer"><draw:g draw:name="Box">"#)
        .replace("</draw:g>", "</draw:g></draw:g>");
    let (doc, report) = file.read();
    let outer = crate::support::drawing::shape(&doc, 0, 0);
    assert_eq!((outer.id, outer.master), (20, Some(2)));
    let inner = outer.children.get(0).unwrap();
    assert_eq!((inner.id, inner.master), (9, Some(1)));
    assert_eq!(frame(inner.children.get(0).unwrap()), inherited([1.0, 0.5, 1.0, 0.5, 2.0, 1.0]));
    assert_eq!(frame(inner.children.get(1).unwrap()), inherited([1.7, 0.7, 0.0, 0.0, 0.2, 0.2]));
    assert_eq!(warned(&report), (0, 0), "{:?}", report.warnings);
}

/// A file made before the rule carries the formulas as the shapes' own, and reads as it did.
#[test]
fn a_file_that_carries_the_formulas_has_them_as_the_shapes_own() {
    let (doc, report) = TwoMembers::new().read(Form::Long);
    let held = frame(member(&doc, 1));
    assert_eq!(held.first(), Some(&("PinX", Slot::Own("Sheet.10!Width-0.3".to_owned()), 1.7)));
    assert_eq!(held.get(4), Some(&("Width", Slot::Own("GUARD(0.2)".to_owned()), 0.2)));
    assert_eq!(warned(&report), (0, 0));
}

/// The formulas are held once: a member more costs its cells, and no formula. One whose data says its whole frame costs what says it too.
#[test]
fn a_member_more_costs_no_formula() {
    let work = |form: Form, members: usize| {
        let mut drawing = TwoMembers::new();
        let eleven = drawing.members.get(1).unwrap().clone();
        for at in 1..members {
            drawing.members.push(two_members::Member { id: 11 + u32::try_from(at).unwrap(), ..eleven.clone() });
        }
        drawing.read(form).1.work
    };
    let (few, many) = (work(Form::Item, 10), work(Form::Item, 110));
    assert_eq!(few.formula_nodes, many.formula_nodes);
    let (few_long, many_long) = (work(Form::Long, 10), work(Form::Long, 110));
    let (each, each_long) = ((many.items - few.items) / 100, (many_long.items - few_long.items) / 100);
    assert!(each + 30 < each_long, "{each} items a member, and {each_long} one that says its frame");
}

/// What a member's data says of its frame stands in the place of what the markup gave, and costs no other cell. The places that it notes cost what holds them, and no step for each axis.
#[test]
fn a_members_frame_costs_no_second_cell() {
    const MORE: u64 = 100;
    let each = |change: fn(&mut two_members::Member)| {
        let items = |members: u32| {
            let mut drawing = TwoMembers::new().with(1, change);
            let eleven = drawing.members.get(1).unwrap().clone();
            drawing.members.extend((1..members).map(|at| two_members::Member { id: 11 + at, ..eleven.clone() }));
            drawing.read(Form::Item).1.work.items
        };
        (items(110) - items(10)) / MORE
    };
    let whole = each(|_| ());
    let one_cell = each(|m| m.item = format!("1 m.{SEVEN} c.PinX=1.7"));
    assert!(whole - one_cell < 5 * 4, "{} items for five cells more, whose places in the sheet are charged already", whole - one_cell);
    let nowhere = each(|m| m.written = None);
    assert!(whole - nowhere < 14, "{} items for the places of a member", whole - nowhere);
}
