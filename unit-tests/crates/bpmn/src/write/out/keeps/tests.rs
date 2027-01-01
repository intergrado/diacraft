use super::*;

/// The local names of what `keeps` gives before its own child `own`.
fn before(keeps: &mut Keeps<'_>, own: Option<&str>) -> Vec<String> {
    std::iter::from_fn(|| keeps.next(own)).map(|el| el.local().to_owned()).collect()
}

fn further(children: &[&str]) -> Further {
    let children = children.iter().map(|name| El { name: format!("bpmn:{name}"), ..El::default() }).collect();
    Further { attributes: vec![("isClosed".to_owned(), "true".to_owned())], extension: Vec::new(), children }
}

#[test]
fn a_kept_child_comes_before_the_first_own_one_that_stands_behind_it() {
    let further = further(&["ioSpecification", "property", "potentialOwner"]);
    let mut keeps = Keeps::of("bpmn:userTask", &further).expect("the schema has user tasks");
    assert!(before(&mut keeps, Some("bpmn:documentation")).is_empty());
    assert!(before(&mut keeps, Some("bpmn:incoming")).is_empty());
    assert_eq!(before(&mut keeps, Some("bpmn:dataInputAssociation")), ["ioSpecification", "property"]);
    assert!(before(&mut keeps, Some("bpmn:performer")).is_empty(), "the roles of the rows stand before one that no row can say");
    assert_eq!(before(&mut keeps, Some("bpmn:standardLoopCharacteristics")), ["potentialOwner"]);
    assert!(before(&mut keeps, None).is_empty(), "each comes once");
}

#[test]
fn of_children_with_one_name_the_kept_one_comes_first() {
    let further = further(&["ioSpecification", "dataInputAssociation"]);
    let mut keeps = Keeps::of("bpmn:userTask", &further).expect("the schema has user tasks");
    assert_eq!(before(&mut keeps, Some("bpmn:dataInputAssociation")), ["ioSpecification", "dataInputAssociation"]);
}

#[test]
fn what_no_own_child_stands_behind_comes_at_the_end() {
    let further = further(&["property", "supports"]);
    let mut keeps = Keeps::of("bpmn:process", &further).expect("the schema has processes");
    assert_eq!(before(&mut keeps, Some("bpmn:startEvent")), ["property"]);
    assert_eq!(before(&mut keeps, None), ["supports"]);
}

#[test]
fn a_message_that_a_shape_shows_stands_before_the_kept_ones() {
    let further = further(&["import", "itemDefinition", "message", "relationship"]);
    let mut keeps = Keeps::of("bpmn:definitions", &further).expect("the schema has a root");
    assert_eq!(before(&mut keeps, Some("bpmn:message")), ["import", "itemDefinition"]);
    assert_eq!(before(&mut keeps, Some("bpmn:process")), ["message"]);
    assert!(before(&mut keeps, Some("bpmndi:BPMNDiagram")).is_empty(), "a diagram stands before the relationships");
    assert_eq!(before(&mut keeps, None), ["relationship"]);
}

#[test]
fn an_attribute_is_placed_once_the_writer_comes_to_its_own_and_an_element_of_the_diagram_has_no_children_to_place() {
    let further = further(&[]);
    let mut keeps = Keeps::of("bpmn:process", &further).expect("the schema has processes");
    assert!(!keeps.is_placed("isClosed"));
    assert_eq!([keeps.place_attribute("isExecutable"), keeps.place_attribute("isClosed")], [None, Some("true")]);
    assert_eq!(["isExecutable", "isClosed"].map(|name| keeps.is_placed(name)), [false, true]);
    assert!(!keeps.is_beside_text());
    assert!(Keeps::of("bpmn:conditionExpression", &further).is_some_and(|keeps| keeps.is_beside_text()));
    assert!(Keeps::of("bpmndi:BPMNShape", &further).is_none());
}
