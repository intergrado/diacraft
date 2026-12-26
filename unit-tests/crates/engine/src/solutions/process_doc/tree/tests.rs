use diacraft_bpmn::model::{Gateway, Position, Repeats, Task, Trigger};
use proptest::collection::vec;
use proptest::prelude::*;

use super::*;
use crate::draw::subprocess::SubProcessLink;
use crate::solutions::process::graph::{Boundary, Element, OddKinds};

const START: ElementKind = ElementKind::Event { position: Position::Start, trigger: Trigger::None };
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

/// A page without a pool and without a flow. Each of `added` is a name, a kind and the place of the sub-process it is in; their shape `ID`s run from 1.
fn page(added: &[(&str, ElementKind, Option<usize>)]) -> ProcessGraph {
    let elements = added.iter().zip(1_u32..).map(|((name, kind, scope), shape)| Element {
        shape,
        kind: *kind,
        name: (*name).to_owned(),
        pool: None,
        lane: None,
        scope: *scope,
        attached_to: None,
        subprocess: SubProcessLink::None,
        is_member: false,
        instantiates: false,
        odd_words: false,
        odd_kinds: OddKinds::default(),
    });
    let mut graph = ProcessGraph::default();
    graph.elements = elements.collect();
    graph
}

/// The names that are told and how deep, of the elements for which `is_told` holds.
fn told<'g>(graph: &'g ProcessGraph, order: Order, is_told: &dyn Fn(&Element) -> bool) -> Vec<(&'g str, usize)> {
    let heading = |element: usize| graph.elements[element].name.clone();
    let is_told = |element: usize| is_told(&graph.elements[element]);
    let chapters = chapters(graph, &Rules { order, heading: &heading, is_told: &is_told, is_pool_told: &|_| true });
    assert!(chapters.len() <= 1 && chapters.iter().all(|chapter| chapter.pool.is_none()), "{chapters:?}");
    chapters.into_iter().flat_map(|chapter| chapter.elements).map(|told| (graph.elements[told.element].name.as_str(), told.depth)).collect()
}

/// A sub-process in a sub-process, and an element after them.
#[test]
fn what_a_sub_process_holds_follows_it_a_level_down_and_takes_its_place_without_it() {
    let graph =
        page(&[("Outer", EXPANDED, None), ("After", TASK, None), ("Inner", EXPANDED, Some(0)), ("Deep", TASK, Some(2)), ("Beside", TASK, Some(0))]);
    let without = |names: &'static [&'static str]| told(&graph, Order::Flow, &move |of| !names.contains(&of.name.as_str()));
    assert_eq!(without(&[]), [("Outer", 0), ("Inner", 1), ("Deep", 2), ("Beside", 1), ("After", 0)]);
    assert_eq!(without(&["Outer"]), [("Inner", 0), ("Deep", 1), ("Beside", 0), ("After", 0)]);
    assert_eq!(without(&["Inner"]), [("Outer", 0), ("Deep", 1), ("Beside", 1), ("After", 0)]);
    assert_eq!(without(&["Outer", "Inner"]), [("Deep", 0), ("Beside", 0), ("After", 0)]);
}

#[test]
fn an_event_on_the_edge_of_a_sub_process_stands_at_its_level_and_not_inside_it() {
    let timer = ElementKind::Event { position: Position::Intermediate, trigger: Trigger::Timer };
    let mut graph = page(&[("P", EXPANDED, None), ("S", START, Some(0)), ("V", TASK, Some(0)), ("C", timer, Some(0))]);
    for on_edge in [1, 3] {
        graph.elements[on_edge].attached_to = Some(0);
    }
    assert_eq!(told(&graph, Order::Flow, &|_| true), [("P", 0), ("V", 1), ("S", 0), ("C", 0)]);
}

#[test]
fn a_page_of_which_nothing_is_told_has_no_chapter() {
    let graph = page(&[("Enter", TASK, None)]);
    let nothing = Rules { order: Order::Flow, heading: &|_| String::new(), is_told: &|_| false, is_pool_told: &|_| true };
    assert_eq!(chapters(&graph, &nothing), []);
}

