//! The copies of the pages of a run in one model, on pages made by hand.

use diacraft_bpmn::model::{Position, Trigger as Shown};
use diacraft_testkit::build::{DocBuilder, PageBuilder};

use super::*;
use crate::solutions::process::graph::{Connector, Element, ElementKind, Pool};
use crate::solutions::process::simulation::fixtures::{COLLAPSED, END, SEQUENCE, START, TASK, connector, element, graph};

/// The page `number` with `elements` and `flows`, whose elements at the first of `leads` have the page at the second of them as their content.
fn page(number: u32, elements: Vec<Element>, flows: Vec<Connector>, leads: &[(usize, usize)]) -> Page {
    let mut content = vec![None; elements.len()];
    for (at, to) in leads {
        content[*at] = Some(*to);
    }
    let mut graph = graph(elements, flows);
    graph.page = number;
    Page { holds: vec![false; graph.elements.len()], content, graph }
}

fn sequence(from: usize, to: usize) -> Connector {
    connector(100, SEQUENCE, Some(from), Some(to))
}

/// A drawing with the pages `Order`, `Pack` and `Ship`.
fn drawing() -> Document {
    let named = |name: &str| PageBuilder::new().name(name);
    DocBuilder::new().page(1, named("Order")).page(2, named("Pack")).page(3, named("Ship")).build()
}

fn made(pages: &[Page]) -> Drawn {
    of(&drawing(), pages).unwrap()
}

fn names(drawn: &Drawn) -> Vec<&str> {
    drawn.model.nodes.iter().map(|node| node.name.as_str()).collect()
}

/// Two sub-processes on the first page, both with the second page as their content, on which one flow leads nowhere.
fn used_twice() -> Drawn {
    let first = page(1, vec![element(1, COLLAPSED, "A"), element(2, COLLAPSED, "B")], vec![sequence(0, 1)], &[(0, 1), (1, 1)]);
    let content = vec![element(1, START, "In"), element(2, TASK, "Wrap"), element(3, END, "Out")];
    let second = page(2, content, vec![sequence(0, 1), sequence(1, 2), connector(7, SEQUENCE, Some(1), None)], &[]);
    made(&[first, second])
}

#[test]
fn a_page_used_twice_is_in_the_model_twice_and_each_copy_is_inside_its_own_sub_process() {
    let drawn = used_twice();
    assert_eq!(names(&drawn), ["A", "B", "In", "Wrap", "Out", "In", "Wrap", "Out"]);
    let (a, b) = (Some(NodeId(0)), Some(NodeId(1)));
    assert_eq!(drawn.model.nodes.iter().map(|node| node.parent).collect::<Vec<_>>(), [None, None, a, a, a, b, b, b]);
    let ends: Vec<(u32, u32)> = drawn.model.flows.iter().map(|flow| (flow.from.0, flow.to.0)).collect();
    assert_eq!(ends, [(0, 1), (2, 3), (3, 4), (5, 6), (6, 7)]);
    assert_eq!((drawn.nodes[3], drawn.nodes[6]), (Origin { page: 1, at: 1 }, Origin { page: 1, at: 1 }), "both copies are drawn in one place");
    assert_eq!(drawn.flows[4], Origin { page: 1, at: 1 });
    assert_eq!(drawn.used, BTreeSet::from([0, 1]));
}

#[test]
fn what_a_page_leaves_out_is_told_once_however_often_the_page_is_used() {
    let drawn = used_twice();
    assert_eq!(drawn.notes.iter().map(|note| note.words.as_str()).collect::<Vec<_>>(), ["The flow from Wrap leads nowhere."]);
}

#[test]
fn a_page_in_a_page_is_inside_both_and_one_that_nothing_uses_is_not_in_the_model() {
    let lead = |number: u32, name: &str, to: usize| page(number, vec![element(1, COLLAPSED, name)], Vec::new(), &[(0, to)]);
    let drawn = made(&[lead(1, "A", 1), lead(2, "B", 2), page(3, vec![element(1, TASK, "C")], Vec::new(), &[]), lead(3, "D", 2)]);
    assert_eq!(names(&drawn), ["A", "B", "C"]);
    assert_eq!(drawn.model.nodes.iter().map(|node| node.parent).collect::<Vec<_>>(), [None, Some(NodeId(0)), Some(NodeId(1))]);
    assert_eq!(drawn.used, BTreeSet::from([0, 1, 2]));
}

#[test]
fn each_pool_with_a_step_is_a_process_and_what_stands_in_none_is_one_called_as_the_page() {
    let in_pool = |pool: Option<usize>, shape: u32| Element { pool, ..element(shape, TASK, "A") };
    let mut first = page(1, vec![in_pool(None, 1), in_pool(Some(2), 2), in_pool(Some(0), 3), in_pool(Some(2), 4)], Vec::new(), &[]);
    first.graph.pools = ["Shop", "Empty", "Bank"].map(|name| Pool { shape: 9, name: name.to_owned(), lanes: Vec::new() }).to_vec();
    let drawn = made(&[first]);
    assert_eq!(drawn.model.processes.iter().map(|process| process.name.as_str()).collect::<Vec<_>>(), ["Shop", "Bank", "Order"]);
    assert_eq!(drawn.model.nodes.iter().map(|node| node.process.0).collect::<Vec<_>>(), [2, 1, 0, 1]);
}

