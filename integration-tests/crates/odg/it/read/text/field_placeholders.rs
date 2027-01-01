//! A field whose stored words are a placeholder in angle brackets (`<number>`, `<count>`) shows no number: LibreOffice works such a field out, and so does DiaCraft when it opens the drawing. Any other stored
//! words are what the file shows.

use diacraft_doc::{Document, TextPart};

use crate::support::drawing::{Drawing, shape};

fn fields(number: &str, count: &str) -> String {
    format!(
        r#"<draw:rect svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="1cm"><text:p><text:page-number text:select-page="current">{number}</text:page-number> of <text:page-count>{count}</text:page-count></text:p></draw:rect>"#
    )
}

fn words(doc: &Document, page: usize) -> String {
    let text = shape(doc, page, 0).text.as_deref().expect("words");
    text.parts
        .iter()
        .filter_map(|part| match part {
            TextPart::Chars(chars) => Some(chars.as_ref()),
            TextPart::Fld { text, .. } => Some(text.as_ref()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_placeholder_is_worked_out_from_the_page_it_stands_on() {
    let fields = fields("&lt;number&gt;", "&lt;count&gt;");
    let (doc, _) = Drawing::a4().page(&fields).page(&fields).page(&fields).read();
    assert_eq!(words(&doc, 0), "1 of 3");
    assert_eq!(words(&doc, 1), "2 of 3");
    assert_eq!(words(&doc, 2), "3 of 3");
}

#[test]
fn other_stored_words_of_a_field_stay() {
    let (doc, _) = Drawing::a4().page(&fields("iv", "seven")).page("").read();
    assert_eq!(words(&doc, 0), "iv of seven");
}
