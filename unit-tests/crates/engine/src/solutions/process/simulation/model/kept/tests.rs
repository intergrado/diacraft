//! Which elements and flows of a page a run takes, on pages made by hand.

use diacraft_bpmn::model::{Direction, Repeats, Task, Trigger};
use diacraft_sim::Trigger as Happens;
use diacraft_testkit::build::{DocBuilder, PageBuilder};

use super::*;
use crate::solutions::process::graph::Pool;
use crate::solutions::process::simulation::fixtures::{CALL, END, EXPANDED, SEQUENCE, START, TASK, connector, element, graph};
use crate::solutions::process::simulation::takes::Links;

const TIMER: ElementKind = ElementKind::Event { position: Position::Intermediate, trigger: Trigger::Timer };

/// The page 1 with `elements` and `flows`, no element of which has its content elsewhere.
fn page(elements: Vec<Element>, flows: Vec<Connector>) -> Page {
    let graph = graph(elements, flows);
    let doc = DocBuilder::new().page(1, PageBuilder::new()).build();
    let mut links = Links::new(&doc);
    let holds = (0..graph.elements.len()).map(|at| links.holds_inside(&graph, at)).collect();
    Page { holds, content: vec![None; graph.elements.len()], graph }
}

fn inside(scope: usize, element: Element) -> Element {
    Element { scope: Some(scope), ..element }
}

/// `element` on the edge of the sub-process at `of`.
fn on_edge(of: usize, element: Element) -> Element {
    Element { scope: Some(of), attached_to: Some(of), ..element }
}

fn in_pool(pool: usize, element: Element) -> Element {
    Element { pool: Some(pool), ..element }
}

fn sequence(from: usize, to: usize) -> Connector {
    connector(100, SEQUENCE, Some(from), Some(to))
}

/// The places in the graph of the elements that are taken.
fn elements(kept: &Kept) -> Vec<usize> {
    kept.nodes.iter().map(|node| node.element).collect()
}

/// The two places in the graph that each flow taken joins.
fn joined(kept: &Kept) -> Vec<(usize, usize)> {
    kept.flows.iter().map(|flow| (kept.nodes[flow.from].element, kept.nodes[flow.to].element)).collect()
}

fn words(kept: &Kept) -> Vec<&str> {
    kept.notes.iter().map(|note| note.words.as_str()).collect()
}

#[test]
fn the_steps_and_the_flows_between_them_are_taken_in_the_order_of_the_page() {
    let flow = |condition: Condition, from: usize, to: usize| connector(100, LinkKind::Sequence(condition), Some(from), Some(to));
    let page = page(
        vec![element(1, START, "S"), element(2, ElementKind::Annotation, "Why"), element(3, TASK, "A"), element(4, END, "E")],
        vec![flow(Condition::None, 0, 2), flow(Condition::Expression, 2, 3), flow(Condition::Default, 2, 3)],
    );
    let kept = of(&page, true);
    assert_eq!(elements(&kept), [0, 2, 3]);
    assert_eq!(joined(&kept), [(0, 2), (2, 3), (2, 3)]);
    assert_eq!(kept.flows.iter().map(|flow| flow.rule).collect::<Vec<_>>(), [FlowRule::Always, FlowRule::Condition, FlowRule::Default]);
    assert_eq!(kept.flows.iter().map(|flow| flow.flow).collect::<Vec<_>>(), [0, 1, 2]);
    assert!(kept.notes.is_empty(), "{:?}", kept.notes);
}

#[test]
fn a_flow_with_a_loose_end_or_an_end_at_no_step_is_left_out_in_words_and_an_association_in_silence() {
    let loose = |from: Option<usize>, to: Option<usize>| connector(100, SEQUENCE, from, to);
    let page = page(
        vec![element(1, TASK, "A"), element(2, ElementKind::Data, "Form")],
        vec![
            loose(Some(0), None),
            loose(None, Some(0)),
            loose(Some(0), Some(1)),
            connector(100, LinkKind::Message, Some(0), None),
            connector(100, LinkKind::Association(Direction::One), Some(0), None),
            connector(100, LinkKind::Data, Some(1), Some(0)),
        ],
    );
    let kept = of(&page, true);
    let nowhere = "The flow from A leads nowhere.";
    assert_eq!(words(&kept), [nowhere, "The flow to A comes from nowhere.", nowhere, nowhere]);
    assert!(kept.flows.is_empty() && kept.messages.is_empty());
}

