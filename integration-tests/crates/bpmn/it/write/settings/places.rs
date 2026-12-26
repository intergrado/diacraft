//! Where a setting stands in each element of a file.

use diacraft_bpmn::write::{Ids, write};

use super::super::everything::{everything, last};
use super::*;

/// The elements each of which gets an attribute and an element of another program.
const HOLD: [&str; 48] = [
    "bpmn:message",
    "bpmn:dataStore",
    "bpmn:resource",
    "bpmn:globalUserTask",
    "bpmn:collaboration",
    "bpmn:participant",
    "bpmn:participantMultiplicity",
    "bpmn:messageFlow",
    "bpmn:process",
    "bpmn:laneSet",
    "bpmn:lane",
    "bpmn:task",
    "bpmn:scriptTask",
    "bpmn:subProcess",
    "bpmn:transaction",
    "bpmn:adHocSubProcess",
    "bpmn:callActivity",
    "bpmn:startEvent",
    "bpmn:endEvent",
    "bpmn:boundaryEvent",
    "bpmn:intermediateCatchEvent",
    "bpmn:intermediateThrowEvent",
    "bpmn:exclusiveGateway",
    "bpmn:eventBasedGateway",
    "bpmn:messageEventDefinition",
    "bpmn:signalEventDefinition",
    "bpmn:timerEventDefinition",
    "bpmn:linkEventDefinition",
    "bpmn:conditionalEventDefinition",
    "bpmn:standardLoopCharacteristics",
    "bpmn:multiInstanceLoopCharacteristics",
    "bpmn:dataObject",
    "bpmn:dataObjectReference",
    "bpmn:dataStoreReference",
    "bpmn:dataState",
    "bpmn:dataInputAssociation",
    "bpmn:dataOutputAssociation",
    "bpmn:sequenceFlow",
    "bpmn:conditionExpression",
    "bpmn:textAnnotation",
    "bpmn:group",
    "bpmn:association",
    "bpmndi:BPMNPlane",
    "bpmndi:BPMNShape",
    "bpmndi:BPMNEdge",
    "bpmndi:BPMNLabel",
    // Those that a shape stands for. The writer makes others of the same name.
    "bpmn:categoryValue",
    "bpmn:dataInput",
];
/// How many at the end of [`HOLD`] have others of their name in the file that stand for no shape.
const SOME: usize = 2;

const KINDS: [Trigger; 5] = [Trigger::Message, Trigger::Signal, Trigger::Timer, Trigger::Link, Trigger::Conditional];

