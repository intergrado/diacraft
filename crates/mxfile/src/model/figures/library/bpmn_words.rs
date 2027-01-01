//! The words of draw.io's BPMN palette and what each says of a shape, both ways: an open reads them, and a save says again what the shape
//! is now. The words out are plain ones; which row of a shape holds each is the reader's business.

use super::{Test, clauses, value_in};

const EVENT: &[Element] = &[Element::Event];
const TASK: &[Element] = &[Element::Task];
const ACTIVITY: &[Element] = &[Element::Task, Element::SubProcess, Element::CallActivity];
const TRANSACTION: &[Element] = &[Element::Task, Element::SubProcess];
const SUB_PROCESS: &[Element] = &[Element::SubProcess];
const GATEWAY: &[Element] = &[Element::Gateway];
const DATA: &[Element] = &[Element::Data];

/// The table. Of two entries that say the same, the first one's words are written; an entry of more clauses stands before one that says less.
static ENTRIES: &[Entry] = &[
    entry(EVENT, "outline=standard", &[(Field::EventType, "Start")], &[("outline", "standard")]),
    entry(EVENT, "outline=eventInt", &[(Field::EventType, "Start")], &[("outline", "eventInt")]),
    entry(EVENT, "outline=eventNonint", &[(Field::EventType, "Start (Non-Interrupting)")], &[("outline", "eventNonint")]),
    entry(EVENT, "outline=catching", &[(Field::EventType, "Intermediate")], &[("outline", "catching")]),
    entry(EVENT, "outline=boundInt", &[(Field::EventType, "Intermediate")], &[("outline", "boundInt")]),
    entry(EVENT, "outline=boundNonint", &[(Field::EventType, "Intermediate (Non-Interrupting)")], &[("outline", "boundNonint")]),
    entry(EVENT, "outline=throwing", &[(Field::EventType, "Intermediate (Throwing)")], &[("outline", "throwing")]),
    entry(EVENT, "outline=end", &[(Field::EventType, "End")], &[("outline", "end")]),
    entry(EVENT, "symbol=general", &[(Field::Trigger, "None")], &[("symbol", "general")]),
    entry(EVENT, "symbol=terminate2", &[(Field::Trigger, "None")], &[("symbol", "terminate2")]),
    entry(EVENT, "symbol=message", &[(Field::Trigger, "Message")], &[("symbol", "message")]),
    entry(EVENT, "symbol=timer", &[(Field::Trigger, "Timer")], &[("symbol", "timer")]),
    entry(EVENT, "symbol=escalation", &[(Field::Trigger, "Escalation")], &[("symbol", "escalation")]),
    entry(EVENT, "symbol=error", &[(Field::Trigger, "Error")], &[("symbol", "error")]),
    entry(EVENT, "symbol=compensation", &[(Field::Trigger, "Compensation")], &[("symbol", "compensation")]),
    entry(EVENT, "symbol=conditional", &[(Field::Trigger, "Conditional")], &[("symbol", "conditional")]),
    entry(EVENT, "symbol=link", &[(Field::Trigger, "Link")], &[("symbol", "link")]),
    entry(EVENT, "symbol=signal", &[(Field::Trigger, "Signal")], &[("symbol", "signal")]),
    entry(EVENT, "symbol=multiple", &[(Field::Trigger, "Multiple")], &[("symbol", "multiple")]),
    entry(EVENT, "symbol=cancel", &[(Field::Trigger, "Cancel")], &[("symbol", "cancel")]),
    entry(EVENT, "symbol=terminate", &[(Field::Trigger, "Terminate")], &[("symbol", "terminate")]),
    entry(EVENT, "symbol=parallelMultiple", &[(Field::Trigger, "Parallel Multiple")], &[("symbol", "parallelMultiple")]),
    entry(TASK, "taskMarker=abstract", &[(Field::TaskType, "Abstract")], &[("taskMarker", "abstract")]),
    entry(TASK, "taskMarker=service", &[(Field::TaskType, "Service")], &[("taskMarker", "service")]),
    entry(TASK, "taskMarker=send", &[(Field::TaskType, "Send")], &[("taskMarker", "send")]),
    entry(TASK, "taskMarker=receive", &[(Field::TaskType, "Receive")], &[("taskMarker", "receive")]),
    entry(TASK, "taskMarker=user", &[(Field::TaskType, "User")], &[("taskMarker", "user")]),
    entry(TASK, "taskMarker=manual", &[(Field::TaskType, "Manual")], &[("taskMarker", "manual")]),
    entry(TASK, "taskMarker=script", &[(Field::TaskType, "Script")], &[("taskMarker", "script")]),
    entry(TASK, "taskMarker=businessRule", &[(Field::TaskType, "Business Rule")], &[("taskMarker", "businessRule")]),
    entry(TASK, "isLoopSub=1;bpmnShapeType absent", &[(Field::Collapsed, "TRUE")], &[("isLoopSub", "1")]),
    entry(TRANSACTION, "bpmnShapeType=transaction", &[(Field::Transaction, "TRUE")], &[("bpmnShapeType", "transaction"), ("isLoopSub", "1")]),
    written_only(SUB_PROCESS, &[(Field::Transaction, "FALSE")], &[("bpmnShapeType", "subprocess")]),
    entry(
        SUB_PROCESS,
        "bpmnShapeType=subprocess;outline=eventInt|eventNonint",
        &[(Field::EventSubProcess, "TRUE")],
        &[("bpmnShapeType", "subprocess"), ("outline", "eventInt")],
    ),
    entry(ACTIVITY, "isLoopStandard=1", &[(Field::Loop, "Standard")], &[("isLoopStandard", "1")]),
    entry(ACTIVITY, "isLoopMultiParallel=1", &[(Field::Loop, "Parallel MultiInstance")], &[("isLoopMultiParallel", "1")]),
    entry(ACTIVITY, "isLoopMultiSeq=1", &[(Field::Loop, "Sequential MultiInstance")], &[("isLoopMultiSeq", "1")]),
    entry(ACTIVITY, "isLoopComp=1", &[(Field::Compensation, "TRUE")], &[("isLoopComp", "1")]),
    entry(ACTIVITY, "isAdHoc=1", &[(Field::AdHoc, "TRUE")], &[("isAdHoc", "1")]),
    entry(
        GATEWAY,
        "outline=catching;symbol=multiple;gwType absent",
        &[(Field::Gateway, "Exclusive"), (Field::EventBased, "TRUE")],
        &[("outline", "catching"), ("symbol", "multiple")],
    ),
    entry(
        GATEWAY,
        "outline=none;symbol=none;gwType absent",
        &[(Field::Gateway, "Exclusive"), (Field::Marker, "FALSE")],
        &[("outline", "none"), ("symbol", "none")],
    ),
    entry(
        GATEWAY,
        "gwType=exclusive",
        &[(Field::Gateway, "Exclusive"), (Field::Marker, "TRUE")],
        &[("outline", "none"), ("symbol", "none"), ("gwType", "exclusive")],
    ),
    entry(GATEWAY, "gwType=parallel", &[(Field::Gateway, "Parallel")], &[("outline", "none"), ("symbol", "none"), ("gwType", "parallel")]),
    entry(GATEWAY, "gwType=complex", &[(Field::Gateway, "Complex")], &[("outline", "none"), ("symbol", "none"), ("gwType", "complex")]),
    entry(GATEWAY, "outline=end;symbol=general;gwType absent", &[(Field::Gateway, "Inclusive")], &[("outline", "end"), ("symbol", "general")]),
    entry(
        GATEWAY,
        "outline=standard;symbol=multiple;gwType absent",
        &[(Field::Gateway, "Exclusive Event (Instantiate)")],
        &[("outline", "standard"), ("symbol", "multiple")],
    ),
    entry(
        GATEWAY,
        "outline=standard;symbol=star;gwType absent",
        &[(Field::Gateway, "Exclusive Event (Instantiate)")],
        &[("outline", "standard"), ("symbol", "star")],
    ),
    entry(
        GATEWAY,
        "outline=standard;symbol=parallelMultiple;gwType absent",
        &[(Field::Gateway, "Parallel Event (Instantiate)")],
        &[("outline", "standard"), ("symbol", "parallelMultiple")],
    ),
    entry(DATA, "bpmnTransferType=none", &[(Field::DataRole, "None")], &[("bpmnTransferType", "none")]),
    entry(DATA, "bpmnTransferType=input", &[(Field::DataRole, "Input")], &[("bpmnTransferType", "input")]),
    entry(DATA, "bpmnTransferType=output", &[(Field::DataRole, "Output")], &[("bpmnTransferType", "output")]),
    entry(DATA, "isCollection=1", &[(Field::Collection, "TRUE")], &[("isCollection", "1")]),
];

