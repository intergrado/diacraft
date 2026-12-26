use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, ForeignData, Master, Media, RawAttrs, Row, Section, Shape, ShapeList, Sheet, Value};

use super::{same_shapes, same_sheet};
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
    let without = same_shapes(a, b, &mut None);
    let mut doc = Document::new_blank();
    doc.add_master(Master { id: 1, shapes: a.clone(), ..Master::default() }).unwrap();
    let with = same_shapes(a, b, &mut Some(Pictures::of(&doc).unwrap()));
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
fn what_the_shape_says_of_its_picture_counts_but_for_a_compression_one_side_lacks() {
    let red = media("/m/image1.png", b"red");
    let of = |attrs: &[(&str, &str)]| list(ForeignData { attrs: RawAttrs::from_pairs(attrs.iter().copied()), ..data(&red) });
    let plain = of(&[("ForeignType", "Bitmap")]);
    assert!(same(&plain, &of(&[("ForeignType", "Bitmap"), ("CompressionType", "PNG")])));
    assert!(!same(&of(&[("ForeignType", "Bitmap"), ("CompressionType", "JPEG")]), &of(&[("ForeignType", "Bitmap"), ("CompressionType", "PNG")])));
    assert!(!same(&plain, &of(&[("ForeignType", "EnhMetaFile"), ("CompressionType", "PNG")])));
    assert!(!same(&plain, &list(ForeignData { text: Some(Arc::from("words")), ..data(&red) })));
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
