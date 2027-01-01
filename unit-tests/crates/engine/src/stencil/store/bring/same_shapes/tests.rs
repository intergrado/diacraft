use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, ForeignData, Master, Media, RawAttrs, Rel, Row, Section, Shape, ShapeList, Sheet, Value, VsdxHeld};

use super::super::rows::Rows;
use super::{Drawing, same_shapes, same_sheet};
use crate::draw::Pictures;

fn media(part: &str, bytes: &[u8]) -> Arc<Media> {
    Arc::new(Media { part: Arc::from(part), content_type: Arc::from("image/png"), bytes: Arc::from(bytes) })
}

fn data(media: &Arc<Media>) -> ForeignData {
    ForeignData { attrs: RawAttrs::from_pairs([("ForeignType", "Bitmap")]), picture: Some(Arc::clone(media)), ..ForeignData::default() }
}

/// A list of one group whose member shows `foreign`.
fn list(foreign: ForeignData) -> ShapeList {
    let mut member = Shape::new(6);
    member.foreign = Some(Arc::new(foreign));
    let mut group = Shape::new(5);
    group.children = ShapeList::from_vec(vec![Arc::new(member)]);
    ShapeList::from_vec(vec![Arc::new(group)])
}

/// Whether the lists are the same, asked with the pictures of a drawing that holds `a` and without them, which give one answer.
fn same(a: &ShapeList, b: &ShapeList) -> bool {
    let mut doc = Document::new_blank();
    doc.add_master(Master { id: 1, shapes: a.clone(), ..Master::default() }).unwrap();
    let ask = |mut pictures| same_shapes(a, b, &mut Drawing { doc: &doc, part: None, pictures: &mut pictures, rows: &mut Rows::default() });
    let (without, with) = (ask(None), ask(Some(Pictures::of(&doc).unwrap())));
    assert_eq!(with, without);
    with
}

#[test]
fn a_picture_is_the_same_by_its_bytes_whatever_part_and_relationship_name_it() {
    let one = list(data(&media("/m/image1.png", b"red")));
    let mut named = data(&media("media/image7.png", b"red"));
    named.rel_id = Some(Arc::from("rId4"));
    assert!(same(&one, &list(named)));
    assert!(!same(&one, &list(data(&media("/m/image1.png", b"tan")))), "as many bytes, and others");
    assert!(!same(&one, &list(data(&media("/m/image1.png", b"blue")))));
    assert!(!same(&one, &list(ForeignData { attrs: RawAttrs::from_pairs([("ForeignType", "Bitmap")]), ..ForeignData::default() })));
    assert!(!same(&one, &ShapeList::new()));
}

#[test]
fn what_the_shape_says_of_its_picture_counts_but_for_the_compression_a_save_gives_it() {
    let red = media("/m/image1.png", b"red");
    let of = |attrs: &[(&str, &str)]| list(ForeignData { attrs: RawAttrs::from_pairs(attrs.iter().copied()), ..data(&red) });
    let plain = of(&[("ForeignType", "Bitmap")]);
    assert!(same(&plain, &of(&[("ForeignType", "Bitmap"), ("CompressionType", "PNG")])));
    assert!(same(&of(&[("ForeignType", "Bitmap"), ("CompressionType", "PNG")]), &plain));
    // The bytes are a PNG's: a save gives them no other compression, so one that is named is the master's own.
    let jpeg = of(&[("ForeignType", "Bitmap"), ("CompressionType", "JPEG")]);
    assert!(!same(&plain, &jpeg) && !same(&jpeg, &plain));
    assert!(!same(&of(&[("ForeignType", "Bitmap"), ("CompressionType", "JPEG")]), &of(&[("ForeignType", "Bitmap"), ("CompressionType", "PNG")])));
    assert!(!same(&plain, &of(&[("ForeignType", "EnhMetaFile"), ("CompressionType", "PNG")])));
    assert!(!same(&plain, &list(ForeignData { text: Some(Arc::from("words")), ..data(&red) })));
}

/// A master of the drawing whose shape calls an object a bitmap shows the picture that stands for the object. It is no master of that picture.
#[test]
fn a_picture_that_stands_for_an_object_of_the_drawing_is_not_the_picture_itself() {
    let red = media("/m/image1.png", b"red");
    let held = list(ForeignData { rel_id: Some(Arc::from("rId1")), ..data(&red) });
    let ask = |kind: &str| {
        let mut doc = Document::new_blank();
        let kind = Arc::from(format!("http://schemas.openxmlformats.org/officeDocument/2006/relationships/{kind}").as_str());
        let row = Rel { source: Arc::from("/m/master1.xml"), id: Arc::from("rId1"), kind, target: Arc::from("anywhere"), external: false };
        doc.vsdx = Some(Arc::new(VsdxHeld { rels: vec![row], ..VsdxHeld::default() }));
        let part = Some(Arc::from("/m/master1.xml"));
        same_shapes(&held, &list(data(&red)), &mut Drawing { doc: &doc, part, pictures: &mut None, rows: &mut Rows::default() })
    };
    assert!(ask("image"));
    assert!(!ask("oleObject"));
    assert!(!ask("control"));
    assert!(!ask("chart"));
}

/// Foreign data that shows no picture has only its relationship to tell it by.
#[test]
fn foreign_data_without_a_picture_is_compared_whole() {
    let of = |id: &str| list(ForeignData { rel_id: Some(Arc::from(id)), ..ForeignData::default() });
    assert!(same(&of("rId1"), &of("rId1")));
    assert!(!same(&of("rId1"), &of("rId2")));
}

#[test]
fn a_cell_of_a_member_tells_two_lists_apart() {
    let red = media("/m/image1.png", b"red");
    let one = list(data(&red));
    let mut other = list(data(&red));
    Arc::make_mut(Arc::make_mut(other.get_mut(0).unwrap()).children.get_mut(0).unwrap()).name = Some(Arc::from("Another"));
    assert!(!same(&one, &other));
    assert!(same(&one, &one.clone()));
}

/// A sheet whose cell `Width` and whose cell of a row are `formula` with the saved result `result`, or the result alone.
fn sheet(formula: Option<&str>, result: f64) -> Sheet {
    let cell = || match formula {
        Some(formula) => Cell::with_formula(formula, Some(Value::number9(result))),
        None => Cell::number(result),
    };
    let mut row = Row::default();
    row.cells.insert(CellName::new("Value"), cell());
    let mut section = Section::new("User", None);
    section.rows.push(Arc::new(row));
    let mut sheet = Sheet::default();
    sheet.cells.insert(CellName::new("Width"), cell());
    sheet.sections.push(Arc::new(section));
    sheet
}

/// The result a formula was saved with tells nothing: `USE("Inner")` reads 0 in a stencil and 254 in the drawing that got the master Inner. The formula tells, and so does a number no formula gave.
#[test]
fn the_saved_result_of_a_formula_does_not_tell_two_sheets_apart() {
    let uses = sheet(Some("USE(\"Inner\")"), 0.0);
    assert!(same_sheet(&uses, &sheet(Some("USE(\"Inner\")"), 254.0)));
    assert!(!same_sheet(&uses, &sheet(Some("USE(\"Outer\")"), 0.0)));
    assert!(!same_sheet(&uses, &sheet(None, 0.0)));
    assert!(same_sheet(&sheet(None, 1.0), &sheet(None, 1.0)));
    assert!(!same_sheet(&sheet(None, 1.0), &sheet(None, 2.0)));
}
