//! What a save writes of an outline with faces (item 4): the file keeps its path and its type while the outline is as it was read, and what is read again has the
//! same faces after any edit. The outline is composed for the test.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, FACES_ROW, RowKey, SectionKey, Shape, Value};

use crate::support::drawing::{Drawing, cell_at, num, only, text};
use crate::write::plan::write_core::{Open, move_by, num_of, open, open_bytes, part, real, set_num, shape_mut};
use crate::write::shapes::write_new::push_shape;

const CUBE: &str = "M 0 20 L 20 0 100 0 100 80 80 100 0 100 Z N M 0 20 L 20 0 100 0 80 20 Z N M 80 100 L 80 20 100 0 100 80 Z N";

fn cube() -> Open {
    open(&Drawing::a4().page(&format!(
        r#"<draw:custom-shape draw:name="c" svg:x="1cm" svg:y="2cm" svg:width="4cm" svg:height="4cm"><text:p/><draw:enhanced-geometry svg:viewBox="0 0 100 100" draw:type="cube" draw:enhanced-path="{CUBE}"/></draw:custom-shape>"#
    )))
}

/// The list of the faces, and `NoFill` of each section.
fn faces(shape: &Shape) -> (Option<String>, Vec<bool>) {
    let row = cell_at(&shape.sheet, &CellAddr::in_row("User", None, RowKey::name(FACES_ROW), "Value")).map(|value| text(Some(value)).to_owned());
    let sections = (0..).map_while(|ix| shape.sheet.section(&SectionKey::new("Geometry", Some(ix))));
    (row, sections.map(|s| s.cells.get("NoFill").is_some_and(|c| num(Some(c)) == 1.0)).collect())
}

fn read_faces() -> (Option<String>, Vec<bool>) {
    (Some("1,0;2,20;3,-20".to_owned()), vec![false, true, true])
}

/// Saves, and reads what was written: a second save of that is no edit.
fn saved(o: &Open) -> (String, Document) {
    let written = real(&o.doc, &o.bytes, &o.index).unwrap();
    let back = open_bytes(written.bytes);
    assert!(!real(&back.doc, &back.bytes, &back.index).unwrap().edited, "a save of what was saved");
    (part(&back.bytes, "content.xml"), back.doc)
}

#[test]
fn a_moved_shape_keeps_its_path_and_its_type_and_no_word_of_the_faces_is_written() {
    let mut o = cube();
    let id = only(&o.doc).id;
    assert_eq!(faces(only(&o.doc)), read_faces());
    move_by(&mut o.doc, 0, id, 1.0, 0.0);
    let (content, back) = saved(&o);
    assert!(content.contains(&format!(r#"draw:type="cube" draw:enhanced-path="{CUBE}""#)), "{content}");
    assert!(!content.contains(FACES_ROW) && !part(&real(&o.doc, &o.bytes, &o.index).unwrap().bytes, "styles.xml").contains(FACES_ROW));
    assert_eq!(faces(only(&back)), read_faces());
}

#[test]
fn an_outline_edited_in_the_file_is_read_again_with_its_faces() {
    let mut o = cube();
    let id = only(&o.doc).id;
    {
        // The near corner of the top, a little to the left: no share the file says.
        let sheet = Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet);
        let top = sheet.sections.iter_mut().filter(|s| s.name.as_str() == "Geometry").nth(1).unwrap();
        let row = Arc::make_mut(top).rows.get_mut(3).unwrap();
        Arc::make_mut(row).cells.insert(CellName::new("X"), Cell::constant(Value::from_number(0.7).unwrap()));
    }
    let (content, back) = saved(&o);
    assert!(!content.contains(CUBE), "the path is written again: {content}");
    assert_eq!(faces(only(&back)), read_faces());
}

#[test]
fn a_copy_of_the_shape_has_the_faces_and_the_path_of_the_file() {
    let mut o = cube();
    let mut copy = only(&o.doc).clone();
    copy.id = 77;
    copy.name = Some(Arc::from("copy"));
    copy.name_u = None;
    let x = num_of(&copy, "PinX");
    set_num(&mut copy, "PinX", x + 2.0);
    push_shape(&mut o.doc, copy);
    let (content, back) = saved(&o);
    assert_eq!(content.matches(CUBE).count(), 2, "{content}");
    let shapes = &back.pages.get(0).unwrap().shapes;
    assert_eq!(shapes.iter().map(|shape| faces(shape)).collect::<Vec<_>>(), vec![read_faces(); 2]);
}
