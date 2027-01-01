//! The words the rules of a BPMN drawing are written with (section B): each function gives the text of an expression.
//!
//! A **condition** says something of the shape the expression is worked out on, a **set** is the shapes it finds from that shape, and a **number** counts. [`filtered`] keeps the shapes of a set
//! that a condition is true of, and [`some`], [`none`] and [`count`] make a condition or a number of a set.
//!
//! **A kind is read from the Shape Data row that holds it, without regard to letter case, and never from the tick of a menu item**. **A condition that names a row the shape lacks is not
//! true as a whole**, whatever stands before the row. So what is asked of shapes that have different rows is asked in sets of their own, and those are joined: [`some`] of each, in one
//! [`either`]. `AND` and `OR` work out all that they are given and `IF` does not, so what costs the most stands behind an `IF`.

pub use crate::validate::rule_sets::{on_its_page, on_page};

use crate::validate::rule_sets::quoted;

/// The category of an expanded sub-process.
const EXPANDED: &str = "Expanded Sub-Process";

/// The Shape Data rows that hold a kind.
const EVENT_TYPE: &str = "BpmnEventType";
const TRIGGER: &str = "BpmnTriggerOrResult";
const GATEWAY_TYPE: &str = "BpmnGatewayType";
const EXCLUSIVE_TYPE: &str = "BpmnExclusiveType";
const MARKER_VISIBLE: &str = "BpmnMarkerVisible";
const FLOW_TYPE: &str = "BpmnConnectingObjectType";
const CONDITION_TYPE: &str = "BpmnConditionType";
const TASK_TYPE: &str = "BpmnTaskType";
const BOUNDARY_TYPE: &str = "BpmnBoundaryType";

/// The marks that stand in the inner text of a set for a number of the shape the whole expression is worked out on, until [`written_with`] writes it in.
const DEPTH_MARK: &str = "#DEPTH#";
const POOL_MARK: &str = "#POOL#";

/// The kinds of flow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    Sequence,
    Message,
    Association,
}

/// The types of gateway.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gateway {
    /// Exclusive by data, its X not shown.
    ExclusiveData,
    /// Exclusive by data, its X shown.
    ExclusiveDataWithMarker,
    ExclusiveEvent,
    ExclusiveInstantiate,
    ParallelInstantiate,
    /// Any of the three before.
    EventBased,
    Inclusive,
    Parallel,
    Complex,
}

// ---- what expressions are made of -------------------------------------------------------------------------------------------------------

/// All of the conditions.
#[must_use]
pub fn all(conditions: &[String]) -> String {
    format!("AND({})", conditions.join(","))
}

/// One of the conditions at least.
#[must_use]
pub fn either(conditions: &[String]) -> String {
    format!("OR({})", conditions.join(","))
}

/// `then` where `first` holds, and false elsewhere: `then` is worked out only there.
#[must_use]
pub fn where_it_holds(first: &str, then: &str) -> String {
    format!("IF({first},{then},FALSE)")
}

/// The shapes of `set` that the condition `inner` is true of, `inner` being worked out on each of them. It may be at most 4,096 bytes long.
#[must_use]
pub fn filtered(set: &str, inner: &str) -> String {
    format!("FILTERSET({set},{})", quoted(inner))
}

/// How many shapes `set` holds.
#[must_use]
pub fn count(set: &str) -> String {
    format!("AGGCOUNT({set})")
}

/// `set` holds a shape.
#[must_use]
pub fn some(set: &str) -> String {
    format!("{}>0", count(set))
}

/// `set` holds no shape.
#[must_use]
pub fn none(set: &str) -> String {
    format!("{}=0", count(set))
}

// ---- category and kind ------------------------------------------------------------------------------------------------------------------

/// The shape has the category.
#[must_use]
pub fn is_a(category: &str) -> String {
    format!("HASCATEGORY({})", quoted(category))
}

/// The shape is an expanded sub-process.
#[must_use]
pub fn expanded() -> String {
    is_a(EXPANDED)
}

/// The shape is an activity: a task, a collapsed or an expanded sub-process.
#[must_use]
pub fn activity() -> String {
    either(&[is_a("Task"), is_a("Collapsed Sub-Process"), expanded()])
}

/// The Shape Data row `row` holds `word`, in any letter case.
#[must_use]
pub fn row_is(row: &str, word: &str) -> String {
    format!("STRSAME(Prop.{row},{},TRUE)", quoted(word))
}

/// The shape has the Shape Data row `row`, and it holds none of `words`.
#[must_use]
pub fn row_is_other(row: &str, words: &[&str]) -> String {
    let held: Vec<String> = words.iter().map(|word| row_is(row, word)).collect();
    format!("IF(ISERROR(Prop.{row}),FALSE,NOT({}))", either(&held))
}

