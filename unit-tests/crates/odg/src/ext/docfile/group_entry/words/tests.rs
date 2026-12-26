use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{Cell, CellName, Shape, ShapeType, Text, TextPart, Value};

use super::{attr, hides, read};
use crate::Limits;
use crate::ext::docfile::{Gate, Steps};
use crate::read::Reader;

/// A group with the `ID` 7 whose own text has `parts`, or none, and whose `HideText` is `hide`.
fn group(parts: Option<Vec<TextPart>>, hide: &str) -> Shape {
    let mut group = Shape::new(7);
    group.kind = ShapeType::Group;
    group.children = [Arc::new(Shape::new(8))].into_iter().collect();
    group.text = parts.map(|parts| Arc::new(Text { parts, ..Text::default() }));
    Arc::make_mut(&mut group.sheet).cells.insert(CellName::new("HideText"), Cell::constant(Value::from_text(hide)));
    group
}

fn chars(text: &str) -> TextPart {
    TextPart::Chars(Arc::from(text))
}

/// The attribute of the entry of `group`, on the page 1, that the drawing alone gives.
fn said(group: &Shape, linked: bool) -> Option<(String, String)> {
    attr((group, 1), linked, &mut Steps::new(1_000), &mut Gate::empty()).unwrap_or_else(|e| panic!("refused: {e}"))
}

/// The own text the reader takes from an entry with the attribute `said`.
fn heard(said: Option<(String, String)>) -> Option<Arc<Text>> {
    let entry = El { name: "diacraft:group".to_owned(), attrs: said.into_iter().collect(), children: Vec::new() };
    read(&mut Reader::new(&Limits::default()), &entry).unwrap_or_else(|e| panic!("not read: {e}"))
}

#[test]
fn the_words_a_group_hides_come_back_from_its_entry_with_their_markers() {
    let parts = vec![TextPart::Cp(0), chars("one & <two>\n"), TextPart::Cp(1), TextPart::Pp(1), chars("\tthree\n")];
    let group = group(Some(parts.clone()), "1");
    let said = said(&group, false);
    assert!(said.as_ref().is_some_and(|(name, _)| name == "text"), "{said:?}");
    assert!(hides(&said.clone().into_iter().collect::<Vec<_>>()));
    assert_eq!(heard(said).map(|text| text.parts.clone()), Some(parts));
}

#[test]
fn a_group_that_shows_its_words_or_has_none_says_no_words_it_hides() {
    assert_eq!(said(&group(Some(vec![chars("shown")]), "0"), true), None);
    assert_eq!(said(&group(None, "1"), true), None);
    assert_eq!(said(&group(Some(Vec::new()), "1"), false), None);
    assert_eq!(heard(None), None);
}

#[test]
fn a_group_that_took_the_words_of_its_master_away_says_so_hidden_or_not() {
    for hide in ["0", "1"] {
        let said = said(&group(Some(vec![chars("")]), hide), true);
        assert_eq!(said, Some(("words".to_owned(), "none".to_owned())), "HideText {hide}");
        assert_eq!(heard(said).map(|text| text.parts.len()), Some(0), "HideText {hide}: a text of its own, which is empty");
    }
}

#[test]
fn words_no_attribute_can_hold_are_refused_and_a_walk_past_its_room_stops() {
    let refused = |text: &str| attr((&group(Some(vec![chars(text)]), "1"), 1), false, &mut Steps::new(u64::MAX), &mut Gate::empty());
    assert!(refused("a\u{1}b").is_err(), "a character XML does not allow");
    assert!(refused(&"w".repeat(600 * 1_024)).is_err(), "more than one attribute holds");
    let mut steps = Steps::new(3);
    let long = group(Some(vec![chars("one"), chars("two"), chars("three"), chars("four")]), "1");
    assert!(matches!(attr((&long, 1), false, &mut steps, &mut Gate::empty()), Ok(None)) && steps.over());
}

#[test]
fn a_text_that_does_not_read_is_left_out() {
    assert_eq!(heard(Some(("text".to_owned(), "<Text>open".to_owned()))), None);
}