#[test]
fn a_waiting_event_on_the_edge_of_a_task_stands_beside_it() {
    let event = Element { attached_to: Some(0), ..element(2, TIMER, "Late") };
    let page = page(vec![element(1, TASK, "A"), event, element(3, TASK, "B")], vec![sequence(1, 2)]);
    let kept = of(&page, true);
    assert_eq!(kept.nodes[1].kind, Kind::Boundary { on: NodeId(0), trigger: Happens::Timer, interrupts: true });
    assert_eq!((kept.nodes[1].parent, joined(&kept)), (None, vec![(1, 2)]));
}

#[test]
fn a_waiting_event_on_the_edge_of_a_sub_process_leads_out_of_it_and_nothing_inside_leads_to_it() {
    let page = page(
        vec![element(1, EXPANDED, "Pack"), inside(0, element(2, TASK, "Wrap")), on_edge(0, element(3, TIMER, "Late")), element(4, TASK, "Call")],
        vec![sequence(2, 3), sequence(1, 2)],
    );
    let kept = of(&page, true);
    assert_eq!(kept.nodes.iter().map(|node| node.parent).collect::<Vec<_>>(), [None, Some(0), None, None]);
    assert_eq!(kept.nodes[2].kind, Kind::Boundary { on: NodeId(0), trigger: Happens::Timer, interrupts: true });
    assert_eq!(joined(&kept), [(2, 3)]);
    assert_eq!(words(&kept), ["The flow from Wrap to Late leads from one process or sub-process into another. The run leaves it out."]);
}

#[test]
fn a_start_and_an_end_on_the_edge_of_a_sub_process_are_inside_and_what_is_outside_joins_the_sub_process() {
    let page = page(
        vec![
            element(1, EXPANDED, "Pack"),
            on_edge(0, element(2, START, "In")),
            inside(0, element(3, TASK, "Wrap")),
            on_edge(0, element(4, END, "Out")),
            element(5, TASK, "Before"),
            element(6, TASK, "After"),
        ],
        vec![sequence(4, 1), sequence(1, 2), sequence(2, 3), sequence(3, 5)],
    );
    let kept = of(&page, true);
    assert_eq!(kept.nodes.iter().map(|node| node.parent).collect::<Vec<_>>(), [None, Some(0), Some(0), Some(0), None, None]);
    assert_eq!(joined(&kept), [(4, 0), (1, 2), (2, 3), (0, 5)]);
    assert_eq!(kept.nodes[0].kind, Kind::SubProcess(diacraft_sim::Activity::default()));
}

#[test]
fn the_events_on_the_edge_of_an_empty_sub_process_are_left_out_and_their_flows_are_its_own() {
    let page = page(
        vec![
            element(1, EXPANDED, "Pack"),
            on_edge(0, element(2, START, "In")),
            on_edge(0, element(3, END, "Out")),
            element(4, TASK, "Before"),
            element(5, TASK, "After"),
        ],
        vec![sequence(3, 1), sequence(2, 4)],
    );
    let kept = of(&page, true);
    assert_eq!(elements(&kept), [0, 3, 4]);
    assert_eq!(kept.nodes[0].kind, Kind::Activity(diacraft_sim::Activity::default()));
    assert_eq!(joined(&kept), [(3, 0), (0, 4)]);
    assert!(kept.notes.is_empty(), "{:?}", kept.notes);
}

#[test]
fn what_stands_in_a_call_activity_is_no_part_of_the_run_at_any_depth() {
    let page = page(
        vec![
            element(1, CALL, "Pay"),
            inside(0, element(2, EXPANDED, "Check")),
            inside(1, element(3, TASK, "Look")),
            inside(1, element(4, TASK, "Sign")),
            element(5, TASK, "After"),
        ],
        vec![sequence(2, 3), sequence(0, 4)],
    );
    let kept = of(&page, true);
    assert_eq!(elements(&kept), [0, 4]);
    assert_eq!(joined(&kept), [(0, 4)]);
    assert!(kept.notes.is_empty(), "{:?}", kept.notes);
}

