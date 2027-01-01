//! A paragraph typed into a flat drawing whose text prefix is declared on its paragraphs and lists, and not on the root, is saved under a prefix its place declares.

use serde_json::json;

use crate::io::formats::odgfile::odg_file::{save, text};
use crate::run;
use crate::support::odg_build::{DRAWING, Dir, Drawing, id_of, open_bytes_in, rect};

const TEXT_NS: &str = "urn:oasis:names:tc:opendocument:xmlns:text:1.0";

#[test]
fn a_paragraph_typed_after_another_is_written_with_the_prefix_its_place_declares() {
    let dir = Dir::new();
    let style = format!(
        r#"<text:list-style xmlns:text="{TEXT_NS}" style:name="L1"><text:list-level-style-bullet text:level="1" text:bullet-char="•"><style:list-level-properties text:space-before="0.3cm" text:min-label-width="0.6cm"/></text:list-level-style-bullet></text:list-style>"#
    );
    let words = format!(
        r#"<text:list xmlns:text="{TEXT_NS}" text:style-name="L1"><text:list-item><text:p xmlns:text="{TEXT_NS}">Sea</text:p></text:list-item></text:list><text:p xmlns:text="{TEXT_NS}">Hello</text:p>"#
    );
    let mut d = Drawing::new();
    d.auto.push_str(&style);
    let shape = rect("A", (2.0, 3.0, 6.0, 3.0), "").replace("<text:p/>", &words);
    let flat = d.page(&shape).flat_xml(DRAWING).replacen(&format!(r#"xmlns:text="{TEXT_NS}" "#), "", 1);
    let mut s = open_bytes_in(&dir, "a.fodg", flat.as_bytes());
    let id = id_of(s.document().unwrap(), 0, "A");
    let before = text(&s, 0, "A");
    run(&mut s, "text.insert", json!({ "id": id, "text": "\nword" }));
    save(&mut s);
    let again = open_bytes_in(&dir, "b.fodg", &dir.read("a.fodg"));
    assert_eq!(text(&again, 0, "A"), format!("{before}\nword"));
}
