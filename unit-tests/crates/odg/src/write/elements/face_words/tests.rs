use std::sync::Arc;

use diacraft_doc::TextPart;

use super::*;

/// The part `bytes` and the kids of a shape whose text and other children are the elements `units`, by the place each has in the part.
fn part(units: &[&str], kid: impl Fn(&str, usize, usize) -> Kid) -> (String, Vec<Kid>) {
    let mut bytes = String::from("<draw:custom-shape>");
    let mut kids = Vec::new();
    for unit in units {
        let lead = bytes.len();
        bytes.push_str(unit);
        kids.push(kid(unit, lead, bytes.len()));
    }
    bytes.push_str("</draw:custom-shape>");
    (bytes, kids)
}

/// The kid that the unit from `lead` to `end` is: a paragraph, a list, a page break, or a title for any other element.
fn kid(unit: &str, lead: usize, end: usize) -> Kid {
    let at = lead + unit.find('<').unwrap_or_default();
    if unit.contains("<text:soft-page-break") {
        Kid::Break { lead, end }
    } else if unit.contains("<text:list") {
        Kid::List { lead, end, scope: 0 }
    } else if unit.contains("<text:p") {
        Kid::Para { open: (at, at), empty: false, close_start: end, end, scope: 0, lead, item: None, list: None }
    } else {
        Kid::Alt { desc: false, plain: true, lead, end, content: (at, at) }
    }
}

/// The text of each range of the shape's text.
fn ranges(units: &[&str]) -> Vec<String> {
    let (bytes, kids) = part(units, kid);
    text_ranges(bytes.as_bytes(), &kids).into_iter().map(|(from, to)| bytes[from..to].to_owned()).collect()
}

#[test]
fn the_text_of_a_shape_is_one_range_from_its_first_paragraph_to_its_last_with_what_is_between() {
    let units = ["\n <svg:title>T</svg:title>", "\n <text:p>One</text:p>", "\n <text:soft-page-break/>", "\n <text:list/>", "<text:p/>"];
    assert_eq!(ranges(&units), ["<text:p>One</text:p>\n <text:soft-page-break/>\n <text:list/><text:p/>"]);
    assert!(ranges(&["<svg:title>T</svg:title>"]).is_empty(), "a shape with no paragraph has no text");
}

#[test]
fn a_child_that_is_no_text_divides_the_range_and_is_in_none() {
    assert_eq!(
        ranges(&["<text:p>One</text:p>", "<svg:title>T</svg:title>", " <text:p>Two</text:p>"]),
        ["<text:p>One</text:p>", "<text:p>Two</text:p>"]
    );
}

#[test]
fn a_paragraph_of_a_list_is_in_the_range_of_the_list() {
    let (bytes, mut kids) = part(&["<text:list>...</text:list>"], kid);
    kids.push(Kid::Para { open: (30, 31), empty: true, close_start: 31, end: 31, scope: 0, lead: 30, item: Some(0), list: Some(0) });
    assert_eq!(text_ranges(bytes.as_bytes(), &kids).len(), 1);
}

#[test]
fn the_declarations_of_a_start_tag_are_its_own_with_the_quotes_they_are_written_in() {
    let tag = r#"<d:custom-shape xmlns="urn:a"  xmlns:x='urn:b&amp;c' x:y="1">"#;
    let found = declarations(tag.as_bytes(), (0, tag.len()), &mut WriteWork::default()).unwrap();
    let want = [("", "urn:a", r#" xmlns="urn:a""#), ("x", "urn:b&c", " xmlns:x='urn:b&amp;c'")];
    assert_eq!(found.iter().map(|(p, u, w)| (p.as_str(), u.as_str(), w.as_str())).collect::<Vec<_>>(), want);
}

fn text(parts: Vec<TextPart>) -> Text {
    Text { parts, ..Text::default() }
}

#[test]
fn the_words_of_the_file_are_found_with_and_without_the_line_break_that_ends_them() {
    let words = text(vec![TextPart::Chars(Arc::from("One\nTwo\n"))]);
    assert_eq!(plain_in_file(&words, text_fp("One\nTwo")).as_deref(), Some("One\nTwo"));
    assert_eq!(plain_in_file(&words, text_fp("One\nTwo\n")).as_deref(), Some("One\nTwo\n"));
    assert_eq!(plain_in_file(&words, text_fp("One")), None, "the markup says other words");
}

#[test]
fn a_field_is_the_words_it_shows() {
    let words = text(vec![TextPart::Chars(Arc::from("To ")), TextPart::Fld { ix: 0, text: Arc::from("Ann") }]);
    assert_eq!(plain_in_file(&words, text_fp("To Ann")).as_deref(), Some("To Ann"));
    assert_eq!(plain_in_file(&words, text_fp("To Bo")), None);
}