/// The Shape Data row `row`, one that says yes or no, says yes. `NOT` of it is true only of a shape that has the row.
#[must_use]
pub fn row_on(row: &str) -> String {
    format!("Prop.{row}")
}

/// A start event, interrupting or not.
#[must_use]
pub fn start() -> String {
    either(&[start_interrupting(), start_non_interrupting()])
}

/// A start event of the interrupting kind.
#[must_use]
pub fn start_interrupting() -> String {
    row_is(EVENT_TYPE, "Start")
}

/// A start event of the non-interrupting kind.
#[must_use]
pub fn start_non_interrupting() -> String {
    row_is(EVENT_TYPE, "Start (Non-Interrupting)")
}

/// A catching intermediate event, which is interrupting.
#[must_use]
pub fn catching() -> String {
    row_is(EVENT_TYPE, "Intermediate")
}

/// An intermediate event of the non-interrupting kind.
#[must_use]
pub fn intermediate_non_interrupting() -> String {
    row_is(EVENT_TYPE, "Intermediate (Non-Interrupting)")
}

/// A throwing intermediate event.
#[must_use]
pub fn throwing() -> String {
    row_is(EVENT_TYPE, "Intermediate (Throwing)")
}

/// An end event.
#[must_use]
pub fn end() -> String {
    row_is(EVENT_TYPE, "End")
}

/// The event's trigger or result is `word`.
#[must_use]
pub fn trigger(word: &str) -> String {
    row_is(TRIGGER, word)
}

/// The shape has a trigger or result, and it is none of `words`.
#[must_use]
pub fn other_trigger(words: &[&str]) -> String {
    row_is_other(TRIGGER, words)
}

/// A gateway of the type `kind`.
#[must_use]
pub fn gateway(kind: Gateway) -> String {
    let typed = |word: &str| row_is(GATEWAY_TYPE, word);
    let exclusive = |by: &str| vec![typed("Exclusive"), row_is(EXCLUSIVE_TYPE, by)];
    match kind {
        Gateway::ExclusiveData => all(&[exclusive("Data"), vec![format!("NOT({})", row_on(MARKER_VISIBLE))]].concat()),
        Gateway::ExclusiveDataWithMarker => all(&[exclusive("Data"), vec![row_on(MARKER_VISIBLE)]].concat()),
        Gateway::ExclusiveEvent => all(&exclusive("Event")),
        Gateway::ExclusiveInstantiate => typed("Exclusive Event (Instantiate)"),
        Gateway::ParallelInstantiate => typed("Parallel Event (Instantiate)"),
        Gateway::EventBased => either(&[Gateway::ExclusiveEvent, Gateway::ExclusiveInstantiate, Gateway::ParallelInstantiate].map(gateway)),
        Gateway::Inclusive => typed("Inclusive"),
        Gateway::Parallel => typed("Parallel"),
        Gateway::Complex => typed("Complex"),
    }
}

/// A task of the type `word`. A sub-process keeps the word of a task type and is none.
#[must_use]
pub fn task(word: &str) -> String {
    all(&[is_a("Task"), row_is(TASK_TYPE, word)])
}

/// The activity's boundary is `word`. An expanded or collapsed sub-process whose boundary is Event is an event sub-process.
#[must_use]
pub fn boundary(word: &str) -> String {
    row_is(BOUNDARY_TYPE, word)
}

/// A flow of the kind `kind`.
#[must_use]
pub fn flow(kind: Flow) -> String {
    let word = match kind {
        Flow::Sequence => "Sequence Flow",
        Flow::Message => "Message Flow",
        Flow::Association => "Association",
    };
    row_is(FLOW_TYPE, word)
}

/// A sequence flow that is conditional.
#[must_use]
pub fn conditional() -> String {
    all(&[flow(Flow::Sequence), row_is(CONDITION_TYPE, "Expression")])
}

// ---- what is glued ----------------------------------------------------------------------------------------------------------------------

/// The flows of the kind `kind` whose end is glued to the shape.
#[must_use]
pub fn flows_in(kind: Flow) -> String {
    filtered("GLUEDSHAPES(1)", &flow(kind))
}

/// The flows of the kind `kind` whose begin is glued to the shape.
#[must_use]
pub fn flows_out(kind: Flow) -> String {
    filtered("GLUEDSHAPES(2)", &flow(kind))
}

/// The flows of the kind `kind` glued to the shape by either end, each once.
#[must_use]
pub fn flows(kind: Flow) -> String {
    filtered("GLUEDSHAPES(0)", &flow(kind))
}

