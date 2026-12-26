use super::{shares, shares_on};
use crate::graph::Graph;
use crate::test_support::{Draft, task};
use crate::{FlowRule, Gateway, Kind, NodeId, Trigger};

const CHOOSING: [Gateway; 3] = [Gateway::Exclusive, Gateway::Inclusive, Gateway::Event];

/// The shares of the flows that leave an element of kind `kind` with these probabilities.
fn after(kind: Kind, set: &[Option<f64>]) -> Vec<f64> {
    after_with(kind, set, &[])
}

/// As [`after`], with the rule of the first flows.
fn after_with(kind: Kind, set: &[Option<f64>], rules: &[FlowRule]) -> Vec<f64> {
    let mut draft = Draft::new();
    let before = draft.node("Before", task());
    let node = draft.node("Node", kind);
    draft.share(before, node, Some(0.123));
    for share in set {
        let next = draft.node("Next", task());
        draft.share(node, next, *share);
        // Flows of other elements in between change nothing.
        draft.share(before, next, Some(0.9));
    }
    for (at, rule) in rules.iter().enumerate() {
        draft.model.flows[1 + 2 * at].rule = *rule;
    }
    let found = shares(&draft.model, &draft.scenario, node);
    let graph = Graph::new(&draft.model).unwrap();
    assert_eq!(shares_on(&graph, &draft.model, &draft.scenario, node), found);
    found
}

#[test]
fn flows_without_a_probability_share_what_is_left() {
    for gateway in CHOOSING {
        assert_eq!(after(Kind::Gateway(gateway), &[Some(0.4), None, None]), [0.4, 0.3, 0.3], "{gateway:?}");
        assert_eq!(after(Kind::Gateway(gateway), &[None; 4]), [0.25; 4], "{gateway:?}");
        assert_eq!(after(Kind::Gateway(gateway), &[None, Some(0.6)]), [0.4, 0.6], "{gateway:?}");
        assert_eq!(after(Kind::Gateway(gateway), &[]), [], "{gateway:?}");
    }
}

#[test]
fn nothing_is_left_when_the_set_shares_pass_one() {
    assert_eq!(after(Kind::Gateway(Gateway::Inclusive), &[Some(0.8), None, Some(0.7), None]), [0.8, 0.0, 0.7, 0.0]);
    assert_eq!(after(Kind::Gateway(Gateway::Inclusive), &[Some(1.0), None]), [1.0, 0.0]);
}

#[test]
fn a_flow_that_is_always_taken_has_all_tokens() {
    assert_eq!(after(Kind::Gateway(Gateway::Parallel), &[Some(0.4), None]), [1.0, 1.0]);
    assert_eq!(after(task(), &[Some(0.4), None]), [1.0, 1.0]);
    assert_eq!(after(Kind::Start(Trigger::None), &[None]), [1.0]);
}

#[test]
fn flows_of_an_activity_with_a_condition_share_as_after_an_inclusive_gateway() {
    let rules = [FlowRule::Condition, FlowRule::Always, FlowRule::Condition, FlowRule::Default];
    assert_eq!(after_with(task(), &[Some(0.5), Some(0.9), None, None], &rules), [0.5, 1.0, 0.25, 0.25]);
}

#[test]
fn every_share_is_from_nothing_to_all_whatever_the_scenario_holds() {
    let hostile = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.5, 7.0, 1e300];
    for gateway in CHOOSING {
        for first in hostile {
            for second in hostile {
                let found = after(Kind::Gateway(gateway), &[Some(first), None, Some(second), None]);
                assert!(found.len() == 4 && found.iter().all(|share| (0.0..=1.0).contains(share)), "{first} {second}: {found:?}");
            }
        }
    }
}

#[test]
fn an_element_or_a_list_that_is_not_there_has_no_shares_to_give() {
    let (mut draft, start, ..) = Draft::sound();
    assert_eq!(shares(&draft.model, &draft.scenario, NodeId(99)), []);
    draft.scenario.flows.clear();
    assert_eq!(shares(&draft.model, &draft.scenario, start), [1.0]);
}
