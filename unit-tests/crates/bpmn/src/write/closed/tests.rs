use diacraft_container::xml::{Node, parse};

use super::*;
use crate::write::room::{Further, Room};
use crate::write::tests::make::{key, nodes, task};
use crate::write::write_with;

fn sound(ids: &[(Place, &str)]) -> Result<(), Refusal> {
    sound_ids(ids.iter().copied())
}

fn own(shape: u32) -> Place {
    (key(shape), Part::Itself)
}

fn words(result: Result<(), Refusal>) -> String {
    match result {
        Err(Refusal::Fault(words)) => words,
        other => panic!("{other:?}"),
    }
}

#[test]
fn an_id_with_a_colon_or_no_xml_name_or_of_more_than_255_characters_is_refused() {
    let long = "a".repeat(256);
    for id in ["a:b", "9x", "", " x", long.as_str()] {
        let words = words(sound(&[(own(1), id)]));
        assert!(words.ends_with("is no XML name without a colon of at most 255 characters"), "{id}: {words}");
    }
    let longest = "a".repeat(255);
    assert_eq!(sound(&[(own(1), &longest)]), Ok(()));
}

#[test]
fn an_id_that_is_made_from_another_may_be_longer_than_the_one_it_is_made_from() {
    let made = format!("{}_di", "a".repeat(255));
    assert_eq!(sound(&[((key(1), Part::Drawn), &made)]), Ok(()));
    let line = format!("{}_line", "a".repeat(255));
    assert_eq!(sound(&[((Key::Leader { page: 1, shape: 1 }, Part::Itself), &line)]), Ok(()));
    let far = "a".repeat(1_025);
    assert!(words(sound(&[((key(1), Part::Drawn), &far)])).ends_with("of at most 1024 characters"));
    assert!(words(sound(&[((key(1), Part::Drawn), "a:b")])).contains("is no XML name"));
}

#[test]
fn an_id_that_stands_twice_is_refused() {
    let again = sound(&[(own(1), "x"), ((key(1), Part::Drawn), "x")]);
    assert_eq!(words(again), "the id x stands twice");
}

#[test]
fn what_is_kept_beside_the_file_is_no_reference_of_it() {
    let file = nodes(vec![task(1, "")]);
    let mut room = Room::default();
    room.declarations.push(("acme".to_owned(), "urn:acme".to_owned()));
    let further = Further {
        attributes: vec![("acme:next".to_owned(), "nothing_at_all".to_owned())],
        extension: vec![Node::El(parse(b"<acme:x ref=\"gone\">gone</acme:x>").unwrap())],
        children: Vec::new(),
    };
    room.further.insert((key(1), Part::Itself), further);
    assert!(write_with(&file, &Ids::of(&file), None, &room).is_ok());
}
