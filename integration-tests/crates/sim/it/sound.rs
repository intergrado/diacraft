//! A process that is as it should be.

use diacraft_sim::{Flow, FlowRule, Kind, Level, Model, Node, NodeData, NodeId, Process, ProcessId, Scenario, TimeUnit, Trigger, check};

#[test]
fn a_process_of_one_start_and_one_end_has_nothing_to_find() {
    let node = |name: &str, kind| Node { name: name.to_owned(), process: ProcessId(0), parent: None, kind };
    let model = Model {
        processes: vec![Process { name: "Orders".to_owned() }],
        nodes: vec![node("Order received", Kind::Start(Trigger::None)), node("Done", Kind::End(Trigger::None))],
        flows: vec![Flow { from: NodeId(0), to: NodeId(1), rule: FlowRule::Always }],
        messages: Vec::new(),
    };
    let scenario = Scenario {
        unit: TimeUnit::Minute,
        duration: None,
        warm_up: None,
        seed: 1,
        nodes: vec![NodeData { arrivals: Some(1), ..NodeData::default() }, NodeData::default()],
        flows: vec![None],
        resources: Vec::new(),
    };
    for level in [Level::Validation, Level::Time] {
        assert_eq!(check(&model, &scenario, level), Ok(Vec::new()), "{level:?}");
    }
}
