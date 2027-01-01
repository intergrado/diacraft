//! What a drawing says of its pools and lanes.

use super::cells;
use super::exception::ROUND_ITS_LANES;
use super::on_page::{OnPage, list};
use super::reading::Reading;
use crate::io::formats::bpmnfile::write::elements::id_at;

/// Tells the pools of the page `on`, their lanes, and the lanes that stand in none.
pub(super) fn tell(reading: &mut Reading<'_>, on: &OnPage) {
    for pool in list(&on.graph["pools"]) {
        let frame = id_at(pool, "shape");
        let name = cells::shown(cells::shape(reading.d.doc(), on.id, frame), pool["name"].as_str().unwrap());
        let lanes = on.lanes(frame);
        tell_pool(reading, on, frame, &name, &lanes);
        for lane in lanes {
            tell_lane(reading, on, lane, on.pool(frame));
        }
    }
    for lane in &on.loose {
        tell_lane(reading, on, *lane, "");
    }
}

fn tell_pool(reading: &mut Reading<'_>, on: &OnPage, frame: u32, name: &str, lanes: &[u32]) {
    let mut thing = reading.thing(on, frame, ("pool", name), &["", name]);
    if on.is_made_round(frame) {
        thing.say("there", ROUND_ITS_LANES);
    }
    thing.say("text", name);
    thing.measure("place", on.place(frame));
    thing.say("lanes", lanes.iter().map(|lane| on.id_of(*lane)).collect::<Vec<_>>().join(", "));
    thing.say("lanes lie", on.orientation(frame));
    let doc = reading.d.doc();
    let all = list(&on.graph["pools"]).iter().filter(|pool| pool["shape"] == frame).flat_map(|pool| list(&pool["lanes"]));
    let mut said = all.filter_map(|lane| cells::data(&cells::shape(doc, on.id, u32::try_from(lane.as_u64()?).ok()?).sheet, "BpmnMultiInstance"));
    let is_many = said.any(|said| ["1", "TRUE"].contains(&said.to_ascii_uppercase().as_str()));
    thing.say("many instances", if is_many { "yes" } else { "" });
    let process = cells::user(&cells::shape(doc, on.id, frame).sheet, "bpmn_process_id");
    reading.id(&mut thing, "process", process, format!("process_{}_{frame}", on.id));
    reading.add(on.id_of(frame), thing);
}

fn tell_lane(reading: &mut Reading<'_>, on: &OnPage, lane: u32, pool: &str) {
    let heading = cells::shown(cells::shape(reading.d.doc(), on.id, lane), on.heading(lane));
    let mut thing = reading.thing(on, lane, ("lane", heading.as_str()), &["", heading.as_str()]);
    thing.say("text", heading);
    thing.say("pool", pool);
    thing.measure("place", on.place(lane));
    reading.add(on.id_of(lane), thing);
}
