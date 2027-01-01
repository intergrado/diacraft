//! What a program is told of a check, a run and its tables.

use diacraft_sim::{Column, Flow, FlowId, FlowRule, Kind, Model, Node, Process, ProcessId, ResourceId, Scenario, TimeUnit, Trigger};

use super::*;

/// A process of a start event and an end event with one resource, drawn as the shapes 4 and 5 and the flow 6 of the page 2.
fn prepared(notes: Vec<LeftOut>) -> Prepared {
    let node = |name: &str, kind: Kind| Node { name: name.to_owned(), process: ProcessId(0), parent: None, kind };
    let shape = |id: u32| Place::Shape { page: 2, id };
    Prepared {
        model: Model {
            processes: vec![Process { name: "Order".to_owned() }],
            nodes: vec![node("S", Kind::Start(Trigger::None)), node("E", Kind::End(Trigger::None))],
            flows: vec![Flow { from: NodeId(0), to: NodeId(1), rule: FlowRule::Always }],
            messages: Vec::new(),
        },
        scenario: Scenario {
            unit: TimeUnit::Minute,
            duration: None,
            warm_up: None,
            seed: 1,
            nodes: Vec::new(),
            flows: Vec::new(),
            resources: Vec::new(),
        },
        currency: "USD".to_owned(),
        places: vec![shape(4), shape(5), shape(6), Place::Resource(3)],
        notes,
    }
}

#[test]
fn a_finding_has_its_weight_its_kind_its_place_and_its_words() {
    let found = |at: At, kind: FindingKind, weight: Weight| Finding { at, kind, weight, words: "Words.".to_owned() };
    let all = [
        found(At::Model, FindingKind::NoStart, Weight::Stops),
        found(At::Node(NodeId(1)), FindingKind::Unsupported(Unsupported::AdHoc), Weight::Warns),
        found(At::Flow(FlowId(0)), FindingKind::NotValid(Input::Probability), Weight::Stops),
        found(At::Resource(ResourceId(0)), FindingKind::NoTime, Weight::Missing),
    ];
    let told = findings(&prepared(Vec::new()), &all);
    let one = |weight: &str, kind: &str, page: Value, id: Value, resource: Value| json!({"weight": weight, "kind": kind, "page": page, "id": id, "resource": resource, "words": "Words."});
    assert_eq!(
        told,
        [
            one("stops", "no_start", Value::Null, Value::Null, Value::Null),
            one("warns", "unsupported_ad_hoc", json!(2), json!(5), Value::Null),
            one("stops", "not_valid_probability", json!(2), json!(6), Value::Null),
            one("missing", "no_time", Value::Null, Value::Null, json!(3)),
        ]
    );
}

#[test]
fn what_is_left_out_is_told_before_what_the_run_says_and_a_value_names_its_parameter() {
    let at = Place::Shape { page: 2, id: 4 };
    let left_out = |kind: LeftOutKind| LeftOut { at, kind, words: "Left.".to_owned() };
    let prepared = prepared(vec![left_out(LeftOutKind::Flow), left_out(LeftOutKind::Value("FixedCost".to_owned()))]);
    let of_run = [Note { at: At::Process(ProcessId(0)), kind: NoteKind::MoreEnds, words: "More.".to_owned() }];
    assert_eq!(
        notes(&prepared, &of_run),
        [
            json!({"kind": "flow_left_out", "page": 2, "id": 4, "resource": null, "words": "Left."}),
            json!({"kind": "not_read", "page": 2, "id": 4, "resource": null, "words": "Left.", "parameter": "FixedCost"}),
            json!({"kind": "more_ends", "page": null, "id": null, "resource": null, "words": "More."}),
        ]
    );
}

#[test]
fn a_table_of_the_elements_says_where_each_is_drawn_and_an_empty_cell_is_null() {
    let text = |words: &str| Cell::Text(words.to_owned());
    let elements = Table {
        name: TableName::Elements,
        columns: vec![Column::Name, Column::Completed, Column::AverageTime],
        rows: vec![vec![text("S"), Cell::Count(3), Cell::None], vec![text("E"), Cell::Count(0), Cell::Time(1.5)]],
    };
    let resources = Table {
        name: TableName::Resources,
        columns: vec![Column::Name, Column::Utilization, Column::TotalCost],
        rows: vec![vec![text("Clerk"), Cell::Share(0.5), Cell::Money(12.0)]],
    };
    assert_eq!(
        tables(&prepared(Vec::new()), &[elements, resources]),
        [
            json!({
                "name": "Elements",
                "columns": ["Name", "Tokens completed", "Average time", "page", "id"],
                "rows": [["S", 3, null, 2, 4], ["E", 0, 1.5, 2, 5]],
            }),
            json!({"name": "Resources", "columns": ["Name", "Utilization", "Total cost"], "rows": [["Clerk", 0.5, 12.0]]}),
        ]
    );
}

#[test]
fn each_end_of_a_run_has_a_word_of_its_own() {
    let ends = [Ended::Done, Ended::Duration, Ended::Stopped, Ended::Limit(Limit::Tokens), Ended::Limit(Limit::Events), Ended::Limit(Limit::Time)];
    assert_eq!(ends.map(ended_word), ["done", "duration", "stopped", "limit_tokens", "limit_events", "limit_time"]);
}

/// A program tells the kinds apart by these words, so no two are one.
#[test]
fn no_two_kinds_of_a_finding_or_a_note_have_one_word() {
    let inputs = [
        Input::Arrivals,
        Input::Interval,
        Input::Time,
        Input::Probability,
        Input::Needs,
        Input::FixedCost,
        Input::Quantity,
        Input::UnitCost,
        Input::Duration,
        Input::WarmUp,
    ];
    let unsupported = [
        Unsupported::MultipleEvent,
        Unsupported::ComplexGateway,
        Unsupported::StartingGateway,
        Unsupported::SeveralInstances,
        Unsupported::Transaction,
        Unsupported::AdHoc,
        Unsupported::EventSubProcess,
        Unsupported::Conversation,
    ];
    let findings = [
        FindingKind::NoStart,
        FindingKind::AfterEventGateway,
        FindingKind::LinkNotCaught,
        FindingKind::LinkCaughtTwice,
        FindingKind::Probabilities,
        FindingKind::EdgeProbabilities,
        FindingKind::NoArrivals,
        FindingKind::NeverStops,
        FindingKind::LongWarmUp,
        FindingKind::NoTokens,
        FindingKind::NoTime,
        FindingKind::NoResources,
        FindingKind::NeverHappens,
        FindingKind::NoSender,
        FindingKind::TooFew,
        FindingKind::OftenNegative,
        FindingKind::NotReached,
        FindingKind::LoopMarker,
    ];
    let of_run = [
        NoteKind::MoreEnds,
        NoteKind::WaitAtJoin,
        NoteKind::WaitForMessage,
        NoteKind::WaitForResources,
        NoteKind::Inside,
        NoteKind::Limit,
        NoteKind::BeforeWarmUp,
    ];
    let mut words: Vec<&str> = findings.map(finding_word).to_vec();
    words.extend(inputs.map(|input| finding_word(FindingKind::NotValid(input))));
    words.extend(unsupported.map(|what| finding_word(FindingKind::Unsupported(what))));
    words.extend(of_run.map(note_word));
    let all = words.len();
    words.sort_unstable();
    words.dedup();
    assert_eq!(words.len(), all);
}
