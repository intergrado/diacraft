//! A run that another program hid (`text:display="none"`, ODF 1.4) is no shown word of the model and goes back into an `.odg` hidden, whatever level said it. A run that says `true` or
//! `condition` is shown.

use std::sync::Arc;

use diacraft_doc::{Document, Shape, TextPart};
use diacraft_odg::{OriginalPackage, WriteOptions, Written, write_with};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, move_by, open};

/// The words that another program hid.
const SECRET: &str = "QUIETLY";

const STYLES: &str = concat!(
    r#"<style:style style:name="T1" style:family="text"><style:text-properties text:display="none"/></style:style>"#,
    r#"<style:style style:name="T2" style:family="text"><style:text-properties text:display="true"/></style:style>"#,
    r#"<style:style style:name="T3" style:family="text"><style:text-properties text:display="condition" text:condition="ooow:1==2"/></style:style>"#,
    r#"<style:style style:name="T4" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style>"#,
    r#"<style:style style:name="P9" style:family="paragraph"><style:text-properties text:display="none"/></style:style>"#,
    r#"<style:style style:name="" style:family="paragraph"><style:text-properties fo:font-size="18pt"/></style:style>"#,
);

/// A drawing of one rectangle holding `paragraphs`.
fn rectangle(paragraphs: &str) -> Drawing {
    let shape = format!(r#"<draw:rect draw:layer="layout" svg:x="2cm" svg:y="3cm" svg:width="8cm" svg:height="2cm">{paragraphs}</draw:rect>"#);
    Drawing::a4().auto(STYLES).page(&shape)
}

fn span(style: &str, words: &str) -> String {
    format!(r#"<text:span text:style-name="{style}">{words}</text:span>"#)
}

fn first(doc: &Document) -> &Shape {
    doc.pages.get(0).unwrap().shapes.get(0).unwrap()
}

/// The words the shape shows: the characters of its text.
fn shown(doc: &Document) -> String {
    first(doc).text.iter().flat_map(|t| t.parts.iter()).filter_map(|p| if let TextPart::Chars(c) = p { Some(&**c) } else { None }).collect()
}

fn saved(o: &Open) -> Written {
    write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &WriteOptions::default()).unwrap()
}

fn content(bytes: &[u8]) -> String {
    crate::write::plan::write_core::part(bytes, "content.xml")
}

/// Every time the body of the drawing holds `words`, they stand in a `text:span` whose style says `text:display="none"`. The body alone: DiaCraft's data of a shape, on its style before the body,
/// may hold the words too, and no other program shows it.
#[track_caller]
fn assert_hidden_in(bytes: &[u8], words: &str) {
    let content = content(bytes);
    let body = content.find("<office:body").unwrap_or_else(|| panic!("no body: {content}"));
    let places: Vec<usize> = content[body..].match_indices(words).map(|(at, _)| body + at).collect();
    assert!(!places.is_empty(), "the body holds no {words}: {content}");
    for at in places {
        let open = body + content[body..at].rfind("<text:span ").unwrap_or_else(|| panic!("{words} is in no span: {content}"));
        let tag = &content[open..at];
        assert!(!tag.contains("</text:span>"), "{words} is after its span: {content}");
        let style =
            tag.split("text:style-name=\"").nth(1).and_then(|rest| rest.split('"').next()).unwrap_or_else(|| panic!("a span with no style: {tag}"));
        let def = content.find(&format!("style:name=\"{style}\"")).unwrap_or_else(|| panic!("no style {style}: {content}"));
        let rest = &content[def..];
        let rest = &rest[..rest.find("</style:style>").unwrap_or(rest.len())];
        assert!(rest.contains("text:display=\"none\""), "the style of the words does not hide them: {rest}");
    }
}

fn around() -> Drawing {
    rectangle(&format!("<text:p>AB {}CD</text:p>", span("T1", SECRET)))
}

#[test]
fn a_hidden_run_is_no_shown_word_of_the_model() {
    let o = open(&around());
    assert_eq!(shown(&o.doc), "AB CD");
}

#[test]
fn a_run_that_says_true_or_condition_is_shown() {
    let o = open(&rectangle(&format!("<text:p>AB {}{}</text:p>", span("T2", "CD "), span("T3", "EF"))));
    assert_eq!(shown(&o.doc), "AB CD EF");
}

/// A paragraph's style hides all of its words, and a run of it that says `true` is shown.
#[test]
fn a_paragraph_style_hides_its_words_and_a_run_that_says_true_is_shown() {
    let o = open(&rectangle(&format!("<text:p text:style-name=\"P9\">{SECRET}{}</text:p>", span("T2", "SEEN"))));
    assert_eq!(shown(&o.doc), "SEEN");
}

/// A save of an edit (the shape moved) keeps the words in the file, hidden, and a read of it finds them hidden again.
#[test]
fn a_move_keeps_the_hidden_run_in_the_file() {
    let mut o = open(&around());
    let id = first(&o.doc).id;
    move_by(&mut o.doc, 0, id, 1.0, 0.0);
    let written = saved(&o);
    assert_hidden_in(&written.bytes, SECRET);
    let again = crate::write::plan::write_core::open_bytes(written.bytes);
    assert_eq!(shown(&again.doc), "AB CD");
}

/// Words typed before the hidden run make the paragraph a new one, and the run is written hidden all the same.
#[test]
fn an_edit_of_the_shown_words_writes_the_hidden_run_hidden() {
    for paragraphs in
        [format!("<text:p>AB {}CD</text:p>", span("T1", SECRET)), format!("<text:p>AB {}{}</text:p>", span("T1", SECRET), span("T4", "CD"))]
    {
        let mut o = open(&rectangle(&paragraphs));
        let id = first(&o.doc).id;
        type_at_start(&mut o.doc, id, "1");
        let written = saved(&o);
        assert_hidden_in(&written.bytes, SECRET);
        let again = crate::write::plan::write_core::open_bytes(written.bytes);
        assert_eq!(shown(&again.doc), "1AB CD");
    }
}

/// A drawing made with no file to splice into (a new save of the model) writes the words hidden too.
#[test]
fn a_save_from_the_model_alone_writes_the_words_hidden() {
    let o = open(&around());
    let written = write_with(&o.doc, None, &WriteOptions::default()).unwrap();
    assert_hidden_in(&written.bytes, SECRET);
    let again = crate::write::plan::write_core::open_bytes(written.bytes);
    assert_eq!(shown(&again.doc), "AB CD");
}

/// The hidden words whose look is the paragraph's own (the run states no more than that it is hidden) are written in a span that hides them after an edit of the words before them: the
/// paragraph's style says nothing of hiding, so words in no span would show in another program. Spliced into the file and written from the model alone.
#[test]
fn hidden_words_on_the_paragraphs_own_look_are_never_written_as_shown_words() {
    let paragraph = format!(r#"<text:p text:style-name="">AB {}CD</text:p>"#, span("T1", SECRET));
    for from_the_model in [false, true] {
        let mut o = open(&rectangle(&paragraph));
        let id = first(&o.doc).id;
        type_at_start(&mut o.doc, id, "1");
        let written = if from_the_model { write_with(&o.doc, None, &WriteOptions::default()).unwrap() } else { saved(&o) };
        assert_hidden_in(&written.bytes, SECRET);
        assert_eq!(shown(&crate::write::plan::write_core::open_bytes(written.bytes).doc), "1AB CD", "from the model alone: {from_the_model}");
    }
}

/// A text of hidden words alone is written hidden, and is one the reader reads so again.
#[test]
fn a_text_of_hidden_words_alone_is_written_hidden() {
    let mut o = open(&rectangle(&format!("<text:p>{}</text:p>", span("T1", SECRET))));
    let id = first(&o.doc).id;
    move_by(&mut o.doc, 0, id, 1.0, 0.0);
    let written = saved(&o);
    assert_hidden_in(&written.bytes, SECRET);
    assert_eq!(shown(&crate::write::plan::write_core::open_bytes(written.bytes).doc), "");
}

/// Writes `words` before the first characters of the text of shape `id`.
fn type_at_start(doc: &mut Document, id: u32, words: &str) {
    let shape = crate::write::plan::write_core::shape_mut(doc, 0, id);
    let text = Arc::make_mut(shape.text.as_mut().unwrap());
    let at = text.parts.iter().position(|p| matches!(p, TextPart::Chars(_))).unwrap();
    let TextPart::Chars(c) = &text.parts[at] else { panic!("characters") };
    text.parts[at] = TextPart::Chars(Arc::from(format!("{words}{c}")));
}
