//! A list and a heading stay round the words of a drawing that is saved from the model (a `.diacraft` that came from an `.odg`) after a person changed those words:
//! the paragraph whose letters changed is the file's still, a line typed in a list is an item of it, and a list that a line leaves goes on after it.

use std::sync::Arc;

use diacraft_doc::{Document, Text, TextPart};
use diacraft_odg::{Limits, SaveNote, WriteOptions, read, write_with};

use super::model_text::{STYLES, content_of, drawing_with, first_shape, model_of, row, section};
use crate::write::model::shapes_as_read::visit_styles::through_codec;

/// A numbered list of three items, whose first number is 4.
const NUMBERED: &str = concat!(
    r#"<text:list xml:id="list1" text:style-name="L2"><text:list-item text:start-value="4"><text:p>one</text:p></text:list-item>"#,
    r#"<text:list-item><text:p>two</text:p></text:list-item><text:list-item><text:p>three</text:p></text:list-item></text:list>"#
);

/// The start tag of the numbered list, and of its first item.
const OPENS: &str = r#"<text:list xml:id="list1" text:style-name="L2"><text:list-item text:start-value="4">"#;

/// The start tag of the numbered list where it goes on after a line left it.
const GOES_ON: &str = r#"<text:list text:style-name="L2" text:continue-numbering="true"><text:list-item>"#;

/// Changes the text of the only shape of `doc`: `change` is given its parts.
fn edit(doc: &mut Document, change: impl Fn(&mut Vec<TextPart>)) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    let mut text: Text = (**shape.text.as_ref().unwrap()).clone();
    change(&mut text.parts);
    shape.text = Some(Arc::new(text));
}

/// The letters `old` of the text are `new`.
fn retype(doc: &mut Document, old: &str, new: &str) {
    edit(doc, |parts| {
        let mut changed = 0;
        for part in parts {
            if let TextPart::Chars(letters) = part
                && letters.contains(old)
            {
                *part = TextPart::Chars(Arc::from(letters.replacen(old, new, 1)));
                changed += 1;
            }
        }
        assert_eq!(changed, 1, "the letters {old:?} are in one part of the text");
    });
}

/// The drawing of the text `inner` as a `.diacraft` holds it.
fn kept(inner: &str) -> Document {
    through_codec(&model_of(&drawing_with(STYLES, inner)))
}

/// What the save of `doc` from the model writes in its shape, before the shape's geometry, and the classes of its notes.
#[track_caller]
fn saved(doc: &Document) -> (String, Vec<&'static str>) {
    let written = write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("the save is refused: {e}"));
    let (back, _) = read(&written.bytes, &Limits::default()).unwrap_or_else(|e| panic!("the file does not read: {e}"));
    let letters = |doc: &Document| -> String {
        let text = first_shape(doc).text.clone().unwrap();
        text.parts.iter().filter_map(|part| if let TextPart::Chars(letters) = part { Some(&**letters) } else { None }).collect()
    };
    assert_eq!(letters(&back), letters(doc), "the letters read back");
    let content = content_of(&written.bytes);
    let (_, shape) = content.split_once("<draw:custom-shape").unwrap();
    let (_, inner) = shape.split_once('>').unwrap();
    let (inner, _) = inner.split_once("<draw:enhanced-geometry").unwrap();
    (inner.to_owned(), written.notes.iter().map(SaveNote::class).collect())
}

/// The text `inner` is written as `after` once the letters `old` are `new`, and nothing is said of it.
#[track_caller]
fn typed(inner: &str, (old, new): (&str, &str), after: &str) {
    let mut doc = kept(inner);
    retype(&mut doc, old, new);
    let (written, notes) = saved(&doc);
    assert_eq!(written, after, "{old:?} typed over with {new:?}");
    assert!(notes.is_empty(), "{old:?} typed over with {new:?}: {notes:?}");
}

#[test]
fn a_heading_whose_words_change_is_a_heading_still() {
    let heading = r#"<text:h text:outline-level="2" text:style-name="P1">Head</text:h><text:p>words</text:p>"#;
    typed(heading, ("Head", "Heading"), &heading.replace("Head", "Heading"));
    typed(heading, ("Head", "Other"), &heading.replace("Head", "Other"));
    typed(heading, ("words", "other words"), &heading.replace("words", "other words"));
}

#[test]
fn an_item_whose_words_change_stays_in_its_list() {
    for item in ["one", "two", "three"] {
        typed(NUMBERED, (item, "other"), &NUMBERED.replace(item, "other"));
    }
    let mut doc = kept(NUMBERED);
    for item in ["one", "two", "three"] {
        retype(&mut doc, item, &format!("{item} more"));
    }
    assert_eq!(saved(&doc).0, NUMBERED.replace("</text:p>", " more</text:p>"), "every item");
}

