//! What a drawing says of its flows and associations.

use serde_json::json;

use super::cells;
use super::exception::LINE;
use super::on_page::{OnPage, list};
use super::reading::Reading;
use crate::io::formats::bpmnfile::write::elements::id_at;
use crate::run;

pub(super) fn tell(reading: &mut Reading<'_>, on: &OnPage) {
    for flow in list(&on.graph["flows"]) {
        let (shape, kind) = (id_at(flow, "shape"), flow["kind"].as_str().unwrap());
        let name = cells::shown(cells::shape(reading.d.doc(), on.id, shape), flow["name"].as_str().unwrap());
        let end = |key: &str| flow[key].as_u64().map_or("", |shape| on.id_of(shape.try_into().unwrap()));
        let called = format!("{name} from {} to {}", end("from"), end("to"));
        let mut thing = reading.thing(on, shape, (kind, called.trim()), &["", name.as_str()]);
        thing.say("kind", kind);
        thing.say("drawn as", LINE);
        thing.say("text", name);
        thing.say("from", end("from"));
        thing.say("to", end("to"));
        for fact in ["condition", "direction"] {
            thing.say(fact, flow[fact].as_str().unwrap_or_default());
        }
        let sheet = &cells::shape(reading.d.doc(), on.id, shape).sheet;
        for (fact, row) in [("condition text", "bpmn_condition"), ("condition language", "bpmn_condition_language")] {
            thing.say(fact, cells::user(sheet, row).unwrap_or_default());
        }
        let told = run(&mut reading.d.s, "connector.path", json!({"page": on.id, "id": shape}));
        if let Some(points) = told["points"].as_array() {
            thing.measure("path", on.path(points));
        }
        reading.add(on.id_of(shape), thing);
    }
}
