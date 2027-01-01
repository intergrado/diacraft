use std::sync::Arc;

use super::*;
use crate::Limits;

/// A flat drawing with a group whose first member is an element in millimetres that DiaCraft's data shows in inches.
const FILE: &str = concat!(
    r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
    r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
    r#"xmlns:diacraft="urn:app.diacraft:extension" office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3">"#,
    r#"<office:automatic-styles><style:style style:name="gr1" style:family="graphic"><style:graphic-properties diacraft:units="IN"/></style:style>"#,
    r#"</office:automatic-styles><office:body><office:drawing><draw:page draw:name="Page1"><draw:g draw:name="one">"#,
    r#"<draw:rect draw:style-name="gr1" svg:x="25.4mm" svg:y="25.4mm" svg:width="25.4mm" svg:height="25.4mm"/>"#,
    r#"<draw:rect svg:x="9cm" svg:y="2cm" svg:width="1cm" svg:height="1cm"/></draw:g></draw:page></office:drawing></office:body></office:document>"#
);

/// A unit typed on the first member leaves the whole list of the group as it is, and the part of it that the reader has need of is another: that part tells a save that the entry has to say it.
#[test]
fn a_unit_typed_on_the_first_member_changes_what_the_reader_has_need_of() {
    let (doc, _) = crate::read(FILE.as_bytes(), &Limits::default()).unwrap_or_else(|e| panic!("not read: {e}"));
    let page = doc.pages.get(0).unwrap();
    let said = |group: &Shape| {
        let native = Sheet::default();
        (of_group(group, &native, page, &Members::default(), false).text(), beside_the_markup(group, &native, page, false).text())
    };
    let mut group = Shape::clone(page.shapes.get(0).unwrap());
    assert_eq!(said(&group), ("IN".to_owned(), String::new()), "the reader measures the group by the member's inches");
    let first = Arc::make_mut(group.children.get_mut(0).unwrap());
    Arc::make_mut(&mut first.sheet).cells.get_mut("Width").unwrap().unit = Some(Arc::from("CM"));
    assert_eq!(said(&group), ("IN".to_owned(), "IN".to_owned()), "the member shows centimetres, and the group inches");
}

/// A group with words is measured by the face that holds them, which a save writes in the unit of the page: its own unit is named beside the face too, and the reader has need of it there.
#[test]
fn a_group_with_a_face_is_measured_in_the_unit_of_the_page() {
    let (doc, _) = crate::read(FILE.as_bytes(), &Limits::default()).unwrap_or_else(|e| panic!("not read: {e}"));
    let mut page = Page::clone(doc.pages.get(0).unwrap());
    let width = diacraft_doc::Cell::number(8.0).with_unit("CM");
    Arc::make_mut(&mut page.sheet).cells.insert(diacraft_doc::CellName::new("PageWidth"), width);
    let shown_in = |unit: &str, by_its_face: bool| {
        let mut group = Shape::clone(page.shapes.get(0).unwrap());
        for cell in Arc::make_mut(&mut group.sheet).cells.values_mut() {
            cell.unit = cell.unit.as_ref().map(|_| Arc::from(unit));
        }
        Arc::make_mut(&mut group.sheet).sections.clear();
        let native = Sheet::default();
        (of_group(&group, &native, &page, &Members::default(), by_its_face).text(), beside_the_markup(&group, &native, &page, by_its_face).text())
    };
    // The member shows inches, and the page centimetres.
    assert_eq!(shown_in("IN", true), ("IN".to_owned(), "IN".to_owned()), "the face would give centimetres");
    assert_eq!(shown_in("CM", true), ("CM".to_owned(), String::new()), "the face gives them, and the member would not");
    assert_eq!(shown_in("CM", false), ("CM".to_owned(), "CM".to_owned()), "with no face there is the member alone");
}
