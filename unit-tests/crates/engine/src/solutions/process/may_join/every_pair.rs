//! Every kind of element to every other, held against the table of what BPMN allows.

use diacraft_bpmn::model::{Direction, Gateway, Position, Repeats, Task, Trigger};

use super::super::{FlowKind, Joined, may_join};
use crate::draw::subprocess::SubProcessLink;
use crate::solutions::process::graph::{Boundary, Element, ElementKind, OddKinds, ProcessGraph};

const NEITHER: [bool; 2] = [false, false];
const FROM: [bool; 2] = [true, false];
const TO: [bool; 2] = [false, true];
const BOTH: [bool; 2] = [true, true];

const FIGURES: [Figure; 21] = [
    ("start event", event(Position::Start, Trigger::None), FROM, NEITHER),
    ("start event with a message", event(Position::Start, Trigger::Message), FROM, TO),
    ("start event that interrupts nothing", event(Position::StartNonInterrupting, Trigger::Message), FROM, TO),
    ("catching event", event(Position::Intermediate, Trigger::None), BOTH, NEITHER),
    ("catching message event", event(Position::Intermediate, Trigger::Message), BOTH, TO),
    ("throwing event", event(Position::IntermediateThrowing, Trigger::None), BOTH, NEITHER),
    ("throwing message event", event(Position::IntermediateThrowing, Trigger::Message), BOTH, FROM),
    ("end event", event(Position::End, Trigger::None), TO, NEITHER),
    ("end event with a message", event(Position::End, Trigger::Message), TO, FROM),
    ("task", ElementKind::Task { task: Task::Plain, repeats: Repeats::No, for_compensation: false }, BOTH, BOTH),
    ("sub-process", sub_process(false, Boundary::Default), BOTH, BOTH),
    ("expanded sub-process", sub_process(true, Boundary::Default), BOTH, BOTH),
    ("call activity", sub_process(false, Boundary::Call), BOTH, BOTH),
    ("gateway", ElementKind::Gateway { gateway: Gateway::Exclusive, has_marker: false }, BOTH, NEITHER),
    ("pool", ElementKind::Pool, NEITHER, BOTH),
    ("lane", ElementKind::Lane, NEITHER, NEITHER),
    ("data object", ElementKind::Data, NEITHER, NEITHER),
    ("data store", ElementKind::Store, NEITHER, NEITHER),
    ("message", ElementKind::Message, NEITHER, NEITHER),
    ("text annotation", ElementKind::Annotation, NEITHER, NEITHER),
    ("group", ElementKind::Group, NEITHER, NEITHER),
];

/// A kind of element, whether a sequence flow may leave it and lead into it, and the same of a message flow.
type Figure = (&'static str, ElementKind, [bool; 2], [bool; 2]);

const fn event(position: Position, trigger: Trigger) -> ElementKind {
    ElementKind::Event { position, trigger }
}

const fn sub_process(is_expanded: bool, boundary: Boundary) -> ElementKind {
    ElementKind::SubProcess { is_expanded, boundary, repeats: Repeats::No, for_compensation: false, is_transaction: false, is_ad_hoc: false }
}

/// A page with each figure twice: in the pool 0, and after all of them in the pool 1.
fn page() -> ProcessGraph {
    let mut graph = ProcessGraph::default();
    graph.elements = [0, 1].into_iter().flat_map(|pool| FIGURES.map(|(name, kind, ..)| (pool, name, kind))).zip(1..).map(element).collect();
    graph
}

fn element(((pool, name, kind), shape): ((usize, &str, ElementKind), u32)) -> Element {
    Element {
        shape,
        kind,
        name: name.to_owned(),
        pool: Some(pool),
        lane: None,
        scope: None,
        attached_to: None,
        subprocess: SubProcessLink::None,
        is_member: false,
        instantiates: false,
        odd_words: false,
        odd_kinds: OddKinds::default(),
    }
}

#[test]
fn every_kind_joins_every_other_as_the_table_of_bpmn_says() {
    let graph = page();
    let mut asked = 0;
    for (from, (from_name, _, leaves, sends)) in FIGURES.iter().enumerate() {
        for (to, (to_name, _, takes, receives)) in FIGURES.iter().enumerate() {
            for (is_one_pool, to) in [(true, to), (false, to + FIGURES.len())] {
                let of_sequence = is_one_pool && leaves[0] && takes[1];
                let of_message = !is_one_pool && sends[0] && receives[1];
                for (kind, is_allowed) in
                    [(FlowKind::Sequence, of_sequence), (FlowKind::Message, of_message), (FlowKind::Association(Direction::None), true)]
                {
                    let answer = may_join(&graph, kind, Joined::Element(from), Joined::Element(to), None);
                    assert_eq!(answer.is_ok(), is_allowed, "{kind:?} from {from_name} to {to_name}, in one pool {is_one_pool}: {answer:?}");
                    asked += 1;
                }
            }
        }
    }
    assert_eq!(asked, 21 * 21 * 2 * 3);
}

#[test]
fn while_an_end_is_loose_the_other_alone_is_asked_about() {
    let graph = page();
    for (place, (name, _, sequence, message)) in FIGURES.iter().enumerate() {
        for (kind, [leaves, takes]) in [(FlowKind::Sequence, sequence), (FlowKind::Message, message)] {
            let end = Joined::Element(place);
            assert_eq!(may_join(&graph, kind, end, Joined::Loose, None).is_ok(), *leaves, "{kind:?} from {name}");
            assert_eq!(may_join(&graph, kind, Joined::Loose, end, None).is_ok(), *takes, "{kind:?} to {name}");
        }
    }
    for kind in [FlowKind::Sequence, FlowKind::Message] {
        assert_eq!(may_join(&graph, kind, Joined::Loose, Joined::Loose, None), Ok(()), "{kind:?}");
    }
}
