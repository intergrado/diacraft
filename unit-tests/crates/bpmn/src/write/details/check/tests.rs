use diacraft_container::xml::parse;

use super::*;
use crate::write::part::Part;
use crate::write::tests::make::{key, nodes, task};
use crate::write::written_by;

/// What the check says of a file of the tasks 1 and 2, when the first has `attributes` and `children` besides.
fn checked(attributes: &[(&str, &str)], children: &[&str]) -> Result<(), Refusal> {
    let file = nodes(vec![task(1, ""), task(2, "")]);
    let ids = Ids::of(&file);
    let (_, visits) = written_by(&file, &ids, None, &Room::default(), Some(Vec::new())).unwrap();
    let mut room = Room { declarations: vec![("o".to_owned(), "urn:other".to_owned())], ..Room::default() };
    let attributes = attributes.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())).collect();
    let children = children.iter().map(|child| parse(child.as_bytes()).unwrap()).collect();
    room.further.insert((key(1), Part::Itself), Further { attributes, children, ..Further::default() });
    check("urn:file", &room, &ids, &visits)
}

fn fault(words: &str) -> Result<(), Refusal> {
    Err(Refusal::Fault(words.to_owned()))
}

#[test]
fn a_reference_that_names_nothing_or_another_kind_is_refused() {
    let association = |target: &str| format!("<bpmn:dataInputAssociation><bpmn:targetRef>{target}</bpmn:targetRef></bpmn:dataInputAssociation>");
    assert_eq!(checked(&[], &[&association("In"), "<bpmn:property id=\"In\"/>"]), Ok(()));
    assert_eq!(checked(&[], &[&association("s3cret")]), fault("targetRef names nothing"));
    // An activity holds no data.
    assert_eq!(checked(&[], &[&association("activity_1_2")]), fault("targetRef names nothing"));
    assert_eq!(checked(&[("default", "s3cret")], &[]), fault("default names nothing"));
}

#[test]
fn what_names_something_outside_is_passed_over() {
    let property = "<bpmn:property id=\"P\" itemSubjectRef=\"o:Item\"/>";
    assert_eq!(checked(&[("startQuantity", "2"), ("acme:ref", "none")], &[property]), Ok(()));
}

#[test]
fn an_id_that_stands_twice_is_refused() {
    let property = |id: &str| format!("<bpmn:property id=\"{id}\"/>");
    assert_eq!(checked(&[], &[&property("P"), &property("Q")]), Ok(()));
    assert_eq!(checked(&[], &[&property("P"), &property("P")]), fault("two details have one id"));
    assert_eq!(checked(&[], &[&property("activity_1_2")]), fault("two details have one id"));
}

#[test]
fn what_is_no_detail_of_its_element_is_refused() {
    let no_detail = fault("a detail is none that its element may have");
    assert_eq!(checked(&[("unknown", "s3cret")], &[]), no_detail);
    assert_eq!(checked(&[], &["<bpmn:lane id=\"s3cret\"/>"]), no_detail);
    assert_eq!(checked(&[], &["<bpmn:property itemSubjectRef=\"gone:s3cret\"/>"]), no_detail);
}
