//! What a program is told of a check and of a run: each finding, note and table with a stable word for its kind beside the words a person reads.

use diacraft_sim::{Cell, Ended, Finding, FindingKind, Input, Limit, NodeId, Note, NoteKind, Place as At, Table, TableName, Unsupported, Weight};
use serde_json::{Map, Value, json};

use super::left_out::{LeftOut, LeftOutKind};
use super::places::Place;
use super::prepare::Prepared;

/// The findings of a check, in their order.
pub(crate) fn findings(prepared: &Prepared, findings: &[Finding]) -> Vec<Value> {
    let told = |finding: &Finding| {
        let mut out = told(finding_word(finding.kind), prepared.place(finding.at), &finding.words);
        out.insert("weight".to_owned(), json!(weight_word(finding.weight)));
        Value::Object(out)
    };
    findings.iter().map(told).collect()
}

/// What a run goes on without, and after it what there is to say of the run itself.
pub(crate) fn notes(prepared: &Prepared, of_run: &[Note]) -> Vec<Value> {
    let left_out = |LeftOut { at, kind, words }: &LeftOut| {
        let (word, parameter) = match kind {
            LeftOutKind::Flow => ("flow_left_out", None),
            LeftOutKind::Value(parameter) => ("not_read", Some(parameter)),
        };
        let mut out = told(word, Some(*at), words);
        if let Some(parameter) = parameter {
            out.insert("parameter".to_owned(), json!(parameter));
        }
        Value::Object(out)
    };
    let of_run = of_run.iter().map(|note| Value::Object(told(note_word(note.kind), prepared.place(note.at), &note.words)));
    prepared.notes.iter().map(left_out).chain(of_run).collect()
}

/// A note of a file that was made of the results: it is about no shape.
pub(crate) fn of_file(kind: &str, words: &str) -> Value {
    Value::Object(told(kind, None, words))
}

/// The tables of a run. A row of the elements ends with the page and the shape of its element, for two rows may have one name.
pub(crate) fn tables(prepared: &Prepared, tables: &[Table]) -> Vec<Value> {
    let told = |table: &Table| {
        let is_of_elements = table.name == TableName::Elements;
        let mut columns: Vec<&str> = table.columns.iter().map(|column| column.words()).collect();
        if is_of_elements {
            columns.extend(["page", "id"]);
        }
        let row = |(at, cells): (usize, &Vec<Cell>)| {
            let mut row: Vec<Value> = cells.iter().map(cell).collect();
            if is_of_elements {
                let node = u32::try_from(at).ok().and_then(|at| prepared.place(At::Node(NodeId(at))));
                let (page, id) = if let Some(Place::Shape { page, id }) = node { (Some(page), Some(id)) } else { (None, None) };
                row.extend([json!(page), json!(id)]);
            }
            Value::Array(row)
        };
        let rows: Vec<Value> = table.rows.iter().enumerate().map(row).collect();
        json!({ "name": table.name.words(), "columns": columns, "rows": rows })
    };
    tables.iter().map(told).collect()
}

/// How a run ended.
pub(crate) fn ended_word(ended: Ended) -> &'static str {
    match ended {
        Ended::Done => "done",
        Ended::Duration => "duration",
        Ended::Stopped => "stopped",
        Ended::Limit(Limit::Tokens) => "limit_tokens",
        Ended::Limit(Limit::Events) => "limit_events",
        Ended::Limit(Limit::Time) => "limit_time",
    }
}

/// What every finding and note says: what it is, where it is drawn and its words.
fn told(kind: &str, at: Option<Place>, words: &str) -> Map<String, Value> {
    let (page, id, resource) = match at {
        Some(Place::Shape { page, id }) => (Some(page), Some(id), None),
        Some(Place::Resource(number)) => (None, None, Some(number)),
        None => (None, None, None),
    };
    let entries = [("kind", json!(kind)), ("page", json!(page)), ("id", json!(id)), ("resource", json!(resource)), ("words", json!(words))];
    entries.into_iter().map(|(key, value)| (key.to_owned(), value)).collect()
}

/// A cell as a value. An empty one is null, which is not 0.
fn cell(cell: &Cell) -> Value {
    match cell {
        Cell::Text(text) => json!(text),
        Cell::Count(count) => json!(count),
        Cell::Time(number) | Cell::Money(number) | Cell::Share(number) => json!(number),
        Cell::None => Value::Null,
    }
}

fn weight_word(weight: Weight) -> &'static str {
    match weight {
        Weight::Stops => "stops",
        Weight::Missing => "missing",
        Weight::Warns => "warns",
    }
}

fn finding_word(kind: FindingKind) -> &'static str {
    match kind {
        FindingKind::NoStart => "no_start",
        FindingKind::Unsupported(what) => unsupported_word(what),
        FindingKind::AfterEventGateway => "after_event_gateway",
        FindingKind::LinkNotCaught => "link_not_caught",
        FindingKind::LinkCaughtTwice => "link_caught_twice",
        FindingKind::Probabilities => "probabilities",
        FindingKind::EdgeProbabilities => "edge_probabilities",
        FindingKind::NotValid(input) => not_valid_word(input),
        FindingKind::NoArrivals => "no_arrivals",
        FindingKind::NeverStops => "never_stops",
        FindingKind::LongWarmUp => "long_warm_up",
        FindingKind::NoTokens => "no_tokens",
        FindingKind::NoTime => "no_time",
        FindingKind::NoResources => "no_resources",
        FindingKind::NeverHappens => "never_happens",
        FindingKind::NoSender => "no_sender",
        FindingKind::TooFew => "too_few",
        FindingKind::OftenNegative => "often_negative",
        FindingKind::NotReached => "not_reached",
        FindingKind::LoopMarker => "loop_marker",
    }
}

fn unsupported_word(what: Unsupported) -> &'static str {
    match what {
        Unsupported::MultipleEvent => "unsupported_multiple_event",
        Unsupported::ComplexGateway => "unsupported_complex_gateway",
        Unsupported::StartingGateway => "unsupported_starting_gateway",
        Unsupported::SeveralInstances => "unsupported_several_instances",
        Unsupported::Transaction => "unsupported_transaction",
        Unsupported::AdHoc => "unsupported_ad_hoc",
        Unsupported::EventSubProcess => "unsupported_event_sub_process",
        Unsupported::Conversation => "unsupported_conversation",
    }
}

fn not_valid_word(input: Input) -> &'static str {
    match input {
        Input::Arrivals => "not_valid_arrivals",
        Input::Interval => "not_valid_interval",
        Input::Time => "not_valid_time",
        Input::Probability => "not_valid_probability",
        Input::Needs => "not_valid_needs",
        Input::FixedCost => "not_valid_fixed_cost",
        Input::Quantity => "not_valid_quantity",
        Input::UnitCost => "not_valid_unit_cost",
        Input::Duration => "not_valid_duration",
        Input::WarmUp => "not_valid_warm_up",
    }
}

fn note_word(kind: NoteKind) -> &'static str {
    match kind {
        NoteKind::MoreEnds => "more_ends",
        NoteKind::WaitAtJoin => "wait_at_join",
        NoteKind::WaitForMessage => "wait_for_message",
        NoteKind::WaitForResources => "wait_for_resources",
        NoteKind::Inside => "inside",
        NoteKind::Limit => "limit",
        NoteKind::BeforeWarmUp => "before_warm_up",
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/simulation/answer/tests.rs"]
mod tests;
