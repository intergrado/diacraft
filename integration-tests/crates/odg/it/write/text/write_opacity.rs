//! A run's `ColorTrans` above 0 is written as `loext:opacity` on `style:text-properties`: `ColorTrans` 0.5 is `50%`. The part's root declares the
//! namespace only when an attribute of it is written, a run that goes back to opaque under a style that says less says `100%`, and a splice into an opened file keeps everything else.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Value};
use diacraft_odg::{OriginalPackage, WriteOptions, Written, write_with};

use crate::package::flat::Flat;
use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, open_bytes, part, shape_mut};
use crate::write::text::write_runs::{chars, id_of, set_parts, set_row, shape, the_shape};

const LOEXT_URI: &str = "urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0";

fn save(o: &Open) -> Written {
    let original = OriginalPackage { bytes: &o.bytes, index: &o.index };
    write_with(&o.doc, Some(&original), &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"))
}

/// A drawing whose shape `x` holds `inner`, with LibreOffice's extension declared at the roots when `loext`.
fn drawing(auto: &str, inner: &str, loext: bool) -> Drawing {
    let mut d = Drawing::a4().auto(auto).page(&shape("x", "1cm", inner));
    if loext {
        d.ns.push_str(&format!(r#" xmlns:loext="{LOEXT_URI}""#));
    }
    d
}

/// The text `abcd` with `cd` in the `Character` row 1.
fn split(o: &mut Open) {
    set_parts(o, vec![chars("ab"), diacraft_doc::TextPart::Cp(1), chars("cd")]);
}

/// The `ColorTrans` cell of row `ix` of the shape's text, put to `value` with the row's other cells left as they are.
fn set_color_trans(o: &mut Open, ix: u32, value: f64) {
    let id = id_of(&o.doc);
    let sheet = Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet);
    let section = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Character").expect("a Character section");
    let row = Arc::make_mut(section).rows.iter_mut().find(|r| r.ix == Some(ix)).expect("the row");
    Arc::make_mut(row).cells.insert(CellName::new("ColorTrans"), Cell::constant(Value::from_number(value).unwrap()));
}

/// The characters of the shape's text and how see-through each run of them is.
fn runs(o: &Open) -> Vec<(String, f64)> {
    let shape = the_shape(&o.doc);
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Character");
    let of_row = |ix: u32| -> f64 {
        section
            .and_then(|s| s.rows.iter().find(|r| r.ix == Some(ix)))
            .and_then(|r| r.cells.get("ColorTrans"))
            .and_then(|c| c.value.as_ref())
            .and_then(Value::number)
            .unwrap_or(0.0)
    };
    let mut row = 0;
    let mut out = Vec::new();
    for p in shape.text.iter().flat_map(|t| t.parts.iter()) {
        match p {
            diacraft_doc::TextPart::Cp(ix) => row = *ix,
            diacraft_doc::TextPart::Chars(c) => out.push((c.to_string(), of_row(row))),
            _ => {}
        }
    }
    out
}

/// The start tag of the root of the XML part `text`.
fn root_tag(text: &str) -> &str {
    let from = text.find("<office:document").expect("a root");
    let to = text[from..].find('>').expect("the end of the tag");
    &text[from..=from + to]
}

fn declares_loext(text: &str) -> bool {
    root_tag(text).contains(&format!(r#"xmlns:loext="{LOEXT_URI}""#))
}

#[test]
fn a_run_made_half_see_through_is_written_as_loext_opacity_and_comes_back() {
    let mut o = open(&drawing("", "<text:p>abcd</text:p>", false));
    split(&mut o);
    set_row(&mut o, "Character", 1, &[("ColorTrans", 0.5)]);
    let saved = save(&o);
    let content = part(&saved.bytes, "content.xml");
    assert_eq!(content.matches(r#"loext:opacity="50%""#).count(), 1, "{content}");
    assert!(declares_loext(&content), "{content}");
    assert_eq!(content.matches("xmlns:loext=").count(), 1, "only the root declares it: {content}");
    let back = open_bytes(saved.bytes.clone());
    assert_eq!(runs(&back), [("ab".to_owned(), 0.0), ("cd".to_owned(), 0.5)]);
    // Saved again, it is no edit.
    let again = save(&Open { bytes: saved.bytes.clone(), doc: o.doc.clone(), index: saved.index.clone() });
    assert!(!again.edited && again.bytes == saved.bytes);
}

#[test]
fn a_run_made_opaque_under_a_see_through_paragraph_says_full_opacity() {
    // Letters of a colour say `100%`. LibreOffice draws automatic ones white with it, and theirs is `0%` (item 3).
    for (colour, full) in [(r##"fo:color="#ff0000" "##, "100%"), ("", "0%")] {
        let style =
            format!(r#"<style:style style:name="P1" style:family="paragraph"><style:text-properties {colour}loext:opacity="50%"/></style:style>"#);
        let mut o = open(&drawing(&style, r#"<text:p text:style-name="P1">abcd</text:p>"#, true));
        assert_eq!(runs(&o), [("abcd".to_owned(), 0.5)]);
        split(&mut o);
        set_row(&mut o, "Character", 1, &[("ColorTrans", 0.0)]);
        let saved = save(&o);
        let content = part(&saved.bytes, "content.xml");
        assert!(content.contains(&format!(r#"loext:opacity="{full}""#)), "{content}");
        let back = open_bytes(saved.bytes.clone());
        assert_eq!(runs(&back), [("ab".to_owned(), 0.5), ("cd".to_owned(), 0.0)]);
    }
}

#[test]
fn a_changed_opacity_of_a_file_of_another_program_keeps_its_other_attributes() {
    let style = r##"<style:style style:name="T1" style:family="text"><style:text-properties fo:color="#ff0000" loext:opacity="50%" x:thing="kept"/></style:style>"##;
    let mut d = drawing(style, r#"<text:p>ab<text:span text:style-name="T1">cd</text:span></text:p>"#, true);
    d.ns.push_str(r#" xmlns:x="urn:example:other""#);
    let mut o = open(&d);
    set_color_trans(&mut o, 1, 0.2);
    let saved = save(&o);
    let content = part(&saved.bytes, "content.xml");
    assert!(content.contains(r##"<style:text-properties fo:color="#ff0000" loext:opacity="80%" x:thing="kept"/>"##), "{content}");
    assert_eq!(content.matches("xmlns:loext=").count(), 1, "the root's own declaration and no second one: {content}");
    assert_eq!(runs(&open_bytes(saved.bytes)), [("ab".to_owned(), 0.0), ("cd".to_owned(), 0.2)]);
}

#[test]
fn a_drawing_with_no_see_through_words_writes_neither_the_attribute_nor_the_namespace() {
    let mut o = open(&drawing("", "<text:p>abcd</text:p>", false));
    split(&mut o);
    set_row(&mut o, "Character", 1, &[("Style", 1.0), ("ColorTrans", 0.0)]);
    let saved = save(&o);
    for name in ["content.xml", "styles.xml"] {
        let text = part(&saved.bytes, name);
        assert!(!text.contains("loext") && !text.contains("opacity="), "{name}: {text}");
    }
}

#[test]
fn a_flat_drawing_writes_the_opacity_and_declares_it_at_its_root() {
    let mut o = open_bytes(Flat::of(&drawing("", "<text:p>abcd</text:p>", false)).bytes());
    split(&mut o);
    set_row(&mut o, "Character", 1, &[("ColorTrans", 0.5)]);
    let saved = save(&o);
    let text = String::from_utf8(saved.bytes.clone()).expect("a flat drawing is text");
    assert_eq!(text.matches(r#"loext:opacity="50%""#).count(), 1, "{text}");
    assert!(declares_loext(&text), "{text}");
    assert_eq!(runs(&open_bytes(saved.bytes)), [("ab".to_owned(), 0.0), ("cd".to_owned(), 0.5)]);
}

#[test]
fn a_drawing_written_from_the_model_alone_keeps_how_see_through_its_words_are() {
    let mut o = open(&drawing("", "<text:p>abcd</text:p>", false));
    split(&mut o);
    set_row(&mut o, "Character", 1, &[("ColorTrans", 0.5)]);
    let written = write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
    let content = part(&written.bytes, "content.xml");
    assert!(content.contains(r#"loext:opacity="50%""#) && declares_loext(&content), "{content}");
    assert!(written.notes.is_empty(), "nothing is lost: {:?}", written.notes.iter().map(diacraft_odg::SaveNote::class).collect::<Vec<_>>());
    assert_eq!(runs(&open_bytes(written.bytes)), [("ab".to_owned(), 0.0), ("cd".to_owned(), 0.5)]);
}
