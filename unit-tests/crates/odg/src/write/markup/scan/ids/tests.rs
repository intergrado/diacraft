use super::*;
use crate::limits::Limits;
use crate::write::WriteWork;
use crate::write::markup::scan::{Ask, PartKind, scan_part_asking};

/// What the scan notes of an element with the attributes `attributes`, asked about the ids `s` and `ff0000`: each id, and whether the standard says that the attribute names a shape.
fn noted(attributes: &str) -> Vec<(String, bool)> {
    let part = format!(
        concat!(
            r#"<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:draw="{}" xmlns:smil="{}" xmlns:xlink="{}" xmlns:diacraft="{}" "#,
            r#"xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:xhtml="http://www.w3.org/1999/xhtml" xmlns:their="urn:their"><office:body><office:drawing>"#,
            r#"<draw:page draw:id="id7"><draw:rect xml:id="s"/><draw:rect xml:id="s" draw:id="id12"/><draw:g {}/></draw:page></office:drawing></office:body></office:document-content>"#
        ),
        DRAW_URI, SMIL_URI, XLINK_URI, DIACRAFT_URI, attributes
    );
    let ask = Ask { refs_to: ["s".to_owned(), "ff0000".to_owned()].into(), holder: true, ..Ask::default() };
    let scan = scan_part_asking(part.as_bytes(), PartKind::Content, &ask, &Limits::default(), &mut WriteWork::default());
    let Ok(scan) = scan else { panic!("{part}") };
    assert_eq!(scan.max_id, 12, "the largest number of an id is noted beside the references");
    assert!(scan.id_refs.iter().all(|found| part.get(found.at..).is_some_and(|rest| rest.starts_with("<draw:g "))), "{:?}", scan.id_refs);
    scan.id_refs.into_iter().map(|found| (found.id, found.known)).collect()
}

#[test]
fn an_attribute_that_names_a_shape_is_told_from_one_that_only_holds_the_same_word() {
    let s = |known| vec![("s".to_owned(), known)];
    let nothing = Vec::new;
    for (attributes, want) in [
        // The standard says that these name a shape.
        (r#"smil:targetElement="s""#, s(true)),
        (r#"draw:shape-id="s""#, s(true)),
        (r#"draw:caption-id="s""#, s(true)),
        // The standard says that these name something else, or a shape as the reader of the connectors reads it.
        (r#"draw:name="s" draw:style-name="s" draw:control="s""#, nothing()),
        (r#"draw:start-shape="s""#, nothing()),
        (r##"fo:color="#ff0000""##, nothing()),
        (r#"xml:id="s""#, nothing()),
        // DiaCraft's own names a shape by its number.
        (r##"diacraft:held="s" diacraft:at="#s""##, nothing()),
        // Nothing says what these mean.
        (r#"their:beside="s""#, s(false)),
        (r#"beside="s""#, s(false)),
        (r##"xlink:href="#s""##, s(false)),
        (r##"xlink:href="content.xml#s""##, s(false)),
        (r##"xhtml:about="#s""##, s(false)),
        // A blank of the file is read as a space, and an entity as its character.
        (r#"smil:targetElement="&#115;""#, s(true)),
        (r#"smil:targetElement="t" their:beside="S""#, nothing()),
    ] {
        assert_eq!(noted(attributes), want, "{attributes}");
    }
}
