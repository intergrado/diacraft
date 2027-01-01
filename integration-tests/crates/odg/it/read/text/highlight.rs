//! A highlight under words (`fo:background-color` of the text properties): when every word of a shape has the same one, it is the shape's `TextBkgnd`.

use diacraft_doc::{Document, Shape};

use crate::support::drawing::{Drawing, cell, only, text};

/// A text style that highlights its words with `color`.
fn lit(name: &str, color: &str) -> String {
    format!(r#"<style:style style:name="{name}" style:family="text"><style:text-properties fo:background-color="{color}"/></style:style>"#)
}

fn read(auto: &str, inner: &str) -> Document {
    let shape = format!(r#"<draw:rect svg:x="2cm" svg:y="3cm" svg:width="4cm" svg:height="2cm">{inner}</draw:rect>"#);
    Drawing::a4().auto(auto).page(&shape).read().0
}

fn background(shape: &Shape) -> Option<String> {
    cell(shape, "TextBkgnd").map(|c| text(Some(c)).to_ascii_lowercase())
}

#[test]
fn a_highlight_under_every_word_is_the_text_background_of_the_shape() {
    let doc = read(&lit("T1", "#000000"), r#"<text:p><text:span text:style-name="T1">NAME PLATE</text:span></text:p>"#);
    assert_eq!(background(only(&doc)), Some("#000000".to_owned()));
}

#[test]
fn a_highlight_of_several_paragraphs_and_spans_is_one_background() {
    let doc = read(
        &format!("{}{}", lit("T1", "#ff6600"), lit("T2", "#FF6600")),
        r#"<text:p><text:span text:style-name="T1">one </text:span><text:span text:style-name="T2">two</text:span></text:p><text:p><text:span text:style-name="T1">three</text:span></text:p>"#,
    );
    assert_eq!(background(only(&doc)), Some("#ff6600".to_owned()));
}

#[test]
fn blanks_and_empty_lines_without_a_highlight_do_not_count_as_words() {
    let doc = read(
        &lit("T1", "#ffff00"),
        r#"<text:p/><text:p> <text:span text:style-name="T1">yellow</text:span> <text:s text:c="3"/><text:tab/></text:p><text:p/>"#,
    );
    assert_eq!(background(only(&doc)), Some("#ffff00".to_owned()));
}

#[test]
fn a_highlight_that_a_paragraph_style_gives_counts() {
    let doc = read(
        r##"<style:style style:name="P1" style:family="paragraph"><style:text-properties fo:background-color="#00ff00"/></style:style>"##,
        r#"<text:p text:style-name="P1">green</text:p>"#,
    );
    assert_eq!(background(only(&doc)), Some("#00ff00".to_owned()));
}

#[test]
fn a_highlight_under_some_of_the_words_only_gives_no_background() {
    let doc = read(&lit("T1", "#ff0000"), r#"<text:p>plain <text:span text:style-name="T1">lit</text:span></text:p>"#);
    assert_eq!(background(only(&doc)), None);
}

#[test]
fn two_highlights_of_two_colors_give_no_background() {
    let doc = read(
        &format!("{}{}", lit("T1", "#ff0000"), lit("T2", "#0000ff")),
        r#"<text:p><text:span text:style-name="T1">red</text:span> <text:span text:style-name="T2">blue</text:span></text:p>"#,
    );
    assert_eq!(background(only(&doc)), None);
}

#[test]
fn a_transparent_highlight_is_none() {
    let doc = read(&lit("T1", "transparent"), r#"<text:p><text:span text:style-name="T1">clear</text:span></text:p>"#);
    assert_eq!(background(only(&doc)), None);
}

#[test]
fn a_span_that_clears_the_highlight_of_its_paragraph_is_a_word_without_one() {
    let auto = format!(
        "{}{}",
        r##"<style:style style:name="P1" style:family="paragraph"><style:text-properties fo:background-color="#00ff00"/></style:style>"##,
        lit("T1", "transparent")
    );
    let doc = read(&auto, r#"<text:p text:style-name="P1">a <text:span text:style-name="T1">b</text:span></text:p>"#);
    assert_eq!(background(only(&doc)), None);
}

#[test]
fn a_field_counts_as_a_word() {
    let doc =
        read(&lit("T1", "#ff0000"), r#"<text:p><text:span text:style-name="T1">page </text:span><text:page-number>1</text:page-number></text:p>"#);
    assert_eq!(background(only(&doc)), None);
}

#[test]
fn a_shape_with_no_words_has_no_background() {
    let doc = read(&lit("T1", "#000000"), r#"<text:p><text:span text:style-name="T1"> </text:span></text:p>"#);
    assert_eq!(background(only(&doc)), None);
}
