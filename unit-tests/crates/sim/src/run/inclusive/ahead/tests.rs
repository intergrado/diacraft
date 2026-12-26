use super::{Ahead, BITS, Spot};
use crate::graph::Graph;
use crate::ids::Position as _;
use crate::limits::MAX_FLOWS;
use crate::tally::steps_of;
use crate::test_support::{Draft, sub_process, task};
use crate::{FlowId, Gateway, Kind, NodeId, Trigger};

fn join() -> Kind {
    Kind::Gateway(Gateway::Inclusive)
}

fn ahead(draft: &Draft) -> (Ahead, Graph) {
    let graph = Graph::new(&draft.model).unwrap();
    (Ahead::new(&draft.model, &graph), graph)
}

/// Which of the flows into `join` lie ahead of a token at `node`.
fn flows_ahead(draft: &Draft, node: NodeId, join: NodeId) -> Vec<FlowId> {
    let (ahead, graph) = ahead(draft);
    let is_ahead = |flow: &FlowId| {
        let bit = ahead.bits[flow.at()].unwrap();
        ahead.sets[node.at() * ahead.words + bit / BITS] & (1 << (bit % BITS)) != 0
    };
    graph.incoming(join).iter().copied().filter(is_ahead).collect()
}

/// `Work` leads to the join, and the event on its edge does by another way. A flow of 0 % is a path.
#[test]
fn a_path_goes_along_flows_and_out_of_an_edge_and_over_a_link() {
    let mut draft = Draft::new();
    let [start, work, late, jump] =
        [("Start", Kind::Start(Trigger::None)), ("Work", sub_process()), ("Late", task()), ("Jump", Kind::Throw(Trigger::Link("on".to_owned())))]
            .map(|(name, kind)| draft.node(name, kind));
    let edge = draft.node("Edge", Kind::Boundary { on: work, trigger: Trigger::Timer, interrupts: true });
    let (land, any) = (draft.node("Land", Kind::Catch(Trigger::Link("on".to_owned()))), draft.node("Any", join()));
    let (after, end) = (draft.node("After", task()), draft.node("End", Kind::End(Trigger::None)));
    let inside = draft.inside(work, "Inside", task());
    draft.flow(start, work);
    let direct = draft.share(work, any, Some(0.0));
    draft.flow(edge, late);
    let by_edge = draft.flow(late, any);
    let by_link = draft.flow(land, any);
    draft.flow(late, jump);
    draft.flow(any, after);
    draft.flow(after, end);
    for (node, wanted) in [
        (start, vec![direct, by_edge, by_link]),
        (work, vec![direct, by_edge, by_link]),
        (edge, vec![by_edge, by_link]),
        (late, vec![by_edge, by_link]),
        (jump, vec![by_link]),
        (land, vec![by_link]),
        (any, vec![]),
        (after, vec![]),
        (end, vec![]),
        (inside, vec![]),
    ] {
        assert_eq!(flows_ahead(&draft, node, any), wanted, "{}", draft.model.nodes[node.at()].name);
    }
}

/// A path that passes the join does not count for it, and counts for the next one. No token goes out of an end event.
#[test]
fn a_path_ends_at_its_join_and_goes_on_to_the_next() {
    let mut draft = Draft::new();
    let [first, second] = ["First", "Second"].map(|name| draft.node(name, join()));
    let [a, b, back] = ["A", "B", "Back"].map(|name| draft.node(name, task()));
    let end = draft.node("End", Kind::End(Trigger::None));
    let [a1, back1, out, b2] = [(a, first), (back, first), (first, second), (b, second)].map(|(from, to)| draft.flow(from, to));
    draft.flow(first, back);
    draft.flow(a, end);
    let lost = draft.flow(end, second);
    assert_eq!((flows_ahead(&draft, a, first), flows_ahead(&draft, a, second)), (vec![a1], vec![out]));
    assert_eq!((flows_ahead(&draft, back, first), flows_ahead(&draft, back, second)), (vec![back1], vec![out]));
    assert_eq!((flows_ahead(&draft, first, first), flows_ahead(&draft, first, second)), (vec![], vec![out]));
    assert_eq!((flows_ahead(&draft, b, first), flows_ahead(&draft, b, second)), (vec![], vec![b2]));
    assert_eq!(flows_ahead(&draft, end, second), []);
    let (ahead, graph) = ahead(&draft);
    assert_eq!((ahead.joins().collect::<Vec<_>>(), graph.incoming(second).contains(&lost)), (vec![first, second], true));
}

