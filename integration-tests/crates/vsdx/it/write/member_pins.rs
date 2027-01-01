//! A grouped instance is written with its local pin. A program that works no formulas out, LibreOffice Draw among them, takes a `LocPinX` or `LocPinY`
//! that a member does not hold as 0, although the member's `PinX` and `Width` are its own, and draws the part half its size off.

use std::collections::BTreeMap;

use diacraft_doc::{Cell, CellName, Document, FormulaSlot, RawNode, Shape};
use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder};
use diacraft_vsdx::{OriginalBytes, WriteOptions, Written, read, write_with};

const PAGE_XML: &str = concat!("/vis", "io/pages/page1.xml");

/// Master 1: one box of 1.5 by 1 with its local pin at the middle, as a file of a drawing program holds it.
const BOX: &str = r#"<Shape ID="5" Type="Shape"><Cell N="PinX" V="0.75" U="IN"/><Cell N="PinY" V="0.5" U="IN"/><Cell N="Width" V="1.5" U="IN"/><Cell N="Height" V="1" U="IN"/><Cell N="LocPinX" V="0.75" U="IN" F="Width*0.5"/><Cell N="LocPinY" V="0.5" U="IN" F="Height*0.5"/></Shape>"#;

/// Master 2: a group of two parts, the first with its local pin in millimetres.
const PAIR: &str = r#"<Shape ID="5" Type="Group"><Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="2"/><Cell N="Height" V="2"/><Shapes><Shape ID="6" Type="Shape"><Cell N="PinX" V="0.5"/><Cell N="PinY" V="0.5"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="12.7" U="MM" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/></Shape><Shape ID="7" Type="Shape"><Cell N="LocPinX" V="0.25" F="Width*0.25"/><Cell N="LocPinY" V="0.25" F="Height*0.25"/></Shape></Shapes></Shape>"#;

/// Page 1. Shape 1 is an instance on the page itself. Shape 2 is a group made of parts: 3 (an instance, its pin and size its own), 4 (a local pin of its own for
/// `LocPinX`), 5 (no master), 6 (a group with 7, an instance with `PinY` alone, two levels down) and 10 (an instance with no pin or size of its own). Shape 8 is an
/// instance of the group master: its member 9 holds a width, its member 11 holds nothing.
const SHAPES: &str = concat!(
    r#"<Shape ID="1" Type="Shape" Master="1"><Cell N="PinX" V="2"/><Cell N="PinY" V="2"/></Shape>"#,
    r#"<Shape ID="2" Type="Group"><Cell N="PinX" V="5"/><Cell N="PinY" V="5"/><Cell N="Width" V="4"/><Cell N="Height" V="4"/><Cell N="LocPinX" V="2"/><Cell N="LocPinY" V="2"/><Shapes>"#,
    r#"<Shape ID="3" Type="Shape" Master="1"><Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="1.5"/><Cell N="Height" V="1"/></Shape>"#,
    r#"<Shape ID="4" Type="Shape" Master="1"><Cell N="PinX" V="2"/><Cell N="LocPinX" V="0.15" U="IN" F="Width*0.1"/></Shape>"#,
    r#"<Shape ID="5" Type="Shape"><Cell N="PinX" V="1"/></Shape>"#,
    r#"<Shape ID="6" Type="Group"><Cell N="PinX" V="3"/><Cell N="PinY" V="3"/><Shapes><Shape ID="7" Type="Shape" Master="1"><Cell N="PinY" V="1"/></Shape></Shapes></Shape>"#,
    r##"<Shape ID="10" Type="Shape" Master="1"><Cell N="FillForegnd" V="#ff0000"/></Shape>"##,
    r#"</Shapes></Shape>"#,
    r#"<Shape ID="8" Type="Group" Master="2"><Cell N="PinX" V="8"/><Cell N="PinY" V="5"/><Shapes><Shape ID="9" MasterShape="6"><Cell N="Width" V="3"/></Shape><Shape ID="11" MasterShape="7"/></Shapes></Shape>"#,
);

fn drawing() -> Vec<u8> {
    drawing_with(BOX)
}

/// The drawing with `master` as the shape of master 1.
fn drawing_with(master: &str) -> Vec<u8> {
    drawing_of(master, SHAPES)
}

