use std::collections::BTreeSet;

use diacraft_bpmn::model::{Condition, Gateway, Repeats, Task};
use proptest::collection::vec;
use proptest::prelude::*;

use super::*;
use crate::draw::subprocess::SubProcessLink;
use crate::solutions::process::graph::pools::Pool;
use crate::solutions::process::graph::{Boundary, Connector, Element, OddKinds, Reached};

const START: ElementKind = ElementKind::Event { position: Position::Start, trigger: Trigger::None };
const END: ElementKind = ElementKind::Event { position: Position::End, trigger: Trigger::None };
const TIMER: ElementKind = ElementKind::Event { position: Position::Intermediate, trigger: Trigger::Timer };
const THROWING: ElementKind = ElementKind::Event { position: Position::IntermediateThrowing, trigger: Trigger::Link };
const CATCHING: ElementKind = ElementKind::Event { position: Position::Intermediate, trigger: Trigger::Link };
const TASK: ElementKind = ElementKind::Task { task: Task::Plain, repeats: Repeats::No, for_compensation: false };
const GATEWAY: ElementKind = ElementKind::Gateway { gateway: Gateway::Exclusive, has_marker: false };
const EXPANDED: ElementKind = ElementKind::SubProcess {
    is_expanded: true,
    boundary: Boundary::Default,
    repeats: Repeats::No,
    for_compensation: false,
    is_transaction: false,
    is_ad_hoc: false,
};

/// A page of `added`, whose shape `ID`s run from 1 in the order they were added, joined by sequence flows between the elements of the names `flows` gives.
fn page(added: &[(&str, ElementKind)], flows: &[(&str, &str)]) -> ProcessGraph {
    let elements = added.iter().zip(1_u32..).map(|((name, kind), shape)| Element {
        shape,
        kind: *kind,
        name: (*name).to_owned(),
        pool: None,
        lane: None,
        scope: None,
        attached_to: None,
        subprocess: SubProcessLink::None,
        is_member: false,
        instantiates: false,
        odd_words: false,
        odd_kinds: OddKinds::default(),
    });
    joined(elements.collect(), flows)
}

fn joined(elements: Vec<Element>, flows: &[(&str, &str)]) -> ProcessGraph {
    let end = |name: &str| {
        let element = elements.iter().position(|element| element.name == name).unwrap();
        Some(Reached { element: Some(element), shape: elements[element].shape })
    };
    let flows = flows.iter().zip(1_001_u32..).map(|((from, to), shape)| Connector {
        shape,
        kind: LinkKind::Sequence(Condition::None),
        name: String::new(),
        from: end(from),
        to: end(to),
        odd_words: false,
    });
    indexed(ProcessGraph { flows: flows.collect(), elements, ..ProcessGraph::default() })
}

fn indexed(mut graph: ProcessGraph) -> ProcessGraph {
    graph.leaving = graph.flows_from_each();
    graph
}

fn place(graph: &ProcessGraph, name: &str) -> usize {
    graph.elements.iter().position(|element| element.name == name).unwrap()
}

/// The names in the order they are told.
fn told(graph: &ProcessGraph) -> Vec<&str> {
    graph.in_flow_order().into_iter().map(|element| graph.elements[element].name.as_str()).collect()
}

#[test]
fn a_branch_is_told_to_its_end_and_the_one_added_first_comes_first() {
    let graph = page(
        &[("Start", START), ("Enter", TASK), ("OK?", GATEWAY), ("Pay", TASK), ("End", END), ("Rejected", END)],
        &[("Start", "Enter"), ("Enter", "OK?"), ("OK?", "Rejected"), ("OK?", "Pay"), ("Pay", "End")],
    );
    assert_eq!(told(&graph), ["Start", "Enter", "OK?", "Pay", "End", "Rejected"]);
}

#[test]
fn a_join_is_told_after_all_its_branches_and_a_shape_brought_to_the_front_changes_nothing() {
    let added = [("Start", START), ("Split", GATEWAY), ("A", TASK), ("Join", GATEWAY), ("C", TASK), ("End", END), ("B", TASK)];
    let flows = [("Start", "Split"), ("Split", "A"), ("A", "Join"), ("Join", "C"), ("C", "End"), ("Split", "B"), ("B", "Join")];
    let graph = page(&added, &flows);
    let wanted = ["Start", "Split", "A", "B", "Join", "C", "End"];
    assert_eq!(told(&graph), wanted);
    let mut stacked = graph.elements;
    let a = stacked.remove(2);
    stacked.push(a);
    assert_eq!(told(&joined(stacked, &flows)), wanted, "A is in front of all");
}