/// The conditional sequence flows whose begin is glued to the shape.
#[must_use]
pub fn conditional_out() -> String {
    filtered("GLUEDSHAPES(2)", &conditional())
}

/// The shapes at the begin of the flow.
#[must_use]
pub fn begin_shapes() -> String {
    "GLUEDSHAPES(4)".to_owned()
}

/// The shapes at the end of the flow.
#[must_use]
pub fn end_shapes() -> String {
    "GLUEDSHAPES(5)".to_owned()
}

/// The shapes at either end of the flow, each once.
#[must_use]
pub fn both_ends() -> String {
    "GLUEDSHAPES(3)".to_owned()
}

/// The flow has a source and a target: exactly one shape at its begin and exactly one at its end.
#[must_use]
pub fn has_source_and_target() -> String {
    all(&[begin_shapes(), end_shapes()].map(|shapes| format!("{}=1", count(&shapes))))
}

/// The shapes at the begin of the connectors whose end is glued to the shape.
#[must_use]
pub fn connected_in() -> String {
    "CONNECTEDSHAPES(1)".to_owned()
}

/// The shapes at the end of the connectors whose begin is glued to the shape.
#[must_use]
pub fn connected_out() -> String {
    "CONNECTEDSHAPES(2)".to_owned()
}

/// The two-dimensional shapes that the shape, no flow, is glued to with no connector between.
#[must_use]
pub fn glued_to() -> String {
    "GLUEDSHAPES(5)".to_owned()
}

/// The two-dimensional shapes glued to the shape, no flow, with no connector between.
#[must_use]
pub fn glued_by() -> String {
    "GLUEDSHAPES(4)".to_owned()
}

// ---- containers -------------------------------------------------------------------------------------------------------------------------

/// The containers that `inner` is true of and on whose edge the shape is.
#[must_use]
pub fn on_edge_of(inner: &str) -> String {
    filtered("ONBOUNDARYOF()", inner)
}

/// The event is attached to an activity: it is on the edge of an expanded sub-process, or glued to a task or a collapsed sub-process.
#[must_use]
pub fn attached() -> String {
    attached_by(&either(&[is_a("Task"), is_a("Collapsed Sub-Process")]))
}

/// The second meaning of attached: the event is on the edge of an expanded sub-process, or glued to one.
#[must_use]
pub fn attached_to_expanded() -> String {
    attached_by(&expanded())
}

/// The shape is on the edge of an expanded sub-process, or glued to a shape that `glued` is true of.
fn attached_by(glued: &str) -> String {
    either(&[some(&on_edge_of(&expanded())), some(&filtered(&glued_to(), glued))])
}

/// The containers that `inner` is true of among those that hold the shape, and those that hold them. A shape on a container's edge is held by it.
#[must_use]
pub fn parents(inner: &str) -> String {
    filtered("PARENTCONTAINERS()", inner)
}

/// How many expanded sub-processes the shape is in. At the top level it is 0.
#[must_use]
pub fn depth() -> String {
    count(&parents(&expanded()))
}

/// The shapes that `inner` is true of among all that the container holds, nested ones too.
#[must_use]
pub fn members(inner: &str) -> String {
    filtered("CONTAINERMEMBERS()", inner)
}

/// The shape is in a pool: a list of lanes or of phases is among its containers.
#[must_use]
pub fn in_pool() -> String {
    some(&parents(&is_a("CFF List")))
}

/// A start or an end event is used where the shape is.
///
/// At the top level that is one at the page's top level. Inside one to three expanded sub-processes it is one as deep as the shape, anywhere in one of those round the shape, and so in a sibling
/// of the one the shape is in too. Deeper it is false.
#[must_use]
pub fn used_in_scope() -> String {
    let event = either(&[start(), end()]);
    let as_deep_as = |level: u32| where_it_holds(&event, &format!("{}={level}", depth()));
    let round = |level: u32| some(&parents(&where_it_holds(&expanded(), &some(&members(&as_deep_as(level))))));
    let deeper = (1..=3).rev().fold("FALSE".to_owned(), |rest, level| format!("IF({}={level},{},{rest})", depth(), round(level)));
    format!("IF({}=0,{},{deeper})", depth(), some(&on_its_page(&as_deep_as(0))))
}

// ---- what gateways and activities are asked ---------------------------------------------------------------------------------------------

/// The two-dimensional shapes that the shape, no flow, is glued to or that are glued to it, with no connector between, each once.
#[must_use]
pub fn glued_with() -> String {
    "GLUEDSHAPES(3)".to_owned()
}

/// The activity is for compensation. `NOT` of it is true only of a shape that has the row.
#[must_use]
pub fn for_compensation() -> String {
    row_on("BpmnIsForCompensation")
}

