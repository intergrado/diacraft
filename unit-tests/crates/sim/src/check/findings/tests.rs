use super::Findings;
use crate::{FindingKind, FlowId, NodeId, Place, ProcessId, ResourceId, Weight};

const KIND: FindingKind = FindingKind::LoopMarker;

#[test]
fn findings_stand_in_the_order_of_their_places() {
    let mut found = Findings::default();
    found.warns(Place::Resource(ResourceId(0)), KIND, "resource");
    found.warns(Place::Flow(FlowId(0)), KIND, "flow");
    found.warns(Place::Node(NodeId(7)), KIND, "node 7");
    found.stops(Place::Node(NodeId(2)), KIND, "node 2");
    found.missing(Place::Node(NodeId(7)), KIND, "node 7 again");
    found.missing(Place::Process(ProcessId(3)), KIND, "process");
    found.missing(Place::Model, KIND, "model");
    let words: Vec<String> = found.in_order().into_iter().map(|finding| finding.words).collect();
    assert_eq!(words, ["model", "process", "node 2", "node 7", "node 7 again", "flow", "resource"]);
}

/// Were a finding that stops the run among those left out, the run would start.
#[test]
fn of_too_many_findings_those_that_stop_a_run_stay() {
    let mut found = Findings::default();
    for node in 0..600 {
        found.warns(Place::Node(NodeId(node)), KIND, "");
        found.missing(Place::Node(NodeId(node)), KIND, "");
    }
    for node in 500..600 {
        found.stops(Place::Node(NodeId(node)), KIND, "");
    }
    let kept = found.in_order();
    let weights = |weight| kept.iter().filter(|finding| finding.weight == weight).map(|finding| finding.at).collect::<Vec<_>>();
    let nodes = |from: u32, to: u32| (from..to).map(|node| Place::Node(NodeId(node))).collect::<Vec<_>>();
    assert_eq!(kept.len(), 1_000);
    assert_eq!(weights(Weight::Stops), nodes(500, 600));
    assert_eq!(weights(Weight::Missing), nodes(0, 600));
    assert_eq!(weights(Weight::Warns), nodes(0, 300));
    assert!(kept.is_sorted_by_key(|finding| finding.at));
}

#[test]
fn as_many_findings_as_may_be_all_stay() {
    let mut found = Findings::default();
    for node in 0..1_000 {
        found.warns(Place::Node(NodeId(node)), KIND, "");
    }
    assert_eq!(found.in_order().len(), 1_000);
}
