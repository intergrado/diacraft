use super::*;
use diacraft_doc::{Text, TextPart};
use std::sync::Arc;

/// The caption of 24 December 2026, and of the week from it for an interval.
fn caption(is_interval: bool, description: &str) -> Caption {
    let start = Date::constant(2026, 12, 24);
    Caption {
        start: Some(start),
        finish: is_interval.then(|| Date::constant(2026, 12, 31)),
        description: description.to_owned(),
        form: DateForm::default(),
        shows_date: true,
        shows_description: true,
        is_below: true,
        has_two: false,
    }
}

#[test]
fn a_caption_shows_the_date_and_the_description_that_its_menu_says_in_their_order() {
    let both = caption(false, "Start of work");
    assert_eq!(both.words(), "24 Dec 2026\nStart of work");
    assert_eq!(Caption { is_below: false, ..both.clone() }.words(), "Start of work\n24 Dec 2026");
    assert_eq!(Caption { shows_date: false, ..both.clone() }.words(), "Start of work");
    assert_eq!(Caption { shows_description: false, ..both.clone() }.words(), "24 Dec 2026");
    assert_eq!(Caption { shows_date: false, shows_description: false, ..both }.words(), "");
}

#[test]
fn a_caption_with_no_description_has_one_line_and_an_interval_shows_both_its_dates() {
    assert_eq!(caption(false, "").words(), "24 Dec 2026");
    assert_eq!(caption(true, "Build").words(), "24 Dec 2026 – 31 Dec 2026\nBuild");
    assert_eq!(Caption::default().words(), "");
}

#[test]
fn the_date_and_the_description_are_told_apart_whatever_the_menu_shows() {
    let hidden = Caption { shows_date: false, shows_description: false, is_below: false, ..caption(true, "Build") };
    assert_eq!((hidden.days().as_str(), hidden.description()), ("24 Dec 2026 – 31 Dec 2026", "Build"));
    assert_eq!((Caption::default().days().as_str(), Caption::default().description()), ("", ""));
}

/// A group whose members show `words`, the last ones as the blocks of a caption.
fn group(words: &[&str]) -> Shape {
    let member = |(at, words): (usize, &&str)| {
        let text = Text { parts: vec![TextPart::Chars(Arc::from(*words))], ..Text::default() };
        Shape { text: Some(Arc::new(text)), ..Shape::new(u32::try_from(at).unwrap() + 2) }
    };
    let mut group = Shape::new(1);
    for shape in words.iter().enumerate().map(member) {
        group.children.push(Arc::new(shape));
    }
    group
}

#[test]
fn a_block_is_given_other_words_unless_a_person_wrote_it() {
    let was = Caption { has_two: true, ..caption(false, "Start") };
    let later = Caption { start: Some(Date::constant(2027, 1, 4)), description: "Go".to_owned(), ..was.clone() };
    let both = vec![(1, "4 Jan 2027".to_owned()), (2, "Go".to_owned())];
    assert_eq!(later.retold(&was, &group(&["", "24 Dec 2026", "Start"])), both);
    assert_eq!(later.retold(&was, &group(&["", "Christmas", "Start"])), both[1..]);
    assert_eq!(later.retold(&was, &group(&["", "24 Dec 2026", "Kick-off"])), both[..1]);
    assert!(later.retold(&later, &group(&["", "24 Dec 2026", "Start"])).is_empty(), "nothing changed");
}

#[test]
fn a_block_that_shows_its_date_in_another_form_is_no_words_of_a_person() {
    let form = DateForm::of_picture("yyyy-MM-dd").unwrap();
    let was = Caption { form, ..caption(false, "Start") };
    let later = Caption { start: Some(Date::constant(2027, 1, 4)), ..was.clone() };
    for shown in ["2026-12-24\nStart", "24 Dec 2026\nStart", "December 24, 2026\nStart"] {
        assert_eq!(later.retold(&was, &group(&["", shown])), [(1, "2027-01-04\nStart".to_owned())], "{shown:?}");
    }
    assert!(later.retold(&was, &group(&["", "2027-01-04\nStart"])).is_empty(), "it says so already");
}