#[test]
fn a_bulleted_item_whose_words_change_stays_in_its_list() {
    let bulleted = NUMBERED.replace("L2", "L1").replace(r#" text:start-value="4""#, "");
    typed(&bulleted, ("two", "other"), &bulleted.replace("two", "other"));
}

#[test]
fn a_line_typed_in_a_list_is_an_item_of_it() {
    let item = |words: &str| format!("<text:list-item><text:p>{words}</text:p></text:list-item>");
    typed(NUMBERED, ("one", "one\nmore"), &NUMBERED.replace(&item("two"), &[item("more"), item("two")].concat()));
    typed(NUMBERED, ("three", "three\nmore\nlast"), &NUMBERED.replace(&item("three"), &[item("three"), item("more"), item("last")].concat()));
    typed(NUMBERED, ("two", "2\nmore"), &NUMBERED.replace(&item("two"), &[item("2"), item("more")].concat()));
}

#[test]
fn a_line_typed_between_two_paragraphs_of_one_item_is_an_item_that_the_second_goes_on_in() {
    let pair = r#"<text:list text:style-name="L2"><text:list-item><text:p>one</text:p><text:p>two</text:p></text:list-item></text:list>"#;
    typed(pair, ("one", "one\nmore"), &pair.replace("one</text:p>", "one</text:p></text:list-item><text:list-item><text:p>more</text:p>"));
}

#[test]
fn a_line_typed_in_the_header_of_a_list_is_a_paragraph_of_it() {
    let header = concat!(
        r#"<text:list text:style-name="L2"><text:list-header><text:p>one</text:p></text:list-header>"#,
        r#"<text:list-item><text:p>two</text:p></text:list-item></text:list>"#
    );
    typed(header, ("one", "one\nmore"), &header.replace("one</text:p>", "one</text:p><text:p>more</text:p>"));
    typed(header, ("two", "other"), &header.replace("two", "other"));
}

#[test]
fn a_line_typed_in_a_list_inside_a_list_is_an_item_of_the_inner_one() {
    let nested = concat!(
        r#"<text:list text:style-name="L2"><text:list-item><text:p>one</text:p><text:list><text:list-item><text:p>in</text:p></text:list-item></text:list></text:list-item>"#,
        r#"<text:list-item><text:p>two</text:p></text:list-item></text:list>"#
    );
    typed(nested, ("in", "in\nmore"), &nested.replace("in</text:p>", "in</text:p></text:list-item><text:list-item><text:p>more</text:p>"));
    typed(nested, ("two", "other"), &nested.replace("two", "other"));
}

#[test]
fn a_line_typed_after_a_paragraph_before_a_list_is_in_no_list() {
    let text = format!("<text:p>before</text:p>{NUMBERED}<text:p>after</text:p>");
    typed(&text, ("before", "before\nmore\nlast"), &text.replace("before</text:p>", "before</text:p><text:p>more</text:p><text:p>last</text:p>"));
    typed(&text, ("after", "after\nmore"), &text.replace("after</text:p>", "after</text:p><text:p>more</text:p>"));
}

#[test]
fn a_list_whose_first_item_is_taken_out_keeps_its_style() {
    let mut doc = kept(NUMBERED);
    retype(&mut doc, "one\n", "");
    let after = r#"<text:list xml:id="list1" text:style-name="L2"><text:list-item><text:p>two</text:p></text:list-item><text:list-item><text:p>three</text:p></text:list-item></text:list>"#;
    assert_eq!(saved(&doc).0, after);
}

/// The second item is centred, so that its row says no list, and the list is cut there.
#[test]
fn a_list_goes_on_with_its_numbers_after_a_line_that_left_it() {
    let mut doc = kept(NUMBERED);
    edit(&mut doc, |parts| {
        *parts = vec![
            TextPart::Chars(Arc::from("one\n")),
            TextPart::Pp(1),
            TextPart::Chars(Arc::from("two\n")),
            TextPart::Pp(0),
            TextPart::Chars(Arc::from("three")),
        ];
    });
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.sections.retain(|section| section.name.as_str() != "Paragraph");
    sheet.sections.push(Arc::new(section("Paragraph", vec![row(1, &[("HorzAlign", 2.0)])])));
    let (written, _) = saved(&doc);
    assert!(written.starts_with(&format!("{OPENS}<text:p>one</text:p></text:list-item></text:list><text:p ")), "{written}");
    assert!(written.ends_with(&format!(">two</text:p>{GOES_ON}<text:p>three</text:p></text:list-item></text:list>")), "{written}");
}

#[test]
fn what_stood_beside_the_items_of_a_list_whose_words_change_stays_there() {
    let marked = NUMBERED.replacen("</text:list-item>", "</text:list-item><text:soft-page-break/>", 1);
    typed(&marked, ("one", "other"), &marked.replace("one", "other"));
    typed(&marked, ("two", "other"), &marked.replace("two", "other"));
}
