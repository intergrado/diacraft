use diacraft_container::xml::parse;

use super::*;
use crate::model::Settings;
use crate::write::tests::make::{common, file, key, text};

/// The root element `el`, which names `names`, each by an id and a place.
fn root(el: &str, names: &[(&str, usize)]) -> Root {
    let details = parse(format!("<details>{el}</details>").as_bytes()).unwrap();
    let names = names.iter().map(|(id, place)| NamedRoot { id: text(id), root: RootRef::Place(*place) }).collect();
    let part = Part { details: Some(details), ..Part::new(Of::Root) };
    Root { id: text("?"), settings: Settings { parts: vec![part], names }, is_of_document: false }
}

fn file_of(roots: Vec<Root>) -> File {
    File { roots, ..file(Vec::new()) }
}

#[test]
fn root_elements_that_say_the_same_are_one() {
    let paid = r#"<bpmn:message id="Msg" name="Paid"/>"#;
    let file = file_of(vec![
        root(paid, &[]),
        root(r#"<bpmn:message id="Msg" name="Sent"/>"#, &[]),
        root(r#"<bpmn:message name="Paid" id="Msg"/>"#, &[]),
        root(r#"<bpmn:message id="Other" name="Paid"/>"#, &[]),
        root(paid, &[]),
    ]);
    assert_eq!(ones(&file), [Some(0), Some(1), Some(0), Some(3), Some(0)]);
}

#[test]
fn two_that_name_others_are_one_when_those_are() {
    let (item, other) = (r#"<bpmn:itemDefinition id="Item"/>"#, r#"<bpmn:itemDefinition id="Item" isCollection="true"/>"#);
    let message = r#"<bpmn:message id="Msg" itemRef="Item"/>"#;
    let file = file_of(vec![
        root(message, &[("Item", 1)]),
        root(item, &[]),
        root(message, &[("Item", 3)]),
        root(item, &[]),
        root(message, &[("Item", 5)]),
        root(other, &[]),
    ]);
    assert_eq!(ones(&file), [Some(0), Some(1), Some(0), Some(1), Some(4), Some(5)]);
}

#[test]
fn a_message_that_a_shape_shows_and_an_entry_without_an_element_are_no_root_element() {
    let mut file = file_of(vec![
        root(r#"<bpmn:message id="Msg"/>"#, &[]),
        root(r#"<bpmn:signal id="Msg"/>"#, &[]),
        root("", &[]),
        root(r#"<bpmn:message id="A"/><bpmn:message id="B"/>"#, &[]),
    ]);
    file.messages = vec![common(key(7), "Paid")];
    file.kept = vec![(key(7), text("Msg"))];
    assert_eq!(ones(&file), [None, Some(1), None, None]);
    file.roots = vec![Root { settings: Settings::default(), ..root("", &[]) }];
    assert_eq!(ones(&file), [None]);
}

#[test]
fn a_ring_of_root_elements_and_a_place_nowhere_end() {
    let signal = r#"<bpmn:signal id="S"/>"#;
    let file = file_of(vec![root(signal, &[("S", 1)]), root(signal, &[("S", 0)]), root(signal, &[("S", 99)])]);
    let found = ones(&file);
    assert!(found.len() == 3 && found.iter().all(Option::is_some));
}

#[test]
fn root_elements_without_an_id_stay_apart() {
    let file = file_of(vec![root("<bpmn:signal/>", &[]), root("<bpmn:signal/>", &[])]);
    assert_eq!(ones(&file), [Some(0), Some(1)]);
}