/// The groups, in the order a save writes their keys again.
static GROUPS: &[Group] = &[
    Group { on: EVENT, fields: &[Field::EventType], keys: &["outline"] },
    Group { on: EVENT, fields: &[Field::Trigger], keys: &["symbol"] },
    Group { on: TASK, fields: &[Field::TaskType], keys: &["taskMarker"] },
    Group { on: TASK, fields: &[Field::Collapsed], keys: &["isLoopSub"] },
    Group { on: TASK, fields: &[Field::Transaction], keys: &["bpmnShapeType"] },
    Group { on: SUB_PROCESS, fields: &[Field::Transaction], keys: &["bpmnShapeType", "isLoopSub"] },
    Group { on: SUB_PROCESS, fields: &[Field::EventSubProcess], keys: &["outline", "symbol"] },
    Group { on: ACTIVITY, fields: &[Field::Loop], keys: &["isLoopStandard", "isLoopMultiParallel", "isLoopMultiSeq"] },
    Group { on: ACTIVITY, fields: &[Field::Compensation], keys: &["isLoopComp"] },
    Group { on: ACTIVITY, fields: &[Field::AdHoc], keys: &["isAdHoc"] },
    Group { on: GATEWAY, fields: &[Field::Gateway, Field::EventBased, Field::Marker], keys: &["gwType", "outline", "symbol"] },
    Group { on: DATA, fields: &[Field::DataRole], keys: &["bpmnTransferType"] },
    Group { on: DATA, fields: &[Field::Collection], keys: &["isCollection"] },
];

