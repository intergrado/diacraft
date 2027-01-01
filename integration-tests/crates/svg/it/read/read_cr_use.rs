//! A copy drawn by `use`, and the names of what it copies (CodeRabbit s3-07 #3, #9, #10, #14).

use diacraft_svg::read::ReadError;

use crate::read_support::*;

fn square(body: &str) -> String {
    drawing(4.0, 4.0, body)
}

#[test]
fn a_uses_own_size_leaves_the_targets_unread() {
    let copy =
        |sized: &str, own: &str| format!("<defs><svg id=\"s\" {sized}><rect width=\"10\" height=\"10\"/></svg></defs><use href=\"#s\" {own}/>");
    ok(&square(&copy("width=\"auto\" height=\"10\"", "width=\"40\"")));
    ok(&square(&copy("width=\"10\" height=\"auto\"", "height=\"40\"")));
    ok(&square(&copy("width=\"auto\" height=\"auto\"", "width=\"40\" height=\"40\"")));
    // The control: with no size of the use's own the target's is read.
    assert!(matches!(refused(&square(&copy("width=\"wide\"", ""))), ReadError::Malformed { element: "use", .. }));
}

#[test]
fn a_use_of_an_svg_draws_it_with_its_own_transform() {
    let pin_x = |own: &str, at: &str| {
        let copy =
            format!("<defs><svg id=\"s\" width=\"100\" height=\"100\"{own}><rect width=\"10\" height=\"10\"/></svg></defs><use href=\"#s\"{at}/>");
        num(&top(&ok(&square(&copy)))[0].sheet, "PinX")
    };
    close(pin_x("", ""), 0.05, "no transform");
    close(pin_x(" transform=\"translate(200 0)\"", ""), 2.05, "moved by the svg's transform");
    // The use's own x comes first, as `translate(5) scale(2)`: 0 to 10 goes to 5 to 25.
    close(pin_x(" transform=\"scale(2)\"", " x=\"5\""), 0.15, "after the use's x");
}

#[test]
fn a_copys_names_are_read_where_the_target_is_declared() {
    const SVG: &str = "http://www.w3.org/2000/svg";
    // Declared under a prefix of SVG, used where the prefix means nothing: drawn.
    let by_prefix = format!("<defs xmlns:s=\"{SVG}\"><s:rect id=\"r\" width=\"10\" height=\"10\"/></defs><use href=\"#r\"/>");
    assert_eq!(ok(&square(&by_prefix)).ids.len(), 1);
    let group = format!("<defs xmlns:s=\"{SVG}\"><s:g id=\"g\"><s:rect width=\"10\" height=\"10\"/></s:g></defs><use href=\"#g\"/>");
    assert_eq!(ok(&square(&group)).ids.len(), 1);
    let symbol = format!("<defs xmlns:s=\"{SVG}\"><s:symbol id=\"y\"><s:rect width=\"10\" height=\"10\"/></s:symbol></defs><use href=\"#y\"/>");
    assert_eq!(ok(&square(&symbol)).ids.len(), 1);
    // Declared under a prefix of another language, used where the same prefix means SVG: not drawn.
    let foreign = format!(
        "<defs xmlns:x=\"urn:other\"><x:rect id=\"r\" width=\"10\" height=\"10\"/><x:symbol id=\"s\"><rect width=\"10\" height=\"10\"/></x:symbol></defs>\
         <g xmlns:x=\"{SVG}\"><use href=\"#r\"/><use href=\"#s\"/></g><rect x=\"50\" width=\"5\" height=\"5\"/>"
    );
    assert_eq!(ok(&square(&foreign)).ids.len(), 1);
}

#[test]
fn a_root_with_an_empty_namespace_is_read_as_a_root_with_none() {
    // `xmlns=""` takes the default namespace away: the element is in no namespace, as one that declares none (XML Namespaces 1.0, 6.2).
    let bare = "<svg xmlns=\"\" width=\"1in\" height=\"1in\" viewBox=\"0 0 100 100\"><g><rect width=\"10\" height=\"10\"/></g></svg>";
    assert_eq!(ok(bare).ids.len(), 1);
    // Inside a drawing of SVG's namespace, an element that takes it away is of no SVG.
    assert_eq!(ok(&square("<g xmlns=\"\"><rect width=\"10\" height=\"10\"/></g><rect x=\"50\" width=\"5\" height=\"5\"/>")).ids.len(), 1);
}
