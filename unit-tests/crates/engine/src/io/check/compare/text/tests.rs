use diacraft_doc::RawAttrs;

use super::*;

fn mark(attrs: &[(&str, &str)]) -> RawNode {
    RawNode::Element(RawElement { name: Arc::from("text:bookmark"), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children: Vec::new() })
}

/// The element of a field called `name` that shows `3` and has `attrs`.
fn field(name: &str, attrs: &[(&str, &str)]) -> RawElement {
    RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children: vec![RawNode::Text(Arc::from("3"))] }
}

/// A field whose row holds everything is compared by its row, and one that says more is asked for where it stands.
#[test]
fn a_field_is_plain_when_its_element_says_no_more_than_its_row() {
    for (name, attrs) in [
        ("text:page-number", &[][..]),
        ("text:date", &[("text:date-value", "2026-03-04")]),
        ("text:date", &[("text:date-value", "2026-03-04T10:20:30")]),
        ("text:time", &[("text:time-value", "15:28:00")]),
        ("t:time", &[("t:time-value", "2026-03-04T15:28:00")]),
    ] {
        assert!(is_plain_field(&field(name, attrs)), "{name} {attrs:?}");
    }
    for (name, attrs) in [
        ("text:page-number", &[("text:select-page", "next")][..]),
        ("text:date", &[]),
        ("text:date", &[("text:date-value", "2026-03-04+02:00")]),
        ("text:date", &[("text:date-value", "2026-03-04T10:20:30.5")]),
        ("text:date", &[("text:date-value", "2026-02-30")]),
        ("text:date", &[("text:date-value", "2026-03-04"), ("text:fixed", "true")]),
        ("text:date", &[("text:date-value", "2026-03-04"), ("style:data-style-name", "D1")]),
        ("text:date", &[("other:date-value", "2026-03-04")]),
        ("text:date", &[("text:time-value", "15:28:00")]),
        ("text:time", &[("text:time-value", "15:28:00Z")]),
        ("text:title", &[]),
    ] {
        assert!(!is_plain_field(&field(name, attrs)), "{name} {attrs:?}");
    }
    let mut nested = field("text:date", &[("text:date-value", "2026-03-04")]);
    nested.children.push(mark(&[("text:name", "here")]));
    assert!(!is_plain_field(&nested), "a mark inside a field is no part of its row");
}

#[test]
fn a_mark_is_held_whatever_namespaces_it_declares() {
    let (bare, declared) = (mark(&[("text:name", "here")]), mark(&[("text:name", "here"), ("xmlns:text", "urn:x")]));
    assert!(is_held(&bare, &declared, false) && is_held(&declared, &bare, false));
    assert!(!is_held(&mark(&[("text:name", "there")]), &bare, true), "another mark is none");
}

#[test]
fn the_name_of_a_mark_is_asked_for_but_in_a_shape_that_is_new_to_the_file() {
    let (named, bare) = (mark(&[("text:name", "here"), ("xml:id", "m1")]), mark(&[("text:name", "here")]));
    assert!(is_held(&bare, &named, true));
    assert!(!is_held(&bare, &named, false), "the mark of a shape of the file keeps its name");
    assert!(!is_held(&RawNode::Text(Arc::from("here")), &named, true));
}