#[test]
fn a_loop_ends_and_what_no_start_reaches_comes_last() {
    let graph = page(
        &[("X", TASK), ("Y", TASK), ("Loose", TASK), ("Start", START), ("Enter", TASK), ("Check", GATEWAY), ("End", END)],
        &[("X", "Y"), ("Y", "X"), ("Start", "Enter"), ("Enter", "Check"), ("Check", "End"), ("Check", "Enter")],
    );
    assert_eq!(told(&graph), ["Start", "Enter", "Check", "End", "Loose", "X", "Y"]);
}

#[test]
fn an_element_a_start_reaches_comes_before_one_that_none_reaches_and_that_leads_to_it() {
    let graph = page(&[("Before", TASK), ("After", TASK), ("Start", START)], &[("Before", "After"), ("Start", "After")]);
    assert_eq!(told(&graph), ["Start", "After", "Before"]);
}

#[test]
fn an_event_on_the_edge_of_a_sub_process_is_told_beside_it_and_what_is_inside_follows_the_sub_process() {
    let mut graph = page(
        &[("Start", START), ("T", TASK), ("P", EXPANDED), ("S", START), ("V", TASK), ("C", TIMER), ("Late", END), ("End", END)],
        &[("Start", "T"), ("T", "S"), ("S", "V"), ("C", "Late"), ("P", "End")],
    );
    let p = place(&graph, "P");
    for name in ["S", "V", "C"] {
        let inside = place(&graph, name);
        graph.elements[inside].scope = Some(p);
        graph.elements[inside].attached_to = (name != "V").then_some(p);
    }
    let order = told(&graph);
    assert_eq!(order.iter().filter(|name| **name != "V").copied().collect::<Vec<_>>(), ["Start", "T", "P", "S", "C", "Late", "End"]);
    assert_eq!(order[2..4], ["P", "V"], "what is inside follows the sub-process");
}

#[test]
fn a_throwing_link_leads_to_the_catching_link_of_its_name() {
    let graph = page(
        &[("Far", TASK), ("To page 2", CATCHING), ("Other", CATCHING), ("Start", START), ("Near", TASK)],
        &[("Start", "Near"), ("To page 2", "Far")],
    );
    let mut elements = graph.elements.clone();
    elements.push(Element { shape: 6, kind: THROWING, name: "Throws".to_owned(), ..elements[0].clone() });
    let mut graph = joined(elements, &[("Start", "Near"), ("To page 2", "Far"), ("Near", "Throws")]);
    graph.elements[5].name = "To page 2".to_owned();
    assert_eq!(told(&graph), ["Start", "Near", "To page 2", "To page 2", "Far", "Other"]);
    assert_eq!(graph.in_flow_order()[2..4], [5, 1], "the throwing one, then the catching one");
    graph.elements[5].name = String::new();
    assert_eq!(told(&graph)[..3], ["Start", "Near", ""], "a link without a name leads nowhere");
    assert_eq!(graph.in_flow_order()[3], 1, "the catching one then stands with those nothing leads to");
}

#[test]
fn an_activity_leads_to_the_events_on_its_edge() {
    let mut graph = page(&[("Late", TASK), ("Timer", TIMER), ("Work", TASK), ("Start", START)], &[("Start", "Work"), ("Timer", "Late")]);
    assert_eq!(told(&graph), ["Start", "Work", "Timer", "Late"], "a timer attached to nothing");
    let work = place(&graph, "Work");
    graph.elements[1].attached_to = Some(work);
    let after = page(&[("Next", TASK)], &[]).elements;
    graph.elements.extend(after.into_iter().map(|element| Element { shape: 5, ..element }));
    graph.flows.push(Connector {
        from: Some(Reached { element: Some(work), shape: 3 }),
        to: Some(Reached { element: Some(4), shape: 5 }),
        ..graph.flows[0].clone()
    });
    let graph = indexed(graph);
    assert_eq!(told(&graph), ["Start", "Work", "Timer", "Late", "Next"]);
}

#[test]
fn the_pools_come_as_they_were_added_and_the_pool_without_a_boundary_last() {
    let mut graph = page(&[("Loose", START), ("B1", START), ("B2", TASK), ("A1", START), ("A2", TASK)], &[("B1", "B2"), ("A1", "A2"), ("A2", "B2")]);
    // The page's order of the frames is that of the stacking, not of the adding.
    graph.pools = [("Second", 70), ("First", 60)].map(|(name, shape)| Pool { shape, name: name.to_owned(), lanes: Vec::new() }).to_vec();
    for (element, pool) in [(1, 1), (2, 1), (3, 0), (4, 0)] {
        graph.elements[element].pool = Some(pool);
    }
    assert_eq!(told(&graph), ["B1", "B2", "A1", "A2", "Loose"]);
}

#[test]
fn data_notes_groups_pools_and_lanes_are_not_told_and_other_flows_lead_nowhere() {
    let mut graph = page(
        &[("Note", ElementKind::Annotation), ("Paper", ElementKind::Data), ("A", TASK), ("Start", START), ("Lane", ElementKind::Lane)],
        &[("Start", "A")],
    );
    assert_eq!(told(&graph), ["Start", "A"]);
    graph.flows[0].kind = LinkKind::Message;
    let after_start: Vec<usize> = graph.in_flow_order();
    assert_eq!(after_start, [3, 2], "the start first all the same");
}

