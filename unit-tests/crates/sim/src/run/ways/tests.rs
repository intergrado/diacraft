use super::{Take, Way, Ways, each};
use crate::graph::Graph;
use crate::random::{Draws, Use};
use crate::test_support::{Draft, task};
use crate::{FlowId, FlowRule, Gateway, Kind, NodeId};

/// `A` of `kind`, with flows of these rules and probabilities to `End`.
fn after(kind: Kind, flows: &[(FlowRule, Option<f64>)]) -> (Draft, Graph, Ways) {
    let mut draft = Draft::new();
    let (from, end) = (draft.node("A", kind), draft.node("End", task()));
    for (rule, share) in flows {
        let flow = draft.share(from, end, *share);
        draft.model.flows[flow.0 as usize].rule = *rule;
    }
    let graph = Graph::new(&draft.model).unwrap();
    let ways = Ways::new(&draft.model, &draft.scenario, &graph);
    (draft, graph, ways)
}

/// What the next `tokens` tokens out of `A` take, and the draws after them.
fn taken((_, graph, ways): &(Draft, Graph, Ways), tokens: usize) -> (Vec<Vec<u32>>, Draws) {
    let mut draws = Draws::new(1, 2);
    let mut one = || -> Vec<u32> {
        let mut taken = Vec::new();
        ways.choose(NodeId(0), graph.outgoing(NodeId(0)), &mut draws, &mut taken);
        taken.iter().map(|flow| flow.0).collect()
    };
    ((0..tokens).map(|_| one()).collect(), draws)
}

/// How many draws `draws` has given for the choices of `A`.
fn draws_given(mut draws: Draws) -> usize {
    let (next, mut fresh) = (draws.share(NodeId(0), Use::Choice), Draws::new(1, 2));
    (0..1_000).position(|_| fresh.share(NodeId(0), Use::Choice) == next).unwrap()
}

/// One draw a token, and the first flow whose sum is above it.
#[test]
fn an_exclusive_gateway_takes_one_flow_by_one_draw() {
    let ways = after(Kind::Gateway(Gateway::Exclusive), &[(FlowRule::Always, Some(0.4)), (FlowRule::Default, None), (FlowRule::Condition, None)]);
    let mut draws = Draws::new(1, 2);
    let wanted: Vec<_> = (0..50)
        .map(|_| match draws.share(NodeId(0), Use::Choice) {
            drawn if drawn < 0.4 => vec![0],
            drawn if drawn < 0.7 => vec![1],
            _ => vec![2],
        })
        .collect();
    let (found, draws) = taken(&ways, 50);
    assert_eq!((found, draws_given(draws)), (wanted, 50));
}

/// What rounding leaves goes to the last flow with a share, and never to one without.
#[test]
fn a_draw_above_the_last_sum_takes_the_last_flow_with_a_share() {
    let flows = [FlowId(0), FlowId(1), FlowId(2)];
    let ways = Ways { nodes: vec![Way::One { sums: vec![0.0, 1e-300, 1e-300], last: 1 }] };
    let mut found = Vec::new();
    ways.choose(NodeId(0), &flows, &mut Draws::new(1, 1), &mut found);
    assert_eq!(found, [FlowId(1)]);
    let (_, _, ways) = after(Kind::Gateway(Gateway::Exclusive), &[(FlowRule::Always, Some(1.0)), (FlowRule::Always, None)]);
    assert_eq!(ways.nodes[0], Way::One { sums: vec![1.0, 1.0], last: 0 });
}

/// A draw for each flow but the default one, whatever the first ones say.
#[test]
fn an_inclusive_gateway_draws_for_each_flow_but_the_default() {
    let (always, default) = (FlowRule::Always, FlowRule::Default);
    let ways = after(Kind::Gateway(Gateway::Inclusive), &[(default, None), (always, Some(0.0)), (always, Some(1.0))]);
    let (found, draws) = taken(&ways, 5);
    assert_eq!((found, draws_given(draws)), (vec![vec![2]; 5], 10));
    // The default flow stands first, and is the first of the taken ones.
    let ways = after(Kind::Gateway(Gateway::Inclusive), &[(default, None), (always, Some(0.0)), (always, Some(0.0))]);
    assert_eq!(taken(&ways, 1).0, [[0]]);
}

/// The second row with the default flow before the plain one: the order is the model's.
#[test]
fn the_flows_taken_stand_in_the_order_of_the_model() {
    let ways = after(task(), &[(FlowRule::Default, None), (FlowRule::Condition, Some(0.0)), (FlowRule::Always, None)]);
    assert_eq!(taken(&ways, 1).0, [[0, 2]]);
}

#[test]
fn in_need_the_most_probable_flow_is_taken_and_the_first_of_equals() {
    let draws = |shares: &[f64]| each(shares.iter().map(|share| Take::Draws(*share)).collect());
    let spare = |way: Way| if let Way::Each { spare, .. } = way { spare } else { None };
    assert_eq!([spare(draws(&[0.1, 0.3, 0.3])), spare(draws(&[0.0, 0.0])), spare(draws(&[]))], [Some(1), Some(0), None]);
    assert_eq!(spare(each(vec![Take::Draws(0.3), Take::Always])), None);
    assert_eq!(spare(each(vec![Take::Draws(0.3), Take::Always, Take::InNeed])), Some(2));
}

#[test]
fn without_a_flow_nothing_is_taken_and_nothing_drawn() {
    for kind in [Kind::Gateway(Gateway::Exclusive), Kind::Gateway(Gateway::Inclusive), Kind::Gateway(Gateway::Parallel), task()] {
        let (found, draws) = taken(&after(kind, &[]), 1);
        assert_eq!((found, draws_given(draws)), (vec![vec![]], 0));
    }
}