/// Words of the style and what they say. `when` is the condition of the entry, as the key table writes one (`clauses`), none for an entry that only a save uses.
struct Entry {
    on: &'static [Element],
    when: Option<&'static str>,
    says: &'static [(Field, &'static str)],
    writes: &'static [(&'static str, &'static str)],
}

/// What a BPMN shape of draw.io's is, as the words of its style are read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Element {
    Event,
    /// A task, which may be made a collapsed sub-process.
    Task,
    SubProcess,
    CallActivity,
    /// The gateway of `gateway2`: the older form chooses its master by its `symbol` and says no kind.
    Gateway,
    Data,
}

/// A thing of a BPMN shape that words of its style say. A truth value is said as `TRUE` or `FALSE`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    EventType,
    Trigger,
    TaskType,
    Gateway,
    /// Whether an exclusive gateway waits for an event.
    EventBased,
    /// Whether an exclusive gateway draws its cross.
    Marker,
    Loop,
    /// Whether a task is a collapsed sub-process.
    Collapsed,
    Transaction,
    /// Whether a sub-process is one that an event starts.
    EventSubProcess,
    AdHoc,
    Compensation,
    DataRole,
    Collection,
}

/// The fields that one set of style keys says together, and the keys.
struct Group {
    on: &'static [Element],
    fields: &'static [Field],
    keys: &'static [&'static str],
}

impl Entry {
    /// Whether the words of `kept` meet the entry's condition. An entry that only a save uses is met by none.
    fn holds(&self, kept: &str) -> bool {
        let Some(all) = self.when.and_then(clauses) else { return false };
        all.into_iter().all(|(name, test)| {
            let value = value_in(kept, name).unwrap_or("");
            // A `none` stands for no value where the clause asks that there is none.
            (test == Test::Absent && value == "none") || test.meets(value)
        })
    }
}

/// What the BPMN shape of the name `shape` is, drawn as the master `master`; `None` for a shape of another library, and for a gateway of the older form.
pub fn element_of(shape: &str, master: &str) -> Option<Element> {
    let element = match (shape.strip_prefix("mxgraph.bpmn.")?, master) {
        ("event" | "shape", "bpmn.start-event" | "bpmn.intermediate-event" | "bpmn.end-event") => Element::Event,
        ("task" | "task2", "bpmn.task") => Element::Task,
        ("task" | "task2", "bpmn.sub-process") => Element::SubProcess,
        ("task" | "task2", "bpmn.call-activity") => Element::CallActivity,
        ("gateway2", "bpmn.gateway") => Element::Gateway,
        ("data" | "data2", "bpmn.data-object") => Element::Data,
        _ => return None,
    };
    Some(element)
}