/// The bits of the second join begin in the middle of a word, and those of the first reach over two.
#[test]
fn a_token_holds_a_join_when_it_leads_to_empty_flows_alone() {
    let mut draft = Draft::new();
    let [wide, narrow] = ["Wide", "Narrow"].map(|name| draft.node(name, join()));
    let tasks: Vec<_> = (0..100).map(|_| draft.node("A", task())).collect();
    let into: Vec<_> = tasks.iter().map(|task| draft.flow(*task, wide)).collect();
    let [both, one] = [70, 99].map(|at| draft.flow(tasks[at], narrow));
    let split = draft.node("Split", Kind::Gateway(Gateway::Parallel));
    draft.flow(split, tasks[3]);
    draft.flow(split, tasks[70]);
    let (ahead, _) = ahead(&draft);
    let holds = |spot, join, filled: &[FlowId]| ahead.holds(&draft.model, spot, join, &ahead.filled(join, filled.iter().copied()));
    for at in [0, 63, 64, 70, 99] {
        assert!(holds(Spot::Node(tasks[at]), wide, &[into[1], into[98]]), "{at}");
        assert!(!holds(Spot::Node(tasks[at]), wide, &[into[1], into[at]]), "{at}");
        // On its way there it holds the join until a token waits on its flow.
        assert!(holds(Spot::Flow(into[at]), wide, &[into[1]]) && !holds(Spot::Flow(into[at]), wide, &[into[at]]), "{at}");
        assert_eq!(holds(Spot::Node(tasks[at]), narrow, &[]), at == 70 || at == 99, "{at}");
    }
    // The split leads to two flows. A token on one of them is enough.
    assert!(holds(Spot::Node(split), wide, &[into[5]]) && !holds(Spot::Node(split), wide, &[into[5], into[3]]));
    assert!(!holds(Spot::Node(split), wide, &[into[70]]) && !holds(Spot::Node(split), narrow, &[both]) && holds(Spot::Node(split), narrow, &[one]));
}

#[test]
fn a_model_without_an_inclusive_join_keeps_no_sets() {
    let mut draft = Draft::new();
    let (a, split) = (draft.node("A", task()), draft.node("Split", join()));
    draft.flow(a, split);
    draft.flow(split, a);
    assert_eq!((ahead(&draft).0.sets.len(), ahead(&draft).0.joins().count()), (0, 0));
}

/// Every element of the ring lies before every flow into the join, and is passed once for each.
#[test]
fn the_walk_before_a_run_takes_steps_by_the_flows_and_the_elements() {
    let walked = |elements: usize| {
        let mut draft = Draft::new();
        let any = draft.node("Any", join());
        let ring: Vec<_> = (0..elements).map(|_| draft.node("A", task())).collect();
        for (at, node) in ring.iter().enumerate() {
            draft.flow(*node, ring[(at + 1) % elements]);
        }
        for node in ring.iter().cycle().take(50) {
            draft.flow(*node, any);
        }
        let graph = Graph::new(&draft.model).unwrap();
        assert!(draft.model.flows.len() < MAX_FLOWS);
        steps_of(|| assert_eq!(Ahead::new(&draft.model, &graph).joins().count(), 1))
    };
    let (some, twice) = (walked(1_000), walked(2_000));
    // Of a flow: each element, who leads to it, and its link.
    assert!(some <= 50 * 1_000 * 4 + 20_000 && twice * 10 <= some * 21, "{some} {twice}");
}
