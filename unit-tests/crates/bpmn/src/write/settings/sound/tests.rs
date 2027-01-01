use diacraft_container::xml::{Node, parse};

use super::*;

fn is_good(el: &El) -> bool {
    is_sound(el, &mut Names::default())
}

fn el(name: &str, attributes: &[(&str, &str)]) -> El {
    let attrs = attributes.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())).collect();
    El { name: name.to_owned(), attrs, children: Vec::new() }
}

/// `inner` in an element that declares `a`.
fn around(inner: El) -> El {
    El { children: vec![Node::El(inner)], ..el("a:x", &[("xmlns:a", "urn:a")]) }
}

#[test]
fn what_a_file_of_another_program_may_say_is_sound() {
    for text in [
        r#"<a:x xmlns:a="urn:a" a:b="1" b="1" xml:space="preserve"/>"#,
        r#"<x xmlns="urn:a" xmlns:b="urn:b"><b:y b:c="1"/><y xmlns=""/></x>"#,
        "<x/>",
        r#"<a:x xmlns:a="urn:a"><a:y xmlns:a="urn:b"/><a:y/></a:x>"#,
    ] {
        assert!(is_good(&parse(text.as_bytes()).unwrap()), "{text}");
    }
}

#[test]
fn an_element_with_a_name_a_value_or_a_declaration_that_xml_does_not_allow_is_not() {
    let long = "x".repeat(MAX_ATTRIBUTE_BYTES + 1);
    for bad in [
        el("a b", &[]),
        el("", &[]),
        el("1", &[]),
        el("b:x", &[]),
        el(":x", &[]),
        el("a:", &[]),
        el("a:b:c", &[]),
        el("xmlns:x", &[]),
        el("a:x", &[("c d", "1")]),
        el("a:x", &[("b:c", "1")]),
        el("a:x", &[("c", "\u{1}")]),
        el("a:x", &[("c", &long)]),
        el("a:x", &[("c", "1"), ("c", "2")]),
        el("a:x", &[("xmlns:b", "urn:a"), ("a:c", "1"), ("b:c", "2")]),
        el("a:x", &[("xmlns:b", "")]),
        el("a:x", &[("xmlns:xmlns", "urn:b")]),
        el("a:x", &[("xmlns:xml", "urn:b")]),
        el("a:x", &[("xmlns:b", XML)]),
        el("a:x", &[("xmlns", DECLARATIONS)]),
        el("a:x", &[("xmlns:b", "urn:b"), ("xmlns:b", "urn:b")]),
        el("a:x", &[("xmlns:1", "urn:b")]),
    ] {
        let name = bad.name.clone();
        let names: Vec<String> = bad.attrs.iter().map(|(name, _)| name.clone()).collect();
        assert!(!is_good(&around(bad)), "{name} {names:?}");
    }
}

#[test]
fn a_declaration_ends_with_its_element() {
    let first = el("b:y", &[("xmlns:b", "urn:b")]);
    let mut both = around(first);
    assert!(is_good(&both));
    both.children.push(Node::El(el("b:y", &[])));
    assert!(!is_good(&both));
}

#[test]
fn a_value_is_as_long_as_it_stands_in_the_file() {
    assert!(is_value(&"x".repeat(MAX_ATTRIBUTE_BYTES)));
    assert!(!is_value(&"&".repeat(MAX_ATTRIBUTE_BYTES / 4)));
    assert_eq!(escaped_bytes("a\n\"<é"), "a&#10;&quot;&lt;é".len());
}

#[test]
fn a_name_has_one_colon_at_most_and_a_word_on_each_side_of_it() {
    assert_eq!(qualified("a:b"), Some(("a", "b")));
    assert_eq!(qualified("b"), Some(("", "b")));
    for name in ["", ":", ":b", "a:", "a:b:c", "xmlns:a", "a b", "a: b", "1:b", "a:1"] {
        assert_eq!(qualified(name), None, "{name}");
    }
}