/// What the words of `kept`, `key=value` pairs joined by `;` as a shape keeps them, say of the `element`: each field once, in the table's order. A word that is in no entry says nothing.
pub fn said(element: Element, kept: &str) -> Vec<(Field, &'static str)> {
    let mut out: Vec<(Field, &'static str)> = Vec::new();
    for entry in ENTRIES.iter().filter(|entry| entry.on.contains(&element) && entry.holds(kept)) {
        for &(field, word) in entry.says {
            if !out.iter().any(|(said, _)| *said == field) {
                out.push((field, word));
            }
        }
    }
    out
}

/// Makes `written`, the style keys a save writes of the shape, say what the shape is now. `now` gives each field's value and whether the shape holds it as its own (and not its
/// master's). The file's words of `kept` stay while the shape says what they say; a kind chosen in DiaCraft writes the words of its first entry, and a kind with no word writes
/// none.
pub fn say_now(element: Element, written: &mut Vec<(&'static str, String)>, kept: &str, now: impl Fn(Field) -> Option<(String, bool)>) {
    let file = said(element, kept);
    for group in GROUPS.iter().filter(|group| group.on.contains(&element)) {
        let held: Vec<(Field, String, bool)> = group.fields.iter().filter_map(|&field| now(field).map(|(value, own)| (field, value, own))).collect();
        if !held.iter().any(|(_, _, own)| *own) {
            continue;
        }
        let says = |field: Field, word: &str| held.iter().any(|(of, value, _)| *of == field && same(field, value, word));
        let of_file: Vec<(Field, &str)> = file.iter().filter(|(field, _)| group.fields.contains(field)).copied().collect();
        // A flag that is off and that the file never said has nothing to say, and takes no word away.
        let off = of_file.is_empty() && held.iter().all(|(_, value, _)| value == "FALSE");
        let still_said = !of_file.is_empty() && of_file.iter().all(|&(field, word)| says(field, word));
        let owns_unsaid = held.iter().any(|(field, _, own)| *own && !of_file.iter().any(|(said, _)| said == field));
        if off || (still_said && !owns_unsaid) {
            continue;
        }
        written.retain(|(key, _)| !group.keys.contains(key));
        let found = ENTRIES
            .iter()
            .find(|entry| entry.on.contains(&element) && entry.says.iter().all(|&(field, word)| group.fields.contains(&field) && says(field, word)));
        for &(key, word) in found.map_or(&[][..], |entry| entry.writes) {
            written.retain(|(held, _)| *held != key);
            written.push((key, word.to_owned()));
        }
    }
    if element == Element::SubProcess
        && let Some((value, true)) = now(Field::Collapsed)
        && same(Field::Collapsed, &value, "FALSE")
    {
        written.retain(|(key, _)| !matches!(*key, "bpmnShapeType" | "isLoopSub" | "taskMarker"));
        if let Some((kind, _)) = now(Field::TaskType)
            && let Some(marker) = task_marker(&kind)
        {
            written.push(("taskMarker", marker.to_owned()));
        }
    }
}

/// Whether `a` and `b` are the same value of `field`: letter case does not count, and a task of no type is `None` and `Abstract`.
pub fn same(field: Field, a: &str, b: &str) -> bool {
    let plain = |word: &str| word.eq_ignore_ascii_case("None") || word.eq_ignore_ascii_case("Abstract");
    a.trim().eq_ignore_ascii_case(b) || (field == Field::TaskType && plain(a.trim()) && plain(b))
}

/// The style word of the task whose type is `kind`.
fn task_marker(kind: &str) -> Option<&'static str> {
    ENTRIES.iter().find_map(|entry| {
        if !entry.on.contains(&Element::Task) || entry.says.len() != 1 {
            return None;
        }
        let (field, word) = entry.says.first().copied()?;
        if field != Field::TaskType || !same(field, kind, word) {
            return None;
        }
        entry.writes.first().map(|(_, marker)| *marker)
    })
}

const fn entry(
    on: &'static [Element],
    when: &'static str,
    says: &'static [(Field, &'static str)],
    writes: &'static [(&'static str, &'static str)],
) -> Entry {
    Entry { on, when: Some(when), says, writes }
}

/// An entry that only a save uses: the words that stand for a kind which nothing in a style need say.
const fn written_only(on: &'static [Element], says: &'static [(Field, &'static str)], writes: &'static [(&'static str, &'static str)]) -> Entry {
    Entry { on, when: None, says, writes }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/mxfile/src/model/figures/library/bpmn_words/tests.rs"]
mod tests;
