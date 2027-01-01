//! Saving a shape whose words the file highlights (`fo:background-color` of the text properties), which reads as the shape's `TextBkgnd`. An unchanged shape goes back as the file has it. A new
//! background, or none, takes the place of the highlight of the words, and typed words take the highlight of their neighbors.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Value};
use diacraft_odg::{OriginalPackage, WriteOptions, Written, write_with};

use crate::support::drawing::{Drawing, cell, text};
use crate::write::plan::write_core::{Open, open, open_bytes, part, shape_mut};
use crate::write::text::write_runs::{chars, id_of, set_parts, shape, the_shape};

/// A text style that highlights its words with `color`.
fn lit(name: &str, color: &str) -> String {
    format!(r#"<style:style style:name="{name}" style:family="text"><style:text-properties fo:background-color="{color}"/></style:style>"#)
}

/// The shape `x` with `NAME PLATE` on a black highlight.
fn plate() -> Drawing {
    Drawing::a4().auto(&lit("T1", "#000000")).page(&shape("x", "1cm", r#"<text:p><text:span text:style-name="T1">NAME PLATE</text:span></text:p>"#))
}

fn save(o: &Open) -> Written {
    let original = OriginalPackage { bytes: &o.bytes, index: &o.index };
    write_with(&o.doc, Some(&original), &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"))
}

fn set_background(o: &mut Open, value: Value) {
    let id = id_of(&o.doc);
    Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet).cells.insert(CellName::new("TextBkgnd"), Cell::constant(value));
}

fn color(hex: &str) -> Value {
    Value::from_text(hex)
}

/// The text background of shape `x` as a lower-case color, or `None` for no background (no cell, or 0).
fn background(doc: &Document) -> Option<String> {
    cell(the_shape(doc), "TextBkgnd").map(|c| text(Some(c)).to_ascii_lowercase()).filter(|t| t.starts_with('#'))
}

/// The attribute values `fo:background-color` of a part.
fn highlights(content: &str) -> Vec<String> {
    content.split("fo:background-color=\"").skip(1).map(|s| s.split('"').next().unwrap_or_default().to_owned()).collect()
}

/// The `fo:background-color` of the text style that the span or paragraph holding `words` names, `None` where the style says none.
fn highlight_of(content: &str, words: &str) -> Option<String> {
    let at = content.find(&format!(">{words}<")).unwrap_or_else(|| panic!("no {words}: {content}"));
    let tag = &content[content[..at].rfind('<').expect("a tag")..at];
    let name = tag.split("text:style-name=\"").nth(1).and_then(|s| s.split('"').next())?;
    let style = content.split(&format!("style:name=\"{name}\"")).nth(1).unwrap_or_else(|| panic!("no style {name}: {content}"));
    highlights(style.split("</style:style>").next().unwrap_or_default()).first().cloned()
}

#[test]
fn a_save_without_a_change_keeps_the_highlight_byte_for_byte() {
    let o = open(&plate());
    assert_eq!(background(&o.doc), Some("#000000".to_owned()));
    let saved = save(&o);
    assert!(!saved.edited && saved.bytes == o.bytes);
}

#[test]
fn a_new_background_takes_the_place_of_the_highlight() {
    let mut o = open(&plate());
    set_background(&mut o, color("#ff0000"));
    let saved = save(&o);
    let content = part(&saved.bytes, "content.xml");
    assert_eq!(highlight_of(&content, "NAME PLATE").as_deref(), Some("#ff0000"), "{content}");
    assert!(!highlights(&content).iter().any(|h| h == "#000000"), "{content}");
    assert_eq!(background(&open_bytes(saved.bytes).doc), Some("#ff0000".to_owned()));
}

#[test]
fn a_background_taken_away_takes_the_highlight_away() {
    let mut o = open(&plate());
    set_background(&mut o, Value::from_number(0.0).expect("a number"));
    let saved = save(&o);
    let content = part(&saved.bytes, "content.xml");
    assert!(!highlights(&content).iter().any(|h| h == "#000000"), "{content}");
    assert_eq!(background(&open_bytes(saved.bytes).doc), None);
}

#[test]
fn a_highlight_another_shape_shares_stays_on_the_other_shape() {
    let words = r#"<text:p><text:span text:style-name="T1">NAME PLATE</text:span></text:p>"#;
    let d = Drawing::a4().auto(&lit("T1", "#000000")).page(&format!("{}{}", shape("x", "1cm", words), shape("y", "8cm", words)));
    let mut o = open(&d);
    set_background(&mut o, color("#ff0000"));
    let saved = save(&o);
    let back = open_bytes(saved.bytes).doc;
    assert_eq!(background(&back), Some("#ff0000".to_owned()));
    let other = back.pages.get(0).expect("a page").shapes.iter().find(|s| s.name.as_deref() == Some("y")).expect("the other shape").clone();
    assert_eq!(cell(&other, "TextBkgnd").map(|c| text(Some(c)).to_ascii_lowercase()), Some("#000000".to_owned()));
}

#[test]
fn words_typed_into_the_shape_take_the_highlight_like_their_neighbors() {
    let mut o = open(&plate());
    set_parts(&mut o, vec![chars("NAME PLATE and more")]);
    let saved = save(&o);
    let content = part(&saved.bytes, "content.xml");
    let back = open_bytes(saved.bytes);
    assert_eq!(background(&back.doc), Some("#000000".to_owned()), "{content}");
}

#[test]
fn a_new_paragraph_typed_into_the_shape_takes_the_highlight() {
    let mut o = open(&plate());
    set_parts(&mut o, vec![chars("NAME PLATE\nsecond line")]);
    let saved = save(&o);
    let content = part(&saved.bytes, "content.xml");
    let back = open_bytes(saved.bytes);
    assert_eq!(background(&back.doc), Some("#000000".to_owned()), "{content}");
}

#[test]
fn a_highlight_of_the_paragraph_style_is_replaced_too() {
    let auto = r##"<style:style style:name="P1" style:family="paragraph"><style:text-properties fo:background-color="#000000"/></style:style>"##;
    let d = Drawing::a4().auto(auto).page(&shape("x", "1cm", r#"<text:p text:style-name="P1">NAME PLATE</text:p>"#));
    let mut o = open(&d);
    assert_eq!(background(&o.doc), Some("#000000".to_owned()));
    set_background(&mut o, color("#ff0000"));
    let saved = save(&o);
    let content = part(&saved.bytes, "content.xml");
    assert_eq!(background(&open_bytes(saved.bytes).doc), Some("#ff0000".to_owned()), "{content}");
}

#[test]
fn a_new_background_takes_the_place_of_a_highlight_under_some_words() {
    let d = Drawing::a4().auto(&lit("T1", "#000000")).page(&shape(
        "x",
        "1cm",
        r#"<text:p>plain <text:span text:style-name="T1">lit</text:span></text:p>"#,
    ));
    let mut o = open(&d);
    assert_eq!(background(&o.doc), None);
    set_background(&mut o, color("#ff0000"));
    let saved = save(&o);
    let content = part(&saved.bytes, "content.xml");
    assert!(!highlights(&content).iter().any(|h| h == "#000000"), "{content}");
    assert_eq!(background(&open_bytes(saved.bytes).doc), Some("#ff0000".to_owned()));
}

#[test]
fn a_background_that_names_no_color_leaves_the_highlight() {
    for value in [color("\"><x/>"), color("blue"), Value::from_number(-1e19).expect("a number"), Value::from_number(2.5).expect("a number")] {
        let mut o = open(&plate());
        set_background(&mut o, value.clone());
        let content = part(&save(&o).bytes, "content.xml");
        assert_eq!(highlights(&content), ["#000000"], "{value:?}");
    }
}
