//! A list style whose font is declared under another name keeps the look of its mark when the row of a line changes after a save and an undo.

use serde_json::json;

use crate::io::formats::odgfile::odg_file::save_loose;
use crate::run;
use crate::support::odg_build::{DRAWING, Dir, Drawing, id_of, open_bytes_in, rect};

const LIST_STYLE: &str = r##"<text:list-style style:name="L1"><text:list-level-style-bullet text:level="1" text:bullet-char="●"><style:text-properties style:font-name="F1" fo:color="#00aa00"/></text:list-level-style-bullet></text:list-style>"##;
const FACE: &str = r##"<style:font-face style:name="F1" svg:font-family="'Liberation Serif'"/>"##;

#[test]
fn a_list_style_font_name_declared_under_another_name_keeps_the_marks_look() {
    let dir = Dir::new();
    let mut d = Drawing::new();
    d.auto.push_str(LIST_STYLE);
    let list = r#"<text:list text:style-name="L1"><text:list-item><text:p>One</text:p></text:list-item></text:list>"#;
    let shape = rect("A", (2.0, 3.0, 6.0, 3.0), "").replace("<text:p/>", list);
    let flat =
        d.page(&shape).flat_xml(DRAWING).replace("<office:font-face-decls/>", &format!("<office:font-face-decls>{FACE}</office:font-face-decls>"));
    let mut s = open_bytes_in(&dir, "a.fodg", flat.as_bytes());
    let id = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "shape.delete", json!({ "ids": [id] }));
    save_loose(&mut s);
    run(&mut s, "edit.undo", json!({}));
    let id = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "text.format", json!({ "ids": [id], "align": "right" }));
    save_loose(&mut s);
    let written = String::from_utf8(dir.read("a.fodg")).unwrap();
    assert!(written.contains(r##"fo:color="#00aa00""##), "{written}");
}
