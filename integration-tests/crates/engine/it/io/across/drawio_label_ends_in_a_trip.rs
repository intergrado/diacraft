//! The empty lines a draw.io label ends with are the same lines after a save as `.drawio` and an open: a
//! text's last line feed adds no line and is not written, and draw.io's line feed at the end of a value is read as a line.

use diacraft_doc::{Document, TextPart};

use crate::io::formats::drawiofile::drawio_save_shapes::{letter, one_page, rect, reopen, save};

/// A file of one box a value.
fn file(values: &[&str]) -> String {
    let cells: String = values
        .iter()
        .enumerate()
        .map(|(n, value)| {
            let x = 20 + n * 100;
            format!(
                "<mxCell id=\"c{n}\" value=\"{value}\" style=\"whiteSpace=wrap;html=1;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{x}\" y=\"20\" width=\"80\" height=\"80\" as=\"geometry\"/></mxCell>"
            )
        })
        .collect();
    format!(
        "<mxfile><diagram id=\"a\" name=\"Page-1\"><mxGraphModel page=\"1\" pageWidth=\"1100\" pageHeight=\"850\"><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{cells}</root></mxGraphModel></diagram></mxfile>"
    )
}

/// The characters of each shape of the first page, in the order of the page's shapes, which is the file's.
pub(crate) fn texts(doc: &Document) -> Vec<String> {
    let page = doc.first_foreground_page().expect("a page");
    page.shapes
        .iter()
        .map(|shape| {
            shape.text.as_deref().map_or_else(String::new, |text| {
                text.parts
                    .iter()
                    .filter_map(|part| match part {
                        TextPart::Chars(chars) => Some(chars.to_string()),
                        _ => None,
                    })
                    .collect()
            })
        })
        .collect()
}

#[test]
fn the_empty_lines_a_label_ends_with_stay_through_two_trips() {
    let values =
        ["word", "word&#xa;", "word&#xa;&#xa;", "&#xa;word&#xa;", "&lt;div&gt;word&lt;/div&gt;&#xa;", "word&lt;div&gt;&lt;br&gt;&lt;/div&gt;"];
    let opened = reopen(&file(&values));
    let first = texts(&opened);
    assert_eq!(first, ["word", "word\n\n", "word\n\n\n", "\u{2028}word\n\n", "word\n\n", "word\n\n"]);
    let (once, _) = save(&opened);
    let again = reopen(&once);
    assert_eq!(texts(&again), first, "{once}");
    let (twice, _) = save(&again);
    assert_eq!(texts(&reopen(&twice)), first, "{twice}");
}

#[test]
fn a_break_that_ends_a_text_and_draws_no_line_gains_none_in_a_trip() {
    for (text, read_back) in [("word\u{2028}", "word"), ("word\u{2028}\u{2028}", "word\n\n")] {
        let doc = one_page(letter().shape(rect(1, 2.0, 2.0, 1.0, 1.0).text(text)));
        let (xml, _) = save(&doc);
        assert_eq!(texts(&reopen(&xml)), [read_back], "{xml}");
    }
}