#[test]
fn two_start_events_are_told_as_they_were_added_and_their_join_after_both() {
    let graph = page(
        &[("Mail", START), ("Call", START), ("Join", GATEWAY), ("Read", TASK), ("Talk", TASK), ("End", END)],
        &[("Call", "Talk"), ("Talk", "Join"), ("Mail", "Read"), ("Read", "Join"), ("Join", "End")],
    );
    assert_eq!(told(&graph), ["Mail", "Read", "Call", "Talk", "Join", "End"]);
}

/// Every place once, whatever the edges are.
fn told_once(mut next: Vec<Vec<usize>>, starts: &[bool]) -> Vec<usize> {
    let count = next.len();
    let order = along(&mut next, starts);
    assert_eq!(order.len(), count);
    assert_eq!(order.iter().copied().collect::<BTreeSet<_>>(), (0..count).collect::<BTreeSet<_>>());
    order
}

#[test]
fn every_place_is_told_once_whatever_leads_where() {
    // Every graph of three places, each edge there or not, from every set of starts, one of the ends naming no place at all.
    for edges in 0_u32..1 << 12 {
        let is_there = |from: usize, to: usize| (edges >> (from * 4 + to)) & 1 == 1;
        let ends = |from: usize| -> Vec<usize> { (0..4).filter(|to| is_there(from, *to)).map(|to| if to == 3 { 77 } else { to }).collect() };
        let next: Vec<Vec<usize>> = (0..3).map(ends).collect();
        for starts in 0..8 {
            told_once(next.clone(), &[starts & 1 == 1, starts & 2 == 2, starts & 4 == 4]);
        }
    }
    assert!(told_once(Vec::new(), &[]).is_empty());
    assert_eq!(told_once(vec![vec![1], vec![]], &[]), [0, 1], "no word on where to start");
}

#[test]
fn a_line_of_100_000_places_is_told_from_end_to_end() {
    let count = 100_000;
    let next = (0..count).map(|place| vec![place + 1]).collect();
    let mut starts = vec![false; count];
    starts[0] = true;
    assert_eq!(told_once(next, &starts), (0..count).collect::<Vec<_>>());
}

/// The places that `starts` reach along `next`, themselves among them.
fn reached(next: &[Vec<usize>], starts: &[bool]) -> BTreeSet<usize> {
    let mut left: Vec<usize> = (0..next.len()).filter(|place| starts[*place]).collect();
    let mut met = BTreeSet::new();
    while let Some(place) = left.pop() {
        if place < next.len() && met.insert(place) {
            left.extend(&next[place]);
        }
    }
    met
}

proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig { failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))), ..proptest::prelude::ProptestConfig::default() })]

    #[test]
    fn any_edges_give_each_place_once(count in 0_usize..24, edges in vec((0_usize..24, 0_usize..30), 0..80), starts in vec(any::<bool>(), 24)) {
        let mut next = vec![Vec::new(); count];
        for (from, to) in edges {
            // An end from `count` on names no place.
            if let Some(next) = next.get_mut(from) {
                next.push(to);
            }
        }
        told_once(next, &starts[..count]);
    }

    /// A place that none of the starts reaches stands later, even when it leads to one that a start reaches.
    #[test]
    fn without_a_loop_what_a_start_reaches_stands_after_all_reached_that_lead_to_it(
        count in 1_usize..24,
        edges in vec((0_usize..24, 0_usize..24), 0..80),
        starts in vec(any::<bool>(), 24),
        stacked in Just((0_usize..24).collect::<Vec<_>>()).prop_shuffle(),
    ) {
        // Every edge leads up in the list `stacked`, so that there is no loop, and its ends come in any order of adding.
        let of: Vec<usize> = stacked.into_iter().filter(|place| *place < count).collect();
        let mut next = vec![Vec::new(); count];
        for (a, b) in edges.into_iter().filter(|(a, b)| a != b && *a < count && *b < count) {
            next[of[a.min(b)]].push(of[a.max(b)]);
        }
        let starts = &starts[..count];
        let order = told_once(next.clone(), starts);
        let mut stands = vec![0; count];
        for (at, place) in order.into_iter().enumerate() {
            stands[place] = at;
        }
        let reached = reached(&next, starts);
        for from in &reached {
            for to in &next[*from] {
                prop_assert!(stands[*from] < stands[*to], "{} leads to {}", from, to);
            }
        }
        for unreached in (0..count).filter(|place| !reached.contains(place)) {
            prop_assert!(reached.iter().all(|reached| stands[*reached] < stands[unreached]), "{} is reached by none", unreached);
        }
    }
}
