use super::*;

const PAGE: u32 = 4;

fn marks() -> Marks {
    Marks::new(PAGE, "Page-1".to_owned(), false)
}

fn label<'a>(title: &'a str, description: &'a str) -> ShapeLabel<'a> {
    ShapeLabel { title, description, name: "Sheet.1", page: Some(PAGE), id: 1 }
}

/// A shape with no alt text.
fn plain() -> ShapeLabel<'static> {
    label("", "")
}

#[test]
fn a_shape_says_its_title_then_its_description() {
    let said = |title: &str, description: &str| alt_of(&label(title, description));
    assert_eq!(said(" Valve ", "Closes the line").as_deref(), Some("Valve. Closes the line"));
    assert_eq!(said("Is it open?", "Yes").as_deref(), Some("Is it open? Yes"));
    assert_eq!(said("Valve", "").as_deref(), Some("Valve"));
    assert_eq!(said("", "Closes\nthe line").as_deref(), Some("Closes the line"));
    assert_eq!(said("Valve", "Valve").as_deref(), Some("Valve"));
    assert_eq!(said(" \n", "\t"), None);
    assert_eq!(said("\u{1}", ""), None);
    assert_eq!(said(&"é".repeat(9_000), "").map(|alt| alt.chars().count()), Some(8_000));
}

#[test]
fn a_shape_that_says_nothing_is_an_artifact_and_its_words_are_a_paragraph() {
    let mut marks = marks();
    assert_eq!(marks.owner(), None, "what no shape draws");
    marks.begin(&plain());
    assert_eq!(marks.owner(), None, "its fill");
    marks.begin_words(" \n");
    assert_eq!(marks.owner(), None, "blank words are none");
    marks.end_words();
    marks.begin_words("Hello");
    let paragraph = marks.owner().expect("a paragraph");
    assert_eq!(marks.owner(), Some(paragraph), "one paragraph for all its lines");
    marks.end_words();
    assert_eq!(marks.owner(), None, "after its words");
    marks.end(false);
    assert_eq!(marks.owner(), None);
}

#[test]
fn a_shape_with_alt_text_holds_all_it_draws_and_its_words() {
    let mut marks = marks();
    marks.begin(&label("Valve", ""));
    let figure = marks.owner().expect("a figure");
    marks.begin_words("V-12");
    assert_eq!(marks.owner(), Some(figure));
    marks.end_words();
    marks.end(false);
}

#[test]
fn a_member_of_a_group_with_alt_text_is_inside_it() {
    let mut marks = marks();
    marks.begin(&label("Pump", ""));
    let group = marks.owner().expect("a figure");
    marks.begin(&plain());
    assert_eq!(marks.owner(), Some(group), "a member that says nothing is part of the group's figure");
    marks.begin_words("P-1");
    let words = marks.owner().expect("a paragraph");
    assert_ne!(words, group);
    marks.end(false);
    marks.begin(&label("Motor", ""));
    let member = marks.owner().expect("a figure");
    assert!(member != group && member != words);
    marks.end(false);
    assert_eq!(marks.owner(), Some(group), "the group goes on after its members");
    marks.end(false);
    assert_eq!(marks.owner(), None);
}

#[test]
fn a_member_of_a_group_without_alt_text_stands_for_itself() {
    let mut marks = marks();
    marks.begin(&plain());
    marks.begin(&label("Motor", ""));
    assert!(marks.owner().is_some());
    marks.end(false);
    assert_eq!(marks.owner(), None);
    marks.end(false);
}

#[test]
fn the_shapes_of_a_background_are_artifacts_whatever_they_say() {
    let mut marks = marks();
    marks.begin(&ShapeLabel { page: Some(9), ..label("Logo", "") });
    assert_eq!(marks.owner(), None);
    // A member that its master holds has no page of its own: it goes with the shape around it.
    marks.begin(&ShapeLabel { page: None, ..label("Part of the logo", "") });
    marks.begin_words("Company");
    assert_eq!(marks.owner(), None);
    marks.end(false);
    marks.end(false);
    marks.begin(&label("Valve", ""));
    marks.begin(&ShapeLabel { page: None, ..label("Handle", "") });
    assert!(marks.owner().is_some(), "a master's member of a shape of the page");
}

#[test]
fn a_link_goes_into_an_element_of_its_own() {
    let mut marks = marks();
    marks.begin(&plain());
    let of_nothing = marks.end(true).expect("a link");
    marks.begin(&label("Valve", ""));
    let figure = marks.owner().expect("a figure");
    let of_figure = marks.end(true).expect("a link");
    assert!(of_figure != figure && of_figure != of_nothing);
    marks.begin(&plain());
    assert_eq!(marks.end(false), None, "no link");
    assert_eq!(marks.end(true), None, "no shape");
}

#[test]
fn shapes_nested_two_thousand_deep_all_end() {
    let mut marks = marks();
    for n in 0..2_000 {
        marks.begin(&label(if n % 2 == 0 { "Group" } else { "" }, ""));
    }
    assert!(marks.owner().is_some());
    for _ in 0..2_000 {
        marks.end(true);
    }
    assert_eq!(marks.owner(), None);
}
