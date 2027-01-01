use std::sync::Arc;

use diacraft_doc::Document;

use crate::fault::{Fault, arm_fault};
use crate::index::OriginalPackage;
use crate::limits::Limits;
use crate::write::tests::package_of;
use crate::write::{WriteError, WriteOptions, write_with};

/// The shapes A (the id `s`), B (`b`) and C (`s` again), and a connector from A to B: the numbers 1 to 4.
fn package() -> Vec<u8> {
    let root = concat!(
        r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
        r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" "#,
        r#"xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0""#
    );
    let rect = |id: &str, x: u32| format!(r#"<draw:rect xml:id="{id}" draw:id="{id}" svg:x="{x}cm" svg:y="3cm" svg:width="3cm" svg:height="2cm"/>"#);
    let line = r#"<draw:connector draw:type="line" draw:start-shape="s" draw:start-glue-point="1" draw:end-shape="b" draw:end-glue-point="3" svg:x1="4cm" svg:y1="4cm" svg:x2="7cm" svg:y2="4cm" svg:d="M4000 4000L7000 4000" svg:viewBox="0 0 3001 1"/>"#;
    let content = format!(
        r#"<office:document-content {root}><office:body><office:drawing><draw:page draw:name="p" draw:master-page-name="M0">{}{}{}{line}</draw:page></office:drawing></office:body></office:document-content>"#,
        rect("s", 1),
        rect("b", 7),
        rect("s", 13)
    );
    let styles = format!(
        r#"<office:document-styles {root}><office:automatic-styles><style:page-layout style:name="L0"><style:page-layout-properties fo:page-width="20cm" fo:page-height="20cm"/></style:page-layout></office:automatic-styles><office:master-styles><style:master-page style:name="M0" style:page-layout-name="L0"/></office:master-styles></office:document-styles>"#
    );
    package_of(&content, &styles)
}

/// The numbers of the shapes that the connector is glued to, its begin first.
fn glued(doc: &Document) -> Vec<u32> {
    doc.pages.get(0).map(|page| page.connects.iter().map(|row| row.to_sheet).collect()).unwrap_or_default()
}

/// **The check of the glue sees an end that the save did not write**: were the other holder of the id left with it, the file would give the connector to that shape, and the save is refused and not made.
#[test]
fn a_connector_that_the_file_would_give_to_the_other_holder_refuses_the_save() {
    let bytes = package();
    let Ok((mut doc, report)) = crate::read(&bytes, &Limits::default()) else { panic!("the drawing opens") };
    assert_eq!(glued(&doc), [1, 2]);
    if let Some(page) = doc.pages.get_mut(0).map(Arc::make_mut)
        && let Some(shape) = page.shapes.remove(0)
    {
        page.shapes.push(shape);
    }
    let save = |fault| {
        arm_fault(fault);
        let saved = write_with(&doc, Some(&OriginalPackage { bytes: &bytes, index: &report.index }), &WriteOptions::default());
        arm_fault(Fault::Off);
        saved
    };
    match save(Fault::SharedIds) {
        Err(WriteError::SelfCheck(words)) => assert!(words.contains("is not read back glued as the model has it"), "{words}"),
        other => panic!("{:?}", other.map(|saved| saved.edited)),
    }
    let Ok(saved) = save(Fault::Off) else { panic!("the other holder is given an id of its own") };
    let Ok((back, _)) = crate::read(&saved.bytes, &Limits::default()) else { panic!("the file opens") };
    assert_eq!(glued(&back), [1, 2]);
}
