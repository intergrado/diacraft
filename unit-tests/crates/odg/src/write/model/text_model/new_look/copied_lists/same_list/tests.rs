use std::sync::Arc;

use diacraft_doc::{RawAttrs, RawNode};

use super::*;

fn el(name: &str, attrs: &[(&str, &str)], children: Vec<RawElement>) -> RawElement {
    let mut held = RawAttrs::new();
    for (name, value) in attrs {
        held.push(name, value);
    }
    RawElement { name: Arc::from(name), attrs: held, children: children.into_iter().map(RawNode::Element).collect() }
}

/// A level of the bullet `●` whose letters have the attributes `look`.
fn level(look: &[(&str, &str)]) -> RawElement {
    el("text:list-level-style-bullet", &[("text:level", "1"), ("text:bullet-char", "●")], vec![el("style:text-properties", look, Vec::new())])
}

fn row(size: Option<f64>, font: Option<&str>) -> ListSpec {
    ListSpec { bullet: "●".to_owned(), symbol: false, font: font.map(str::to_owned), size, gap: None, ind_left: Some(0.5), ind_first: Some(-0.25) }
}

fn no_face(_: &str) -> Option<String> {
    None
}

fn check_mark(level: &RawElement, spec: &ListSpec, by_widths: bool) -> bool {
    has_the_mark(level, spec, by_widths, &no_face)
}

#[test]
fn a_level_has_the_mark_of_the_row_that_was_read_of_it() {
    assert!(check_mark(&level(&[("fo:color", "#00aa00")]), &row(Some(-0.45), None), true), "a level by widths that states no size");
    assert!(check_mark(&level(&[]), &row(None, None), false), "a level by its alignment that states none");
    assert!(check_mark(&level(&[("fo:font-size", "100%")]), &row(None, None), true));
    assert!(check_mark(&level(&[("fo:font-size", "75%")]), &row(Some(-0.75), None), true));
    assert!(check_mark(&level(&[("fo:font-size", "36pt")]), &row(Some(0.5), None), true));
    assert!(check_mark(&level(&[("fo:font-family", "'Open Symbol'"), ("fo:font-size", "100%")]), &row(None, Some("Open Symbol")), true));
}

#[test]
fn another_mark_another_size_and_another_face_are_another_list() {
    let read = level(&[("fo:font-size", "75%")]);
    assert!(!check_mark(&read, &row(Some(-0.8), None), true));
    assert!(!check_mark(&read, &row(None, None), true));
    assert!(!check_mark(&read, &row(Some(-0.75), Some("Carlito")), true));
    assert!(!check_mark(&read, &ListSpec { bullet: "-".to_owned(), ..row(Some(-0.75), None) }, true));
}

#[test]
fn a_face_name_is_looked_up_in_the_declarations_before_its_family_is_compared() {
    let faces = |name: &str| (name == "F1").then(|| "Liberation Serif".to_owned());
    let named = level(&[("style:font-name", "F1"), ("fo:font-size", "100%")]);
    assert!(has_the_mark(&named, &row(None, Some("Liberation Serif")), true, &faces));
    assert!(!has_the_mark(&named, &row(None, Some("F1")), true, &faces));
}

#[test]
fn a_level_of_the_symbol_face_is_a_row_s_number_only_where_a_reader_takes_it_so() {
    let number = |size| ListSpec { symbol: true, ..row(size, None) };
    let ours = |size: &str, said: Option<&str>| {
        let mut look = vec![("fo:font-family", "OpenSymbol"), ("fo:font-size", size)];
        look.extend(said.map(|said| ("diacraft:bullet-number", said)));
        level(&look)
    };
    assert!(check_mark(&ours("100%", None), &number(None), true), "at its own size it needs no word");
    assert!(!check_mark(&ours("45%", None), &number(Some(-0.45)), true), "another program's list at its size");
    assert!(check_mark(&ours("45%", Some("true")), &number(Some(-0.45)), true));
}

#[test]
fn the_indents_that_an_alignment_states_are_the_lists() {
    let aligned = |attrs: &[(&str, &str)]| {
        let alignment = el("style:list-level-label-alignment", attrs, Vec::new());
        el("text:list-level-style-bullet", &[], vec![el("style:list-level-properties", &[], vec![alignment])])
    };
    let row = row(None, None);
    assert!(has_the_indents(&aligned(&[("fo:margin-left", "0.5in"), ("fo:text-indent", "-0.25in")]), &row));
    assert!(has_the_indents(&aligned(&[]), &row), "what it leaves to the paragraph is no part of the list");
    assert!(!has_the_indents(&aligned(&[("fo:margin-left", "0.75in")]), &row));
}
