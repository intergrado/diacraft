//! What the pictures of diagram programs hold that a browser draws and the reader has to: a `switch` with web content and a fall-back
//! beside it, and font names that no grammar takes.

use diacraft_svg::read::{Feature, Limits, ReadError, read};

use crate::read_support::*;

/// The attribute a program writes to say that web content needs a viewer that takes it.
const NEEDS_WEB: &str = "requiredFeatures=\"http://www.w3.org/TR/SVG11/feature#Extensibility\"";

/// The web content of a label, with the attributes a program writes on it.
fn web(attributes: &str) -> String {
    format!("<foreignObject width=\"100%\" height=\"100%\" {attributes}><div xmlns=\"http://www.w3.org/1999/xhtml\">web</div></foreignObject>")
}

fn page(body: &str) -> String {
    drawing(2.0, 1.0, body)
}

/// The words of the one label of `body`.
fn words(body: &str) -> String {
    let s = ok(&page(body));
    let shapes = top(&s);
    assert_eq!(shapes.len(), 1, "one label: {body}");
    text_of(shapes[0])
}

#[test]
fn a_switch_with_web_content_is_drawn_by_the_fall_back_beside_it() {
    for attributes in [NEEDS_WEB, "", "requiredExtensions=\"http://www.w3.org/1999/xhtml\""] {
        let body = format!("<switch>{}<text x=\"10\" y=\"50\">plain</text></switch>", web(attributes));
        assert_eq!(words(&body), "plain", "{attributes}");
    }
    // What holds the fall-back is a `g` as well. A `g` is a group, so the words are in its one member.
    let body = format!("<switch>{}<g><text x=\"10\" y=\"50\">plain</text></g></switch>", web(NEEDS_WEB));
    let s = ok(&page(&body));
    let shapes = top(&s);
    assert_eq!(shapes.len(), 1, "one group");
    let members: Vec<String> = shapes[0].children.iter().map(|c| text_of(c)).collect();
    assert_eq!(members, ["plain"]);
}

#[test]
fn web_content_with_nothing_to_fall_back_to_refuses_the_drawing() {
    let lone = format!("<switch>{}</switch><rect width=\"10\" height=\"10\"/>", web(NEEDS_WEB));
    let bare = format!("<switch>{}</switch><rect width=\"10\" height=\"10\"/>", web(""));
    // A title is nothing to fall back to.
    let titled = format!("<switch>{}<title>words</title><desc>more</desc></switch><rect width=\"10\" height=\"10\"/>", web(NEEDS_WEB));
    // The inner switch has nothing but the web content, and it is the outer one's choice.
    let nested = format!("<switch><switch>{}</switch><text y=\"50\">plain</text></switch>", web(NEEDS_WEB));
    for body in [lone, bare, titled, nested] {
        assert_eq!(refused(&page(&body)), ReadError::Unsupported { features: vec![Feature::ForeignContent] }, "{body}");
    }
}

#[test]
fn a_switch_of_a_thousand_children_reads_within_its_budgets() {
    let body = format!("<switch>{}<text x=\"10\" y=\"50\">plain</text></switch>", web(NEEDS_WEB).repeat(1_000));
    assert_eq!(words(&body), "plain");
    let small = Limits { max_walked_bytes: 4_096, ..Limits::default() };
    assert!(matches!(read(page(&body).as_bytes(), &small), Err(ReadError::TooLarge { .. })), "the walk is charged");
}

#[test]
fn switches_inside_one_another_are_bounded() {
    let body = format!("{}<rect width=\"10\" height=\"10\"/>{}", "<switch>".repeat(200), "</switch>".repeat(200));
    // Past the depth the XML reader or the walk takes: a refusal in words, and no overflow.
    assert!(matches!(refused(&page(&body)), ReadError::TooLarge { .. } | ReadError::Xml { .. }));
}

#[test]
fn a_font_name_no_grammar_takes_is_read_up_to_its_comma() {
    for (name, font) in [("3of9", "3of9"), ("Proxy 3", "Proxy 3"), ("@Arial", "@Arial"), ("A&amp;B", "A&B")] {
        let cases = [
            format!("<text y=\"50\" style=\"font-family:{name}\">a</text>"),
            format!("<text y=\"50\" style=\"font-family:{name}, serif\">a</text>"),
            format!("<text y=\"50\" font-family=\"{name},Arial\">a</text>"),
            format!("<style>.f {{ font-family: {name} }}</style><text y=\"50\" class=\"f\">a</text>"),
            format!("<text y=\"50\" style=\"font: 20px {name}\">a</text>"),
        ];
        for body in cases {
            let s = ok(&page(&body));
            let label = top(&s)[0];
            assert_eq!(row_txt(&label.sheet, "Character", 0, "Font").as_deref(), Some(font), "{body}");
        }
    }
    // A name that is good is kept when a later one of its list is not.
    let s = ok(&page("<text y=\"50\" font-family=\"Arial, 3of9\">a</text>"));
    assert_eq!(row_txt(&top(&s)[0].sheet, "Character", 0, "Font").as_deref(), Some("Arial"));
}

#[test]
fn a_font_name_with_nothing_before_its_comma_refuses_nothing() {
    for name in [",A", "  ,  ", "&#x7f;", "&quot;", "'", "%%%%"] {
        ok(&page(&format!("<text y=\"50\" font-family=\"{name}\">a</text>")));
    }
}
