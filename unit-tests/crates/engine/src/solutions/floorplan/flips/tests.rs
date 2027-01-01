use diacraft_doc::{Cell, CellAddr, CellEdit, CellWrite, Document, Owner, SheetRef, Value as CellValue, WriteOrigin};
use serde_json::json;

use super::{Flip, is_whole, seated, set};
use crate::Session;
use crate::draw::{Reader, write_cells};

/// A drawing with one shape of the master `master`, and that shape.
fn drawing_of(master: &str) -> (Document, SheetRef) {
    let mut s = Session::new();
    s.execute("file.new", &json!({"units": "metric"})).unwrap();
    s.execute("shape.drop", &json!({"master": master, "page": 1, "x": 4.0, "y": 4.0})).unwrap();
    let doc = s.document().unwrap().clone();
    let at = doc.find_shape(Owner::Page(1), 1).unwrap();
    (doc, SheetRef::Shape(at))
}

fn text(doc: &Document, sheet: &SheetRef, name: &str) -> String {
    let flip = Flip::of(&Reader::new(doc), sheet, name);
    if flip.opposite { format!("NOT({})", flip.reads) } else { flip.reads }
}

#[test]
fn a_wall_that_turns_a_door_over_reads_the_opposite_of_its_menus_cells_and_another_gives_them_back() {
    let (mut doc, door) = drawing_of("walls-shell-structure.door");
    assert!(seated(&Reader::new(&doc), &door, false).is_empty(), "nothing to turn back");
    let writes = seated(&Reader::new(&doc), &door, true);
    write_cells(&mut doc, writes).unwrap();
    assert_eq!((text(&doc, &door, "FlipX"), text(&doc, &door, "FlipY")), ("NOT(User.FlipH)".to_owned(), "NOT(User.FlipV)".to_owned()));
    let reader = Reader::new(&doc);
    assert_eq!((reader.number(&door, "FlipX"), reader.number(&door, "FlipY")), (1.0, 1.0));
    assert!(seated(&reader, &door, true).is_empty(), "turned over once");
    let writes = seated(&reader, &door, false);
    write_cells(&mut doc, writes).unwrap();
    assert_eq!((text(&doc, &door, "FlipX"), text(&doc, &door, "FlipY")), ("User.FlipH".to_owned(), "User.FlipV".to_owned()));
}

#[test]
fn a_flip_is_the_menus_cell_or_a_number_whichever_way_it_is_read() {
    let row = CellAddr::in_row("User", None, diacraft_doc::RowKey::name("FlipH"), "Value");
    let (mut doc, door) = drawing_of("walls-shell-structure.door");
    assert!(set(&mut doc, &door, "FlipX", true).unwrap());
    assert_eq!((text(&doc, &door, "FlipX"), Reader::new(&doc).addr_number(&door, &row)), ("User.FlipH".to_owned(), 1.0));
    // A double door has no menu item for its left and right: its FlipX is a number.
    let (mut doc, double) = drawing_of("walls-shell-structure.double");
    assert!(set(&mut doc, &double, "FlipX", true).unwrap());
    assert_eq!(text(&doc, &double, "FlipX"), "1");
    let writes = seated(&Reader::new(&doc), &double, true);
    write_cells(&mut doc, writes).unwrap();
    assert_eq!((text(&doc, &double, "FlipX"), Reader::new(&doc).number(&double, "FlipX")), ("NOT(1)".to_owned(), 0.0));
    assert!(set(&mut doc, &double, "FlipX", true).unwrap());
    assert_eq!((text(&doc, &double, "FlipX"), Reader::new(&doc).number(&double, "FlipX")), ("NOT(0)".to_owned(), 1.0));
}

#[test]
fn a_flip_a_guard_keeps_is_not_made() {
    let (mut doc, double) = drawing_of("walls-shell-structure.double");
    let guarded = CellEdit::Cell(Cell::with_formula("GUARD(0)", Some(CellValue::from_text("0"))));
    let write = CellWrite { addr: CellAddr::direct("FlipX"), edit: guarded, origin: WriteOrigin::Drawing };
    doc.write_batch(vec![(double.clone(), write)]).unwrap();
    assert!(!set(&mut doc, &double, "FlipX", true).unwrap());
    assert_eq!(Reader::new(&doc).number(&double, "FlipX"), 0.0);
}

#[test]
fn only_a_whole_call_is_read_as_the_opposite() {
    assert!(is_whole("User.FlipH") && is_whole("IF(User.A,1,0)"));
    assert!(!is_whole("User.A)+NOT(User.B"));
}