/// Two pools with a task in each, joined by the flows `flows`; the frames are the elements 0 and 1, the tasks 2 and 3.
fn two_pools(flows: Vec<Connector>) -> Page {
    let frame = |shape: u32, pool: usize, name: &str| in_pool(pool, element(shape, ElementKind::Pool, name));
    let task = |shape: u32, pool: usize, name: &str| in_pool(pool, element(shape, TASK, name));
    let mut page = page(vec![frame(1, 0, "Shop"), frame(2, 1, "Bank"), task(3, 0, "Sell"), task(4, 1, "Pay")], flows);
    page.graph.pools = [(1, "Shop"), (2, "Bank")].map(|(shape, name)| Pool { shape, name: name.to_owned(), lanes: Vec::new() }).to_vec();
    page
}

#[test]
fn a_message_joins_two_pools_and_a_sequence_flow_does_not() {
    let message = |from: usize, to: usize| connector(100, LinkKind::Message, Some(from), Some(to));
    let kept = of(&two_pools(vec![message(2, 3), message(3, 0), message(1, 2), sequence(2, 3)]), true);
    assert_eq!(kept.messages, [(0, 1)], "a message at the edge of a pool comes from and goes to nobody who is drawn");
    assert_eq!(kept.nodes.iter().map(|node| node.pool).collect::<Vec<_>>(), [Some(0), Some(1)]);
    assert!(kept.flows.is_empty());
    assert_eq!(words(&kept), ["The flow from Sell to Pay leads from one process or sub-process into another. The run leaves it out."]);
}

#[test]
fn on_the_page_of_a_sub_process_the_pools_are_no_processes() {
    let kept = of(&two_pools(vec![sequence(2, 3)]), false);
    assert_eq!(kept.nodes.iter().map(|node| node.pool).collect::<Vec<_>>(), [None, None]);
    assert_eq!(joined(&kept), [(2, 3)]);
}

#[test]
fn what_takes_work_back_is_no_part_of_the_run() {
    let undo = ElementKind::Task { task: Task::Plain, repeats: Repeats::No, for_compensation: true };
    let event = ElementKind::Event { position: Position::Intermediate, trigger: Trigger::Compensation };
    let taken_back = Element { attached_to: Some(0), ..element(2, event, "") };
    let association = |to: usize| connector(100, LinkKind::Association(Direction::One), Some(1), Some(to));
    let page = page(
        vec![element(1, TASK, "Book"), taken_back, element(3, undo, "Cancel"), element(4, TASK, "Refund"), element(5, TASK, "Tell")],
        vec![association(2), association(3), association(4), sequence(0, 4)],
    );
    assert_eq!(elements(&of(&page, true)), [0, 1, 4], "a task with a flow of its own is a step whatever else leads to it");
}

#[test]
fn elements_that_hold_each_other_are_no_part_of_the_run_and_the_read_ends() {
    let page = page(
        vec![inside(1, element(1, EXPANDED, "A")), inside(0, element(2, EXPANDED, "B")), inside(1, element(3, TASK, "C")), element(4, TASK, "D")],
        Vec::new(),
    );
    assert_eq!(elements(&of(&page, true)), [3]);
}

#[test]
fn a_deep_nest_of_sub_processes_is_walked_once() {
    let deep = 4_000;
    let nested = (0..deep).map(|at| {
        let one = element(u32::try_from(at + 1).unwrap(), EXPANDED, "A");
        if at + 1 < deep { inside(at + 1, one) } else { one }
    });
    let page = page(nested.collect(), Vec::new());
    let before = crate::tally::core::model_steps();
    let kept = of(&page, true);
    let steps = crate::tally::core::model_steps() - before;
    assert_eq!(kept.nodes.len(), deep);
    assert_eq!((kept.nodes[0].parent, kept.nodes[deep - 1].parent), (Some(1), None));
    assert!(steps < 5 * deep, "{steps} steps for {deep} elements");
}