/// The activity is ad hoc.
#[must_use]
pub fn ad_hoc() -> String {
    row_on("BpmnAdHoc")
}

/// `then` where `first` holds, and true elsewhere: a rule asks nothing of the other shapes. `then` is worked out only there.
#[must_use]
pub fn asked_where(first: &str, then: &str) -> String {
    format!("IF({first},{then},TRUE)")
}

/// `flows` holds a flow, or no start or end event is used where the shape is, which is looked for only where there is no flow.
#[must_use]
pub fn needed_where_events_are_used(flows: &str) -> String {
    asked_where(&none(flows), &format!("NOT({})", used_in_scope()))
}

// ---- what intermediate events are asked -------------------------------------------------------------------------------------------------

/// The shape is a transaction. Its transaction row alone says it, whatever its boundary is.
#[must_use]
pub fn transaction() -> String {
    row_on("BpmnIsATransaction")
}

/// The event is on the edge of a transaction, or glued to one.
#[must_use]
pub fn attached_to_transaction() -> String {
    either(&[on_edge_of(&transaction()), filtered(&glued_to(), &transaction())].map(|found| some(&found)))
}

// ---- what start and end events are asked ------------------------------------------------------------------------------------------------

/// The shape is an event sub-process that is expanded: its boundary is Event.
#[must_use]
pub fn event_sub_process() -> String {
    all(&[expanded(), boundary("Event")])
}

// ---- what flows, data and messages are asked --------------------------------------------------------------------------------------------

/// One and the same shape is at the begin and at the end of the flow. [`both_ends`] counts it once.
#[must_use]
pub fn one_shape_at_both_ends() -> String {
    format!("{}<{}+{}", count(&both_ends()), count(&begin_shapes()), count(&end_shapes()))
}

/// How many expanded sub-processes the shape is in without being on their edge.
#[must_use]
pub fn depth_less_edges() -> String {
    format!("{}-{}", depth(), count(&on_edge_of(&expanded())))
}

/// The shape is a data object or a data store.
#[must_use]
pub fn data() -> String {
    either(&[is_a("Data Object"), is_a("Data Store")])
}

/// The connectors of every kind glued to the shape by either end, and those on whose own connection point the shape is glued, each once.
#[must_use]
pub fn all_glued() -> String {
    "GLUEDSHAPES(0)".to_owned()
}

// ---- what DiaCraft's own rules ask --------------------------------------------------------------------------------------------------------

/// The shape's text as it is shown, fields included, is not the empty text.
#[must_use]
pub fn has_text() -> String {
    "NOT(STRSAME(SHAPETEXT(TheText),\"\"))".to_owned()
}

/// The expanded sub-process that the shape is directly in is an event sub-process. That one is in one expanded sub-process fewer than the shape is.
#[must_use]
pub fn directly_in_event_sub_process() -> String {
    let innermost = all(&[expanded(), boundary("Event"), format!("{}={DEPTH_MARK}", depth())]);
    some(&written_with(&parents(&innermost), &[(DEPTH_MARK, &format!("{}-1", depth()))]))
}

/// An association of the event leads to an activity for compensation in the event's process.
///
/// A connector glued to two shapes is a member of every container that holds both. So the two are in one process where the association and the activity are as deep as the event
/// and in a pool exactly when it is. An expanded sub-process on whose edge the event sits does not count for it: the event is in the process of that sub-process.
#[must_use]
pub fn linked_for_compensation() -> String {
    let in_process = [format!("{}={DEPTH_MARK}", depth()), format!("{}={POOL_MARK}", pool_flag())];
    let partner = [vec![activity(), for_compensation()], in_process.to_vec()].concat();
    let link = [in_process.to_vec(), vec![some(&filtered(&both_ends(), &all(&partner)))]].concat();
    let depth_of_event = format!("{}-{}", depth(), count(&on_edge_of(&expanded())));
    let links = filtered(&flows(Flow::Association), &all(&link));
    some(&written_with(&links, &[(DEPTH_MARK, &depth_of_event), (POOL_MARK, &pool_flag())]))
}

/// 1 where the shape is in a pool, and 0 elsewhere.
fn pool_flag() -> String {
    format!("IF({},1,0)", in_pool())
}

/// The expression `text` with each mark of a quoted text of its own written out as the number that `value` gives where `text` is worked out. The marks stand in quoted texts alone: a text is
/// closed, the number is joined to it and the text opened again.
fn written_with(text: &str, numbers: &[(&str, &str)]) -> String {
    numbers.iter().fold(text.to_owned(), |text, (mark, value)| text.replace(mark, &format!("\"&({value})&\"")))
}