/// The drawing with `master` as the shape of master 1 and `shapes` on its page.
fn drawing_of(master: &str, shapes: &str) -> Vec<u8> {
    VsdxBuilder::new()
        .master(MasterSpec::new(1, "Box").shapes(master))
        .master(MasterSpec::new(2, "Pair").shapes(PAIR))
        .page(PageSpec::new(1, "P").sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#).shapes(shapes))
        .build()
}

fn read_doc(bytes: &[u8]) -> Document {
    read(bytes, &diacraft_vsdx::Limits::default()).unwrap().0
}

fn parts(bytes: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let package = Package::read(bytes, &Limits::default()).unwrap();
    package.parts().map(|name| (name.to_owned(), package.part(name).unwrap().to_vec())).collect()
}

fn page_part(bytes: &[u8]) -> Vec<u8> {
    parts(bytes).remove(PAGE_XML).unwrap()
}

/// The shape `id` of the first page, at any depth.
fn shape_of(doc: &Document, id: u32) -> Shape {
    let mut stack: Vec<_> = doc.pages.iter().flat_map(|p| p.shapes.iter().cloned()).collect();
    while let Some(shape) = stack.pop() {
        if shape.id == id {
            return Shape::clone(&shape);
        }
        stack.extend(shape.children.iter().cloned());
    }
    panic!("shape {id} is not on a page")
}

fn cell_of(doc: &Document, id: u32, name: &str) -> Option<Cell> {
    shape_of(doc, id).sheet.cells.get(name).cloned()
}

/// What a `Cell` says: whether its formula is `Inh`, its value and its unit.
fn said(cell: &Cell) -> (bool, String, Option<String>) {
    let value = cell.value.as_ref().map(|v| v.text().to_owned()).unwrap_or_default();
    (cell.formula == FormulaSlot::Inherit, value, cell.unit.as_deref().map(str::to_owned))
}

fn inherited(value: &str, unit: Option<&str>) -> Option<(bool, String, Option<String>)> {
    Some((true, value.to_owned(), unit.map(str::to_owned)))
}

/// The drawing with shape 1 moved: an edit of one shape of the page.
fn moved() -> Document {
    with_shape_1_moved(read_doc(&drawing()))
}

fn with_shape_1_moved(mut doc: Document) -> Document {
    let page = std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let shape = std::sync::Arc::make_mut(page.shapes.get_mut(0).unwrap());
    let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
    sheet.cells.insert(CellName::new("PinX"), Cell::number(2.5));
    doc
}

/// Saves `doc` into the file `original` that reads as `base`.
fn save_into(doc: &Document, original: &[u8], base: &Document) -> Written {
    write_with(doc, Some(&OriginalBytes { bytes: original, baseline: Some(base) }), &WriteOptions::default()).unwrap()
}

/// The cells the save adds, by the shape: `LocPinX` and `LocPinY` of the parts that hold a pin or a size of their own, inherited, with the value and the unit of
/// the master's cell, and nothing on any other shape.
fn assert_pins(written: &[u8]) {
    let doc = read_doc(written);
    let pin = |id, name| cell_of(&doc, id, name).as_ref().map(said);
    for id in [3, 7] {
        assert_eq!(pin(id, "LocPinX"), inherited("0.75", Some("IN")), "shape {id}");
        assert_eq!(pin(id, "LocPinY"), inherited("0.5", Some("IN")), "shape {id}");
    }
    assert_eq!(pin(9, "LocPinX"), inherited("12.7", Some("MM")), "a MasterShape below a Master");
    assert_eq!(pin(9, "LocPinY"), inherited("0.5", None));
    assert_eq!(pin(4, "LocPinX"), Some((false, "0.15".to_owned(), Some("IN".to_owned()))), "a local pin of its own stays");
    assert_eq!(pin(4, "LocPinY"), inherited("0.5", Some("IN")), "and the other is added");
    for id in [1, 5, 6, 10, 11] {
        assert_eq!((pin(id, "LocPinX"), pin(id, "LocPinY")), (None, None), "shape {id} is given none");
    }
}

#[test]
fn an_edit_of_one_shape_writes_the_local_pin_of_every_grouped_instance_of_the_page() {
    let original = drawing();
    let written = save_into(&moved(), &original, &read_doc(&original));
    assert_pins(&written.bytes);
}

#[test]
fn a_drawing_written_from_the_model_has_the_local_pins() {
    let written = write_with(&read_doc(&drawing()), None, &WriteOptions::default()).unwrap();
    assert_pins(&written.bytes);
}

#[test]
fn a_second_save_of_the_file_read_back_writes_the_same_page() {
    let original = drawing();
    let first = save_into(&moved(), &original, &read_doc(&original)).bytes;
    let again = read_doc(&first);
    let second = save_into(&again, &first, &again).bytes;
    assert_eq!(page_part(&second), page_part(&first));
    // A save that holds what the file does not, the drawing as it was before the first save, gives the same page too.
    let from_the_drawing = save_into(&moved(), &first, &again).bytes;
    assert_eq!(page_part(&from_the_drawing), page_part(&first));
}

#[test]
fn a_save_with_no_edit_writes_no_cell() {
    let original = drawing();
    let doc = read_doc(&original);
    let written = save_into(&doc, &original, &doc);
    assert_eq!(page_part(&written.bytes), page_part(&original));
}

/// A damaged file has two pages of one number, which the reader keeps, and the second has none of the groups of the first.
#[test]
fn the_groups_of_a_page_whose_number_another_page_has_get_no_cell_while_nothing_on_it_changes() {
    let plain = r#"<Shape ID="1" Type="Shape"><Cell N="PinX" V="2"/><Cell N="PinY" V="2"/></Shape>"#;
    let page = |id: u32, name: &str, shapes: &str| {
        PageSpec::new(id, name).sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#).shapes(shapes)
    };
    let original = VsdxBuilder::new()
        .master(MasterSpec::new(1, "Box").shapes(BOX))
        .master(MasterSpec::new(2, "Pair").shapes(PAIR))
        .page(page(1, "P", SHAPES))
        .page(page(1, "Q", plain))
        .page(page(3, "R", plain))
        .build();
    let doc = read_doc(&original);
    let mut third_moved = doc.clone();
    let third = std::sync::Arc::make_mut(third_moved.pages.get_mut(2).unwrap());
    let shape = std::sync::Arc::make_mut(third.shapes.get_mut(0).unwrap());
    std::sync::Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("PinX"), Cell::number(6.5));
    let (app, page3) = ("/docProps/app.xml", concat!("/vis", "io/pages/page3.xml"));
    // Every save names DiaCraft in the application's part.
    for (what, now, expected) in [("nothing edited", &doc, vec![app]), ("the third page edited", &third_moved, vec![app, page3])] {
        let (before, after) = (parts(&original), parts(&save_into(now, &original, &doc).bytes));
        assert!(before.keys().eq(after.keys()), "{what}: {:?}", after.keys());
        let changed: Vec<&str> = before.iter().filter(|(name, bytes)| after[*name] != **bytes).map(|(name, _)| name.as_str()).collect();
        assert_eq!(changed, expected, "{what}");
    }
}