/// An attribute and an element for every element that a holder can stand for.
fn on_everything() -> Arc<Settings> {
    let mut places = vec![
        Of::Element,
        Of::Multiplicity,
        Of::Diagram,
        Of::Plane,
        Of::Collaboration,
        Of::Process,
        Of::Lanes,
        Of::Loop,
        Of::Behind,
        Of::State,
        Of::Condition,
        Of::Output,
        Of::Input,
        Of::Shape,
        Of::Label,
    ];
    places.extend((1..=2).flat_map(|n| KINDS.map(|kind| Of::Definition { n, kind })));
    held(places.into_iter().map(|of| part(of, &[ACME, ("acme:a", "1")], &[r#"<acme:x xmlns:acme="urn:example:acme"/>"#])).collect())
}

/// The root of `file`, with the relationship of a simulation at its end.
fn whole(file: &File) -> El {
    parse(&write(file, &Ids::of(file), Some(&last())).unwrap().bytes).unwrap()
}

fn is_extension(name: &str) -> bool {
    name == "bpmn:extensionElements" || name == "di:extension"
}

/// The names of the elements in the extension of `el`.
fn extension(el: &El) -> Vec<&str> {
    el.elements().filter(|child| is_extension(&child.name)).flat_map(El::elements).map(|child| child.name.as_str()).collect()
}

/// Tests that `with` is `without` with settings on it, each at its place, and so for everything in the two.
fn compare(with: &El, without: &El) {
    assert_eq!(with.name, without.name);
    let own = with.attrs.iter().filter(|(name, _)| !name.contains("acme"));
    assert!(own.eq(&without.attrs), "{with:?}");
    // The attribute of the other program is the last, and it is there once.
    let at: Vec<usize> = with.attrs.iter().enumerate().filter(|(_, (name, _))| name == "acme:a").map(|(at, _)| at).collect();
    assert!(at.is_empty() || at == [with.attrs.len() - 1], "{at:?} in {}", with.name);

    let names: Vec<&str> = with.elements().map(|child| child.name.as_str()).collect();
    if let Some(at) = names.iter().position(|name| is_extension(name)) {
        let is_in_the_diagram = with.name.starts_with("bpmndi:");
        assert_eq!(names[at], if is_in_the_diagram { "di:extension" } else { "bpmn:extensionElements" });
        assert_eq!(at, usize::from(names.first() == Some(&"bpmn:documentation")), "{names:?} in {}", with.name);
        assert_eq!(names.iter().filter(|name| is_extension(name)).count(), 1);
        // DiaCraft's own stand before it.
        let mut held = extension(with);
        assert_eq!(held.pop(), Some("acme:x"), "{}", with.name);
        assert_eq!(held, extension(without));
    }
    let further = |el: &El| el.elements().filter(|child| !is_extension(&child.name)).cloned().collect::<Vec<El>>();
    let (with, without) = (further(with), further(without));
    assert_eq!(with.len(), without.len());
    with.iter().zip(&without).for_each(|(with, without)| compare(with, without));
}

#[test]
fn every_element_that_a_holder_stands_for_gets_its_settings_at_the_place_of_the_schema() {
    let without = everything();
    let mut with = without.clone();
    set_all(&mut with, &on_everything());
    let root = whole(&with);
    // The text of the file, for whoever checks it against the schemas once the names of the other program are taken out.
    eprintln!("{}", String::from_utf8_lossy(&write(&with, &Ids::of(&with), Some(&last())).unwrap().bytes));
    compare(&root, &whole(&without));

    let (every, some) = HOLD.split_at(HOLD.len() - SOME);
    let has_both = |el: &&El| el.attr("acme:a") == Some("1") && extension(el).contains(&"acme:x");
    for name in every {
        let found = all(&root, name);
        assert!(!found.is_empty() && found.iter().all(has_both), "{name}: {found:?}");
    }
    for name in some {
        assert!(all(&root, name).iter().any(has_both), "{name}");
    }
    assert!(has_both(&by_id(&root, "data_1_71")) && has_both(&by_id(&root, "data_1_72")));
    // The two that have no extension.
    for name in ["bpmn:definitions", "bpmndi:BPMNDiagram"] {
        assert!(all(&root, name).iter().all(|el| el.attr("acme:a") == Some("1") && extension(el).is_empty()), "{name}");
    }
    // What the writer makes by itself, no setting is kept for.
    for name in ["bpmn:category", "bpmn:ioSpecification", "bpmn:inputSet", "bpmn:outputSet", "bpmn:performer", "bpmn:resourceRole", "dc:Bounds"] {
        assert!(all(&root, name).iter().all(|el| el.attr("acme:a").is_none() && extension(el).is_empty()), "{name}");
    }
    assert_plain_beside_them(&with);
}

#[test]
fn the_text_of_a_condition_stays_what_it_was() {
    let mut with = everything();
    set_all(&mut with, &on_everything());
    let root = whole(&with);
    let condition = all(&root, "bpmn:conditionExpression")[0];
    assert!(matches!(condition.children.as_slice(), [Child::El(_), Child::Text(text)] if text == "x > 1"), "{condition:?}");
}

#[test]
fn a_file_with_settings_on_everything_opens_as_the_one_without_them() {
    let without = everything();
    let mut with = without.clone();
    set_all(&mut with, &on_everything());
    let read = |file: &File| diacraft_bpmn::read(&write(file, &Ids::of(file), Some(&last())).unwrap().bytes, 1 << 28).unwrap();
    let (with, without) = (read(&with), read(&without));
    // The condition is not looked at here: a reader that takes what stands in its extension for its words changes it.
    assert_eq!(with.pages.len(), without.pages.len());
    for (with, without) in with.pages.iter().zip(&without.pages) {
        assert_eq!((with.nodes.len(), with.links.len()), (without.nodes.len(), without.links.len()));
    }
}
