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

/// A recorded colour that only says the colour of its run's own row is not asked for apart from the row. Another colour, a row that states none and a record that says more are.
#[test]
fn a_recorded_colour_is_passed_over_only_where_the_runs_own_row_says_the_same() {
    let row = stamp_text_row(&diacraft_doc::Row::default());
    let run = |attrs: &[(&str, &str)]| OdfRun {
        from: 0,
        to: 4,
        style: OdfTextStyle {
            stamp: Some(row),
            held: vec![HeldStyleValue {
                group: TextGroup::Color,
                stamp: None,
                attrs: RawAttrs::from_pairs(attrs.iter().copied()),
                kept: diacraft_doc::Passthrough::new(),
            }],
            ..OdfTextStyle::default()
        },
        element: None,
    };
    let white = HashMap::from([(row, "#FFFFFF")]);
    let asked = |attrs: &[(&str, &str)], colours: &HashMap<Stamp, &str>| {
        without_colours_the_cells_say(Cow::Owned(vec![run(attrs)]), colours)[0].style.held.len()
    };
    assert_eq!(asked(&[("fo:color", "#ffffff")], &white), 0);
    assert_eq!(asked(&[("fo:color", "#00ff00")], &white), 1, "the row says another colour");
    assert_eq!(asked(&[("fo:color", "#ffffff")], &HashMap::new()), 1, "the row says no colour");
    assert_eq!(asked(&[("fo:color", "#ffffff"), ("style:use-window-font-color", "false")], &white), 1, "the record says more");
}
