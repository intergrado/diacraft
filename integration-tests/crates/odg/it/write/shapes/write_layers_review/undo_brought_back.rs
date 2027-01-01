//! The layers of a page that an undo brought back after a save had taken it out of the file.

use super::{layer_names, set_layers};
use crate::support::drawing::Drawing;
use crate::write::package::write_kept_dropped::layer_attr;
use crate::write::plan::write_core::{open, part, real};

/// A page that an undo brings back after a save took it out of the file, with its own layer set, and a layer renamed before the next save: the shapes take the
/// names that the page has for their layers.
#[test]
fn the_layers_of_a_page_an_undo_brought_back_follow_the_name_the_page_has() {
    let second = r#"<draw:page draw:name="page2" draw:master-page-name="Default"><draw:layer-set><draw:layer draw:name="A"/><draw:layer draw:name="B"/><draw:layer draw:name="C"/></draw:layer-set><draw:line draw:name="line" draw:layer="B" svg:x1="1cm" svg:y1="1cm" svg:x2="3cm" svg:y2="1cm"/><draw:custom-shape draw:name="custom" draw:layer="A" svg:x="1cm" svg:y="2cm" svg:width="2cm" svg:height="2cm"><text:p/><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 Z N"/></draw:custom-shape></draw:page>"#;
    let mut d = Drawing::a4().page(r#"<draw:rect draw:name="first" svg:x="1cm" svg:y="1cm" svg:width="1cm" svg:height="1cm"/>"#);
    d.pages.push_str(second);
    let o = open(&d);
    assert_eq!(layer_names(&o.doc, 1), ["A", "B", "C"]);
    let mut gone_doc = o.doc.clone();
    gone_doc.pages.remove(1);
    let gone = real(&gone_doc, &o.bytes, &o.index).unwrap();
    let mut doc = o.doc.clone();
    set_layers(&mut doc, 1, &["New", "B", "C"]);
    let saved = real(&doc, &gone.bytes, &gone.index).unwrap();
    let content = part(&saved.bytes, "content.xml");
    assert_eq!(layer_attr(&content, "line").as_deref(), Some("B"), "{content}");
    assert_eq!(layer_attr(&content, "custom").as_deref(), Some("New"), "{content}");
}
