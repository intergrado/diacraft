use super::*;
use crate::ext::units::groups::of_group;
use crate::{Limits, ReadReport};
use diacraft_doc::Sheet;

const IN_MILLIMETRES: &str = r#"<draw:rect svg:x="10mm" svg:y="20mm" svg:width="30mm" svg:height="40mm"/>"#;
const IN_CENTIMETRES: &str = r#"<draw:rect svg:x="1cm" svg:y="2cm" svg:width="3cm" svg:height="4cm"/>"#;

/// A flat drawing on a page of centimetres with a group whose first member is `member`.
fn read(member: &str) -> (Document, ReadReport) {
    let file = format!(
        concat!(
            r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
            r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
            r#"xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3">"#,
            r#"<office:body><office:drawing><draw:page draw:name="Page1"><draw:g draw:name="one">{}"#,
            r#"<draw:rect svg:x="9cm" svg:y="2cm" svg:width="1cm" svg:height="1cm"/></draw:g></draw:page></office:drawing></office:body></office:document>"#
        ),
        member
    );
    crate::read(file.as_bytes(), &Limits::default()).unwrap_or_else(|e| panic!("not read: {e}"))
}

fn members(doc: &Document, held: &ReadReport, (base, fresh): &(Document, ReadReport)) -> Members {
    let same = Structure::identity(doc.pages.len());
    Members::of((doc, base), (&same, &held.index, &fresh.index), &[], &mut WriteWork::default()).unwrap()
}

fn units(doc: &Document, members: &Members) -> String {
    let page = doc.pages.get(0).unwrap();
    of_group(page.shapes.get(0).unwrap(), &Sheet::default(), page, members, false).text()
}

/// The drawing says the units of a member that the file holds as it was read, and nothing is kept of it.
#[test]
fn a_member_as_it_was_read_says_its_own_units() {
    for member in [IN_MILLIMETRES, IN_CENTIMETRES] {
        let file = read(member);
        assert!(members(&file.0, &file.1, &file).0.is_empty(), "{member}");
    }
}

/// A save that wrote the member in another unit than it was read in leaves the drawing with the old one: the group's lengths are named against what the file holds.
#[test]
fn a_member_that_a_save_wrote_in_another_unit_is_measured_as_the_file_has_it() {
    let (doc, held) = read(IN_MILLIMETRES);
    let file = read(IN_CENTIMETRES);
    let found = members(&doc, &held, &file);
    assert_eq!(found.0.len(), 1);
    assert_eq!(units(&doc, &Members::default()), "", "the drawing alone says that the markup gives them");
    assert_ne!(units(&doc, &found), "", "the markup gives centimetres, and the group is in millimetres");
}
