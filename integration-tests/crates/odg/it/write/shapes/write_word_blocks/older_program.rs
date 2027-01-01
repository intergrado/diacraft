//! A save into a drawing of an older program (item 8): DiaCraft's generator takes the place of the one that kept the words on one line, so the default
//! graphic style says it.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Shape, Value};
use diacraft_odg::{Form, OriginalPackage, WriteOptions, Written, write_with};

use crate::read::text::read_old_program_words::{SILENT, WORDS, flat, old, style, words_shape};
use crate::support::drawing::{Drawing, cell, formula, meta, page};
use crate::write::plan::write_core::{Open, move_by, open, open_bytes, part, real};
use crate::write::shapes::write_new::{push_shape, rectangle};
use crate::write::text::write_runs::chars;

/// The attribute that keeps words on one line, as the save writes it.
const NO_WRAP: &str = r#"fo:wrap-option="no-wrap""#;

/// The custom shape that holds `wrap` on its own style, named `second`, and the rectangle named `box`.
fn more_shapes() -> String {
    let second = words_shape()
        .replace(r#"draw:name="words" draw:style-name="gr1""#, r#"draw:name="second" draw:style-name="gr2""#)
        .replace(r#"svg:y="2cm""#, r#"svg:y="8cm""#);
    format!(r#"{second}<draw:rect draw:name="box" svg:x="10cm" svg:y="2cm" svg:width="2cm" svg:height="2cm"/>"#)
}

/// The vector V130: a custom shape whose words stay on one line by the program that wrote the file, one that breaks them by its own style, and a rectangle, in a file with the common styles
/// `common`, written by `generator`.
fn drawing(common: &str, generator: &str) -> Drawing {
    let second = r#"<style:style style:name="gr2" style:family="graphic" style:parent-style-name="standard"><style:graphic-properties draw:auto-grow-height="false" fo:wrap-option="wrap"/></style:style>"#;
    let mut made = Drawing::a4().common(common).auto(&style(r#" style:parent-style-name="standard""#, "")).auto(second).page(&format!(
        "{}{}",
        words_shape(),
        more_shapes()
    ));
    made.meta = Some(meta(generator));
    made
}

/// The vector with the build id 320m12 9483 and a silent default graphic style.
fn old_drawing() -> Drawing {
    drawing(SILENT, &old("320m12$Build-9483"))
}

/// The shape of the first page named `name`.
fn named<'d>(doc: &'d Document, name: &str) -> &'d Shape {
    page(doc, 0)
        .shapes
        .iter()
        .map(|shape| shape.as_ref())
        .find(|shape| shape.name.as_deref() == Some(name))
        .unwrap_or_else(|| panic!("no shape {name}"))
}

/// What the width of the block of the shape `name` says, "-" for no cell.
fn width_said(doc: &Document, name: &str) -> String {
    formula(cell(named(doc, name), "TxtWidth")).unwrap_or("-").to_owned()
}

/// Moves the rectangle of the drawing.
fn move_box(o: &mut Open) {
    let id = named(&o.doc, "box").id;
    move_by(&mut o.doc, 0, id, 1.0, 0.5);
}

/// Saves `o` into its file.
fn saved(o: &Open) -> Written {
    real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"))
}

/// The text of the default graphic style of `markup`.
fn default_style(markup: &str) -> &str {
    let from = markup.find("<style:default-style").unwrap_or_else(|| panic!("no default style: {markup}"));
    let rest = &markup[from..];
    let end = rest.find("</style:default-style>").unwrap_or_else(|| rest.find("/>").map_or(rest.len(), |at| at + 2));
    &rest[..end]
}

/// How often `markup` says `fo:wrap-option`.
fn said_times(markup: &str) -> usize {
    markup.matches("fo:wrap-option").count()
}

#[test]
fn odg_older_program_save_with_no_edit_keeps_the_bytes() {
    let o = open(&old_drawing());
    let written = saved(&o);
    assert!(!written.edited && written.bytes == o.bytes);
}

#[test]
fn odg_older_program_edit_states_no_wrap_once_on_the_default_style() {
    let mut o = open(&old_drawing());
    let (words, second) = (width_said(&o.doc, "words"), width_said(&o.doc, "second"));
    assert_eq!((words.contains("TEXTWIDTH"), second.as_str()), (true, "-"), "{words}");
    move_box(&mut o);
    let written = saved(&o);
    assert!(written.edited);
    assert!(part(&written.bytes, "meta.xml").contains("<meta:generator>DiaCraft/"));
    let styles = part(&written.bytes, "styles.xml");
    assert!(default_style(&styles).contains(NO_WRAP), "{styles}");
    assert_eq!(said_times(&styles), 1, "{styles}");
    // The shapes' own styles keep what they said: only the second says it.
    let content = part(&written.bytes, "content.xml");
    assert_eq!(said_times(&content), 1, "{content}");
    let back = open_bytes(written.bytes);
    assert_eq!((width_said(&back.doc, "words"), width_said(&back.doc, "second")), (words, second));
    // The file saved is read and saved again with no edit: the same bytes.
    let again = saved(&back);
    assert!(!again.edited && again.bytes == back.bytes);
}

#[test]
fn odg_older_program_default_style_that_says_wrap_stays() {
    let common = SILENT.replace("<style:graphic-properties/>", r#"<style:graphic-properties fo:wrap-option="wrap"/>"#);
    let mut o = open(&drawing(&common, &old("320m12$Build-9483")));
    move_box(&mut o);
    let written = saved(&o);
    let styles = part(&written.bytes, "styles.xml");
    assert!(default_style(&styles).contains(r#"fo:wrap-option="wrap""#) && said_times(&styles) == 1, "{styles}");
}

#[test]
fn odg_older_program_default_style_with_an_unknown_word_says_no_wrap() {
    let common = SILENT.replace("<style:graphic-properties/>", r#"<style:graphic-properties fo:wrap-option="banana"/>"#);
    let mut o = open(&drawing(&common, &old("320m12$Build-9483")));
    move_box(&mut o);
    let written = saved(&o);
    let styles = part(&written.bytes, "styles.xml");
    assert!(default_style(&styles).contains(NO_WRAP) && said_times(&styles) == 1, "{styles}");
}

#[test]
fn odg_older_program_default_style_with_no_properties_gains_them() {
    for empty in [r#"<style:default-style style:family="graphic"/>"#, r#"<style:default-style style:family="graphic"></style:default-style>"#] {
        let common = format!(r#"{empty}<style:style style:name="standard" style:family="graphic"/>"#);
        let mut o = open(&drawing(&common, &old("320m12$Build-9483")));
        let words = width_said(&o.doc, "words");
        assert!(words.contains("TEXTWIDTH"), "{empty} {words}");
        move_box(&mut o);
        let written = saved(&o);
        let styles = part(&written.bytes, "styles.xml");
        assert!(default_style(&styles).contains(NO_WRAP), "{empty} {styles}");
        assert_eq!(width_said(&open_bytes(written.bytes).doc, "words"), words, "{empty}");
    }
}

#[test]
fn odg_older_program_file_with_no_default_style_gains_none() {
    let mut o = open(&drawing(r#"<style:style style:name="standard" style:family="graphic"/>"#, &old("320m12$Build-9483")));
    move_box(&mut o);
    let written = saved(&o);
    let styles = part(&written.bytes, "styles.xml");
    assert!(!styles.contains("default-style") && said_times(&styles) == 0, "{styles}");
}

#[test]
fn odg_newer_program_edit_states_nothing() {
    let mut o = open(&drawing(SILENT, &old("410m1$Build-9789")));
    move_box(&mut o);
    let written = saved(&o);
    let styles = part(&written.bytes, "styles.xml");
    assert_eq!(said_times(&styles), 0, "{styles}");
}

#[test]
fn odg_older_program_flat_file_states_no_wrap_on_the_default_style() {
    let bytes = flat(&old_drawing(), &old("320m12$Build-9483"));
    let mut o = open_bytes(bytes);
    let words = width_said(&o.doc, "words");
    assert!(words.contains("TEXTWIDTH"), "{words}");
    let unchanged = saved(&o);
    assert!(!unchanged.edited && unchanged.bytes == o.bytes);
    move_box(&mut o);
    let written = saved(&o);
    let text = String::from_utf8(written.bytes.clone()).unwrap();
    assert!(text.contains("<meta:generator>DiaCraft/") && default_style(&text).contains(NO_WRAP), "{text}");
    assert_eq!(said_times(&text), 2, "the default style and the second shape's own: {text}");
    let back = open_bytes(written.bytes);
    assert_eq!(width_said(&back.doc, "words"), words);
    assert_eq!(width_said(&back.doc, "second"), "-");
}

#[test]
fn odg_older_program_package_saved_flat_with_an_edit_states_no_wrap() {
    let mut o = open(&old_drawing());
    let words = width_said(&o.doc, "words");
    move_box(&mut o);
    let original = OriginalPackage { bytes: &o.bytes, index: &o.index };
    let written =
        write_with(&o.doc, Some(&original), &WriteOptions { form: Some(Form::Flat), ..WriteOptions::default() }).unwrap_or_else(|e| panic!("{e}"));
    let text = String::from_utf8(written.bytes.clone()).unwrap();
    assert!(default_style(&text).contains(NO_WRAP), "{text}");
    assert_eq!(width_said(&open_bytes(written.bytes).doc, "words"), words);
}

#[test]
fn odg_older_program_drawing_written_anew_states_no_wrap() {
    let o = open(&old_drawing());
    let written = write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
    assert!(default_style(&part(&written.bytes, "styles.xml")).contains(NO_WRAP));
    let back = open_bytes(written.bytes);
    for name in ["words", "second"] {
        assert_eq!(width_said(&back.doc, name), width_said(&o.doc, name), "{name}");
    }
}

/// A rectangle named `new` with the words, and the width of its block when it has one.
fn new_shape(o: &Open, width: Option<&str>) -> Shape {
    let mut shape = rectangle(o.index.next_id(0).unwrap(), "new", (3.0, 14.0, 3.0, 2.0));
    shape.text = Some(Arc::new(diacraft_doc::Text { parts: vec![chars(WORDS)], ..diacraft_doc::Text::default() }));
    if let Some(text) = width {
        let cell = Cell::with_formula(text, Some(Value::number9(2.5))).with_unit("IN");
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("TxtWidth"), cell);
    }
    shape
}

#[test]
fn odg_older_program_new_shape_breaks_or_stays_as_its_cells_say() {
    for width in [None, Some("MAX(Width,TEXTWIDTH(TheText))")] {
        let mut o = open(&old_drawing());
        let shape = new_shape(&o, width);
        push_shape(&mut o.doc, shape);
        let made = width_said(&o.doc, "new");
        let written = saved(&o);
        let content = part(&written.bytes, "content.xml");
        // Words that break say so on their own style, since the default style now says they stay; words on one line need no word of their own.
        assert_eq!(content.contains(r#"fo:wrap-option="wrap""#) && said_times(&content) == 2, width.is_none(), "{width:?}: {content}");
        let back = open_bytes(written.bytes);
        assert_eq!(width_said(&back.doc, "new"), made, "{width:?}");
        assert_eq!(cell(named(&back.doc, "new"), "TxtWidth").is_some(), width.is_some(), "{width:?}");
    }
}
