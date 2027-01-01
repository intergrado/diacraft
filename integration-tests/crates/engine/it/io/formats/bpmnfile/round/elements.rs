//! What a drawing says of its events, activities, gateways, data, messages, annotations and groups.

use serde_json::Value;

use super::cells;
use super::exception::LEADER;
use super::on_page::{OnPage, list};
use super::reading::Reading;
use super::thing::Thing;
use crate::io::formats::bpmnfile::write::elements::id_at;

/// What `bpmn.graph` tells of an element that is no part of its kind, or is said in a fact of its own.
const BESIDE_THE_KIND: [&str; 13] = [
    "shape",
    "kind",
    "name",
    "pool",
    "lane",
    "scope",
    "attached_to",
    "subprocess",
    "subprocess_state",
    "boundary",
    "transaction",
    "member",
    "odd_words",
];

/// The tie of an annotation to what its leader points at.
const TARGET: &str = "DEPENDSON(6,";

/// Tells the elements of the page `on`, and the leader of each annotation that has one.
pub(super) fn tell(reading: &mut Reading<'_>, on: &OnPage) {
    let flows: Vec<u32> = list(&on.graph["flows"]).iter().map(|flow| id_at(flow, "shape")).collect();
    for element in list(&on.graph["elements"]) {
        let kind = element["kind"].as_str().unwrap();
        // Pools and lanes are told with their structure.
        if !["pool", "lane"].contains(&kind) {
            tell_element(reading, on, &flows, element, kind);
        }
    }
}

fn tell_element(reading: &mut Reading<'_>, on: &OnPage, flows: &[u32], element: &Value, kind: &str) {
    let (shape, name) = (id_at(element, "shape"), element["name"].as_str().unwrap());
    let held = cells::shape(reading.d.doc(), on.id, shape);
    let (sheet, shown) = (&held.sheet, cells::shown(held, name));
    let (text, state) = if kind == "data_object" { with_state(&shown) } else { (shown.as_str(), None) };
    let state = state.map(str::to_owned).or_else(|| cells::data(sheet, "BpmnState")).unwrap_or_default();
    let flow = cells::named(&cells::formula(sheet, "PinX"), "").into_iter().find(|named| flows.contains(named));
    let leads_to = cells::named(&cells::formula(sheet, "Relationships"), TARGET).first().copied();
    let (object, triggers) = (cells::user(sheet, "bpmn_object_id"), cells::user(sheet, "bpmn_triggers").unwrap_or_default());

    let mut thing = reading.thing(on, shape, (kind, text), &["", text, shown.as_str()]);
    thing.say("kind", kind_words(element, kind));
    thing.say("text", text);
    if kind == "data_object" {
        thing.say("state", state);
    }
    thing.say("triggers", triggers);
    let of = |key: &str| element[key].as_u64().map(|shape| u32::try_from(shape).unwrap());
    thing.say("pool", of("pool").map_or("", |frame| on.pool(frame)));
    for fact in ["scope", "attached_to"] {
        thing.say(fact, of(fact).map_or("", |shape| on.id_of(shape)));
    }
    // One lane without a heading is none to a reader.
    let lane = of("lane").filter(|lane| of("pool").is_none_or(|frame| on.lanes(frame).contains(lane)));
    thing.say("lane", lane.map_or("", |lane| on.id_of(lane)));
    thing.say("sub-process", of("subprocess").map(|page| reading.diagram(page)).unwrap_or_default());
    thing.say("sub-process state", element["subprocess_state"].as_str().unwrap_or_default());
    if let Some(flow) = flow.filter(|_| kind == "message") {
        thing.say("flow", on.id_of(flow));
    } else {
        thing.measure("place", on.place(shape));
        thing.measure("angle", vec![on.angle(shape)]);
    }
    let id = on.id_of(shape);
    reading.add(id, thing);
    if let ("data_object" | "data_store", Some(object)) = (kind, object.filter(|object| !object.is_empty())) {
        reading.stands_for(id, if kind == "data_store" { "the same store" } else { "the same object" }, object);
    }
    if let Some(target) = leads_to.filter(|_| kind == "text_annotation") {
        reading.add(&format!("{id}_line"), leader(on, text, id, target));
    }
}

/// The leader of the annotation `id`, which says `text`, to the shape `target`: a file has an association for it.
fn leader(on: &OnPage, text: &str, id: &str, target: u32) -> Thing {
    let mut line = Thing::new("the line of", text);
    line.say("kind", "association");
    line.say("drawn as", LEADER);
    line.say("from", id);
    line.say("to", on.id_of(target));
    line
}

/// The kind of an element in words: what `bpmn.graph` tells of it. Two rows of an activity say that it is a transaction, and either is enough.
fn kind_words(element: &Value, kind: &str) -> String {
    let mut words = vec![kind.to_owned()];
    if element["transaction"] == true || element["boundary"] == "Transaction" {
        words.push("transaction".to_owned());
    } else if let Some(boundary) = element["boundary"].as_str() {
        words.push(boundary.to_owned());
    }
    let more = element.as_object().unwrap().iter().filter(|(key, _)| !BESIDE_THE_KIND.contains(&key.as_str()));
    words.extend(more.map(|(key, told)| format!("{key} {told}")));
    words.join(", ")
}

/// The name of a data object and its state, which its text says in square brackets on its last line.
fn with_state(text: &str) -> (&str, Option<&str>) {
    let (name, last) = text.rsplit_once('\n').unwrap_or(("", text));
    match last.trim().strip_prefix('[').and_then(|last| last.strip_suffix(']')) {
        Some(state) => (name.trim_end(), Some(state.trim())),
        None => (text, None),
    }
}