#[test]
fn the_content_of_a_sub_process_is_in_its_process() {
    let in_pool = |pool: usize, shape: u32, kind: ElementKind| Element { pool: Some(pool), ..element(shape, kind, "A") };
    let mut first = page(1, vec![in_pool(0, 1, TASK), in_pool(1, 2, COLLAPSED)], Vec::new(), &[(1, 1)]);
    first.graph.pools = ["Shop", "Bank"].map(|name| Pool { shape: 9, name: name.to_owned(), lanes: Vec::new() }).to_vec();
    let drawn = made(&[first, page(2, vec![element(1, TASK, "B")], Vec::new(), &[])]);
    assert_eq!(drawn.model.nodes.iter().map(|node| node.process.0).collect::<Vec<_>>(), [0, 1, 1]);
}

#[test]
fn an_event_on_an_edge_waits_on_the_activity_of_its_own_copy() {
    let late = ElementKind::Event { position: Position::Intermediate, trigger: Shown::Timer };
    let event = Element { attached_to: Some(0), ..element(2, late, "Late") };
    let first = page(1, vec![element(1, COLLAPSED, "A"), element(2, COLLAPSED, "B")], Vec::new(), &[(0, 1), (1, 1)]);
    let drawn = made(&[first, page(2, vec![element(1, TASK, "Wrap"), event], Vec::new(), &[])]);
    let on = |at: usize| if let Kind::Boundary { on, .. } = &drawn.model.nodes[at].kind { on.0 } else { panic!("{:?}", drawn.model.nodes[at]) };
    assert_eq!((on(3), on(5)), (2, 4));
}

#[test]
fn signals_with_one_name_are_one_and_those_without_a_name_have_nothing_in_common() {
    let signal = |position: Position, name: &str| element(1, ElementKind::Event { position, trigger: Shown::Signal }, name);
    let (thrown, caught) = (Position::IntermediateThrowing, Position::Intermediate);
    let events = vec![signal(thrown, "Paid"), signal(caught, "Paid"), signal(thrown, ""), signal(caught, "")];
    let drawn = made(&[page(1, events, Vec::new(), &[])]);
    let name = |at: usize| match &drawn.model.nodes[at].kind {
        Kind::Throw(Trigger::Signal(name)) | Kind::Catch(Trigger::Signal(name)) => name.as_str(),
        other => panic!("{other:?}"),
    };
    assert_eq!((name(0), name(1)), ("Paid", "Paid"));
    assert_ne!(name(2), name(3));
    assert_eq!(drawn.model.nodes[2].name, "", "the words of a finding still say that it has no name");
}

/// The refusal of a page with three uses of a page that holds `tasks` tasks and `flows` flows, `None` when it is taken.
fn refused(tasks: u32, flows: usize) -> Option<String> {
    let first = page(1, (1..=3).map(|shape| element(shape, COLLAPSED, "A")).collect(), Vec::new(), &[(0, 1), (1, 1), (2, 1)]);
    let content = (1..=tasks).map(|shape| element(shape, TASK, "B")).collect();
    let second = page(2, content, vec![sequence(0, 1); flows], &[]);
    of(&drawing(), &[first, second]).err().map(|problem| problem.message)
}

#[test]
fn the_copies_together_are_held_to_what_a_simulation_takes() {
    assert_eq!(refused(1_665, 2_666), None);
    let too_many = |what: &str| Some(format!("This process has more than {what}, the most that a simulation takes. Each use of a page counts."));
    assert_eq!(refused(1_666, 0), too_many("5,000 elements"));
    assert_eq!(refused(2, 2_667), too_many("8,000 sequence flows"));
}

#[test]
fn sub_processes_that_use_pages_that_use_pages_end_at_the_limit_and_not_in_memory() {
    let two = |next: usize| page(1, vec![element(1, COLLAPSED, "A"), element(2, COLLAPSED, "B")], Vec::new(), &[(0, next), (1, next)]);
    let pages: Vec<Page> = (1..=60).map(two).chain([page(1, vec![element(1, TASK, "C")], Vec::new(), &[])]).collect();
    let refused = of(&drawing(), &pages).unwrap_err();
    assert!(refused.message.contains("5,000 elements"), "{}", refused.message);
}

#[test]
fn a_page_without_a_step_is_an_empty_model() {
    let drawn = made(&[page(1, vec![element(1, ElementKind::Annotation, "Why")], Vec::new(), &[])]);
    assert_eq!(drawn.model, Model::default());
}