/// Data flows nowhere, so it stands after the flow objects of the same sub-process, whatever the order.
#[test]
fn data_stands_after_the_flow_objects_beside_it() {
    let graph = page(&[
        ("Form", ElementKind::Data, None),
        ("Archive", ElementKind::Store, None),
        ("Handle", EXPANDED, None),
        ("Note", ElementKind::Data, Some(2)),
        ("Look", TASK, Some(2)),
        ("Send", TASK, None),
    ]);
    let handled = [("Handle", 0), ("Look", 1), ("Note", 1), ("Send", 0)];
    for (order, data) in [(Order::Flow, ["Form", "Archive"]), (Order::Drawing, ["Form", "Archive"]), (Order::Name, ["Archive", "Form"])] {
        let wanted: Vec<(&str, usize)> = handled.into_iter().chain(data.map(|name| (name, 0))).collect();
        assert_eq!(told(&graph, order, &|_| true), wanted, "{order:?}");
    }
}

#[test]
fn an_order_by_name_minds_no_case_and_one_of_the_drawing_is_that_of_the_adding() {
    let graph = page(&[("pay", TASK, None), ("Start", START, None), ("Enter", TASK, None), ("Pay", GATEWAY, None)]);
    let names = |order: Order| told(&graph, order, &|_| true).into_iter().map(|(name, _)| name).collect::<Vec<_>>();
    assert_eq!(names(Order::Name), ["Enter", "pay", "Pay", "Start"]);
    assert_eq!(names(Order::Drawing), ["pay", "Start", "Enter", "Pay"]);
    assert_eq!(names(Order::Flow), ["Start", "pay", "Enter", "Pay"], "what a start leads to is told first");
}

#[test]
fn each_kind_is_one_of_the_four_choices_or_none() {
    let none = Kinds { activities: false, gateways: false, events: false, data: false };
    let choices =
        [Kinds { activities: true, ..none }, Kinds { gateways: true, ..none }, Kinds { events: true, ..none }, Kinds { data: true, ..none }];
    for (kind, among) in [
        (TASK, Some(0)),
        (EXPANDED, Some(0)),
        (GATEWAY, Some(1)),
        (START, Some(2)),
        (ElementKind::Data, Some(3)),
        (ElementKind::Store, Some(3)),
        (ElementKind::Message, Some(3)),
        (ElementKind::Annotation, None),
        (ElementKind::Group, None),
        (ElementKind::Pool, None),
        (ElementKind::Lane, None),
        (ElementKind::Unknown, None),
    ] {
        let found: Vec<usize> = (0..choices.len()).filter(|choice| is_among(choices[*choice], kind)).collect();
        assert_eq!(found, among.into_iter().collect::<Vec<usize>>(), "{kind:?}");
    }
}

proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig { failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))), ..proptest::prelude::ProptestConfig::default() })]

    /// Sub-processes in sub-processes in any way, any of them told: each that is told stands once, as deep as there are told ones round it, and after every one of those.
    #[test]
    fn each_element_told_stands_once_below_those_told_that_hold_it(made in vec((any::<bool>(), any::<prop::sample::Index>(), any::<bool>()), 1..24)) {
        let names: Vec<String> = (0..made.len()).map(|at| at.to_string()).collect();
        let added: Vec<(&str, ElementKind, Option<usize>)> = made
            .iter()
            .enumerate()
            .map(|(at, (is_inside, holder, _))| (names[at].as_str(), EXPANDED, (*is_inside && at > 0).then(|| holder.index(at.max(1)))))
            .collect();
        let graph = page(&added);
        let is_told = |element: usize| made[element].2;
        let order = told(&graph, Order::Flow, &|of| is_told(of.name.parse().unwrap()));
        let place = |element: usize| order.iter().position(|(name, _)| *name == names[element]);
        prop_assert_eq!(order.len(), (0..made.len()).filter(|element| is_told(*element)).count());
        for element in (0..made.len()).filter(|element| is_told(*element)) {
            let holders = std::iter::successors(added[element].2, |holder| added[*holder].2).filter(|holder| is_told(*holder));
            let holders: Vec<usize> = holders.collect();
            let at = place(element).unwrap();
            prop_assert_eq!(order[at].1, holders.len());
            prop_assert!(holders.iter().all(|holder| place(*holder).unwrap() < at));
        }
    }
}