#[test]
fn a_master_value_or_unit_that_is_no_short_number_is_not_copied_to_the_members() {
    let long = format!("0.75{}", "0".repeat(4000));
    let cell = r#"V="0.75" U="IN" F="Width*0.5""#;
    let hostile = [
        format!(r#"V="{long}" U="IN" F="Width*0.5""#),
        r#"V="wide" U="IN" F="Width*0.5""#.to_owned(),
        r#"V="0.75" U="ABCDEFGHIJKLMNOPQRSTUVWXYZ" F="Width*0.5""#.to_owned(),
    ];
    for bad in hostile {
        let master = BOX.replace(cell, &bad);
        assert_ne!(master, BOX);
        let written = write_with(&read_doc(&drawing_with(&master)), None, &WriteOptions::default()).unwrap();
        let doc = read_doc(&written.bytes);
        assert_eq!(cell_of(&doc, 3, "LocPinX").as_ref().map(said), None, "{bad:.40}");
        assert_eq!(cell_of(&doc, 3, "LocPinY").as_ref().map(said), inherited("0.5", Some("IN")), "{bad:.40}");
    }
}

/// The unknown elements of shape `id`, each with how many of the shape's cells and sections stand before it.
fn unknown_of(doc: &Document, id: u32) -> Vec<(u32, String)> {
    let shape = shape_of(doc, id);
    let name = |node: &RawNode| match node {
        RawNode::Element(element) => element.name.to_string(),
        _ => "no element".to_owned(),
    };
    shape.passthrough.iter().map(|placed| (placed.after, name(&placed.node))).collect()
}

#[test]
fn the_unknown_elements_of_a_part_stay_round_its_section_when_the_part_is_given_its_local_pin() {
    let part = r#"<Shape ID="3" Type="Shape" Master="1"><Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="1.5"/><Cell N="Height" V="1"/></Shape>"#;
    let noted = part.replace("</Shape>", r#"<U0/><Section N="User"><Row N="r"><Cell N="Value" V="1"/></Row></Section><U1/></Shape>"#);
    assert!(SHAPES.contains(part));
    let original = drawing_of(BOX, &SHAPES.replace(part, &noted));
    let read = read_doc(&original);
    let round = |cells: u32| vec![(cells, "U0".to_owned()), (cells + 1, "U1".to_owned())];
    assert_eq!(unknown_of(&read, 3), round(4), "one after the four cells and one after the section");
    let made = write_with(&read, None, &WriteOptions::default()).unwrap();
    assert_eq!(unknown_of(&read_doc(&made.bytes), 3), round(6), "written from the model: the two new cells stand before both");
    let saved = save_into(&with_shape_1_moved(read_doc(&original)), &original, &read);
    assert_eq!(unknown_of(&read_doc(&saved.bytes), 3), round(6), "saved into the file");
}
