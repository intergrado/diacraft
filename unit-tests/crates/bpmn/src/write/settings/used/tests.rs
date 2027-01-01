use diacraft_container::xml::parse;

use super::*;

fn used(text: &str) -> Vec<String> {
    Used::of(&parse(text.as_bytes()).unwrap()).into_iter().map(str::to_owned).collect()
}

#[test]
fn the_prefixes_of_a_setting_are_found_in_the_order_of_their_first_use() {
    let declared =
        r#"xmlns:a="urn:a" xmlns:b="urn:b" xmlns:c="urn:c" xmlns:d="urn:d" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns="urn:e""#;
    for (text, found) in [
        // Its own name, then each attribute with the words in its value, then what is in it.
        (format!("<c:x {declared} b:k=\"a:v\"><d:y/></c:x>"), &["c", "b", "a", "d"][..]),
        (format!("<a:x {declared}>see b:x, 12:30 and http://c</a:x>"), &["a", "b"]),
        (format!("<a:x {declared}>see <![CDATA[b:x]]></a:x>"), &["a", "b"]),
        (format!("<a:x {declared}>c<![CDATA[:x]]></a:x>"), &["a", "c"]),
        (format!("<a:x {declared}><!-- b:x --><?go c:x?></a:x>"), &["a"]),
        // A name without a prefix, and a type that is named without one.
        (format!("<x {declared}/>"), &[""]),
        (format!("<a:x {declared} k=\"1\"/>"), &["a"]),
        (format!("<a:x {declared} xsi:type=\"Kind\"/>"), &["a", "xsi", ""]),
        (format!("<a:x {declared} xsi:type=\"b:Kind\"/>"), &["a", "xsi", "b"]),
        (format!("<a:x {declared} b:type=\"Kind\"/>"), &["a", "b"]),
    ] {
        assert_eq!(used(&text), found, "{text}");
    }
}

#[test]
fn what_is_declared_further_in_is_not_taken_from_the_start_tag() {
    assert_eq!(used(r#"<a:x xmlns:a="urn:a" xmlns:b="urn:b"><b:y xmlns:b="urn:c"/></a:x>"#), ["a"]);
    // It ends with its element.
    assert_eq!(used(r#"<a:x xmlns:a="urn:a" xmlns:b="urn:b"><b:y xmlns:b="urn:c"/><b:y/></a:x>"#), ["a", "b"]);
    // One that says the same again is not written, so the start tag's is needed.
    assert_eq!(used(r#"<a:x xmlns:a="urn:a" xmlns:b="urn:b"><b:y xmlns:b="urn:b"/></a:x>"#), ["a", "b"]);
    assert_eq!(used(r#"<a:x xmlns:a="urn:a"><y xmlns="urn:c"/></a:x>"#), ["a"]);
    // A name in no namespace, for which nothing is declared.
    assert_eq!(used(r#"<a:x xmlns:a="urn:a"><y/></a:x>"#), ["a", ""]);
}

#[test]
fn a_word_that_nothing_declares_is_only_a_word() {
    assert_eq!(used(r#"<a:x xmlns:a="urn:a" k="z:1">z:2</a:x>"#), ["a"]);
}
