use diacraft_container::xml::parse;

use super::*;
use crate::schema::element;

const INTERFACE: &str = r#"<bpmn:interface xmlns:f="urn:file" xmlns:o="urn:other" id="I" name="Pay" implementationRef="o:Port">
  <bpmn:extensionElements><acme:x id="no"/></bpmn:extensionElements>
  <bpmn:operation id="O" name="pay" implementationRef="Here"><bpmn:inMessageRef> Msg </bpmn:inMessageRef><bpmn:errorRef>f:Late</bpmn:errorRef></bpmn:operation>
</bpmn:interface>"#;

fn el(text: &str) -> El {
    parse(text.as_bytes()).unwrap()
}

/// The walk through `el`, a child of `round`, in a file of the namespace `urn:file`.
fn walked<'a>(el: &'a El, round: &str) -> Option<Walk<'a>> {
    let place = element(round).unwrap().child(el.local()).unwrap();
    Walk::of(el, place, &mut Around { names: &mut names(), target: "urn:file" })
}

fn words(walk: &Walk<'_>) -> Vec<(Option<usize>, Option<String>, String)> {
    walk.words.iter().map(|word| (word.inner, word.attribute.map(str::to_owned), word.says.to_string())).collect()
}

#[test]
fn a_walk_lists_the_elements_of_the_model_each_before_those_in_it() {
    let el = el(INTERFACE);
    let walk = walked(&el, "definitions").unwrap();
    let names: Vec<(&str, Option<usize>, usize)> = walk.inner.iter().map(|inner| (inner.el.local(), inner.within, inner.end)).collect();
    assert_eq!(names, [("interface", None, 4), ("operation", Some(0), 4), ("inMessageRef", Some(1), 3), ("errorRef", Some(1), 4)]);
    // The settings of other programs in it hold no id of the model.
    assert_eq!(with_ids(&el), ["I", "O"]);
}

#[test]
fn a_reference_is_a_word_by_the_id_alone_and_one_outside_is_none() {
    let el = el(INTERFACE);
    let walk = walked(&el, "definitions").unwrap();
    let expected = [(Some(1), Some("implementationRef"), "Here"), (Some(2), None, "Msg"), (Some(3), None, "Late")];
    assert_eq!(words(&walk), expected.map(|(inner, attribute, says)| (inner, attribute.map(str::to_owned), says.to_owned())));
    let leads: Vec<Leads<'_>> = walk.words.iter().map(|word| word.leads).collect();
    let closed = |kind| Leads::Closed { kind, is_required: false };
    assert_eq!(leads, [Leads::Open { kind: None, space: None }, closed(Kind::Message), closed(Kind::Error)]);
}

#[test]
fn a_reference_that_an_element_has_to_have_is_told_apart() {
    let el = el(r#"<bpmn:ioBinding operationRef="O" inputDataRef="In" outputDataRef="Out"/>"#);
    let walk = walked(&el, "process").unwrap();
    assert!(walk.words.len() == 3 && walk.words.iter().all(|word| matches!(word.leads, Leads::Closed { is_required: true, .. })));
}

#[test]
fn a_type_without_a_prefix_says_the_namespace_that_the_file_would_not_take_it_for() {
    let space = |declared: &str| {
        let el = el(&format!("<bpmn:itemDefinition {declared} structureRef=\"string\"/>"));
        walked(&el, "definitions").unwrap().words.first().map(|word| match word.leads {
            Leads::Open { space, .. } => space.map(str::to_owned),
            other => panic!("{other:?}"),
        })
    };
    assert_eq!(space(r#"xmlns="urn:types""#), Some(Some("urn:types".to_owned())));
    assert_eq!([space(""), space(r#"xmlns="urn:file""#), space(&format!("xmlns=\"{MODEL}\""))], [Some(None), Some(None), Some(None)]);
}

#[test]
fn a_type_of_the_schema_is_written_with_the_prefix_of_the_file() {
    let typed = |kind: &str| {
        let el = el(&format!("<bpmn:condition xmlns=\"{MODEL}\" xmlns:m=\"{MODEL}\" xsi:type=\"{kind}\">x</bpmn:condition>"));
        let walk = walked(&el, "conditionalEventDefinition").unwrap();
        walk.words.iter().map(|word| (word.says.to_string(), word.leads == Leads::Type)).collect::<Vec<_>>()
    };
    assert_eq!(typed("tFormalExpression"), [("tFormalExpression".to_owned(), true)]);
    assert_eq!(typed("m:tFormalExpression"), [("tFormalExpression".to_owned(), true)]);
    assert!(typed("bpmn:tFormalExpression").is_empty());
}

#[test]
fn an_element_with_another_prefix_or_a_word_with_one_that_stands_for_nothing_is_no_detail() {
    for text in [
        "<message/>",
        "<m:message xmlns:m=\"http://www.omg.org/spec/BPMN/20100524/MODEL\"/>",
        "<bpmn:message xmlns:bpmn=\"urn:other\"/>",
        "<bpmn:message itemRef=\"gone:Item\"/>",
        "<bpmn:message><m:documentation xmlns:m=\"http://www.omg.org/spec/BPMN/20100524/MODEL\"/></bpmn:message>",
    ] {
        assert!(walked(&el(text), "definitions").is_none(), "{text}");
    }
    assert!(walked(&el("<bpmn:message itemRef=\"Item\"/>"), "definitions").is_some());
}
