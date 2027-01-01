//! `loext:opacity` on `style:text-properties` is how see-through the letters are: 100% is the `ColorTrans` 0 of the `Character` row, and
//! `N%` is `ColorTrans` 1 - N/100. It comes by the chain of styles as the other letter attributes go. A value that is no percentage from 0 to 100 is passed over.

use diacraft_doc::Document;

use crate::support::drawing::{Drawing, only, row_cell};
use crate::write::text::write_runs::shape;

const LOEXT: &str = r#" xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0""#;

/// A drawing whose text style `T1` says `attrs` in its text properties, over one span `cd` of the shape's text `ab` and `cd`.
fn with_span(attrs: &str) -> Drawing {
    let style = format!(r#"<style:style style:name="T1" style:family="text"><style:text-properties {attrs}/></style:style>"#);
    let mut d = Drawing::a4().auto(&style).page(&shape("x", "1cm", r#"<text:p>ab<text:span text:style-name="T1">cd</text:span></text:p>"#));
    d.ns.push_str(LOEXT);
    d
}

/// The `ColorTrans` cell of the row `ix` of the shape's text.
fn color_trans(doc: &Document, ix: u32) -> Option<f64> {
    row_cell(only(doc), "Character", None, ix, "ColorTrans").and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number)
}

#[test]
fn a_run_of_half_see_through_letters_reads_from_its_automatic_style() {
    let (doc, _) = with_span(r#"loext:opacity="50%""#).read();
    assert_eq!(color_trans(&doc, 1), Some(0.5));
    assert_eq!(color_trans(&doc, 0).unwrap_or(0.0), 0.0, "the letters outside the span are opaque");
}

#[test]
fn letters_of_full_opacity_are_colortrans_nought_and_clear_letters_colortrans_one() {
    let (opaque, _) = with_span(r#"loext:opacity="100%""#).read();
    assert_eq!(color_trans(&opaque, 1), Some(0.0));
    let (clear, _) = with_span(r##"fo:color="#ff0000" loext:opacity="0%""##).read();
    assert_eq!(color_trans(&clear, 1), Some(1.0));
}

#[test]
fn an_opacity_that_is_no_percentage_from_nought_to_a_hundred_is_passed_over() {
    for said in ["-5%", "150%", "abc", "50", ""] {
        let (doc, _) = with_span(&format!(r#"loext:opacity="{said}""#)).read();
        assert_eq!(color_trans(&doc, 1).unwrap_or(0.0), 0.0, "{said:?}");
    }
}

/// The opacity of a paragraph style, and of the style it takes it from, is read for the words of the paragraph.
#[test]
fn an_opacity_said_by_a_parent_style_reads_for_the_words_under_it() {
    let common = r#"<style:style style:name="Faint" style:family="paragraph"><style:text-properties loext:opacity="25%"/></style:style>"#;
    let auto = r#"<style:style style:name="P1" style:family="paragraph" style:parent-style-name="Faint"/>"#;
    let mut d = Drawing::a4().common(common).auto(auto).page(&shape("x", "1cm", r#"<text:p text:style-name="P1">ab</text:p>"#));
    d.ns.push_str(LOEXT);
    let (doc, _) = d.read();
    assert_eq!(color_trans(&doc, 0), Some(0.75));
}

/// A span's own opacity is above that of the paragraph it is in.
#[test]
fn a_span_that_says_full_opacity_takes_the_paragraph_s_back() {
    let auto = concat!(
        r#"<style:style style:name="P1" style:family="paragraph"><style:text-properties loext:opacity="50%"/></style:style>"#,
        r#"<style:style style:name="T1" style:family="text"><style:text-properties loext:opacity="100%"/></style:style>"#
    );
    let mut d = Drawing::a4().auto(auto).page(&shape(
        "x",
        "1cm",
        r#"<text:p text:style-name="P1">ab<text:span text:style-name="T1">cd</text:span></text:p>"#,
    ));
    d.ns.push_str(LOEXT);
    let (doc, _) = d.read();
    assert_eq!(color_trans(&doc, 0), Some(0.5));
    assert_eq!(color_trans(&doc, 1), Some(0.0));
}

/// The same local name in another namespace is nothing of LibreOffice's.
#[test]
fn an_opacity_of_another_namespace_is_not_read() {
    let style = r#"<style:style style:name="T1" style:family="text"><style:text-properties x:opacity="50%"/></style:style>"#;
    let mut d = Drawing::a4().auto(style).page(&shape("x", "1cm", r#"<text:p>ab<text:span text:style-name="T1">cd</text:span></text:p>"#));
    d.ns.push_str(r#" xmlns:x="urn:example:other""#);
    let (doc, _) = d.read();
    assert_eq!(color_trans(&doc, 1).unwrap_or(0.0), 0.0);
}
