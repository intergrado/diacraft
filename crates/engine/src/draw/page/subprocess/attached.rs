//! The BPMN events attached to an activity, which go where the activity goes.
//!
//! An event is attached when it sits on the edge of an expanded sub-process, or when its pin or its text handle is glued to a connection point of an activity.

use std::collections::HashMap;

use diacraft_doc::event_glue::EventGlue;
use diacraft_doc::{Document, ShapeRef};

use super::activity::{is_activity, is_event};
use crate::draw::container::Holders;
use crate::draw::scan::Named;
use crate::draw::{Problem, Reader};

/// The events of page `page` that are glued to an activity, each with the activity: a row of the page's connections names it, and the cells of the event's pin or text handle do.
pub(crate) fn glued_events(doc: &Document, page: u32) -> Result<HashMap<u32, u32>, Problem> {
    let mut events = HashMap::new();
    let Some(on) = doc.page(page) else { return Ok(events) };
    let rows: Vec<(u32, EventGlue)> = on.connects.iter().filter_map(|row| Some((row.from_sheet, EventGlue::of_connect(row)?))).collect();
    if rows.is_empty() {
        return Ok(events);
    }
    let named = Named::of(doc, page, rows.iter().flat_map(|(event, glue)| [*event, glue.to]))?;
    let reader = Reader::new(doc);
    for (event, glue) in rows {
        let (Some(from), Some(to)) = (named.get(event), named.get(glue.to)) else { continue };
        let on_the_page = from.path.len() == 1 && to.path.len() == 1;
        let is_held = || doc.shape(from).is_some_and(|event| glue.holds(event));
        if on_the_page && is_event(&reader, from) && is_activity(&reader, to) && is_held() {
            events.entry(event).or_insert(glue.to);
        }
    }
    Ok(events)
}

/// The activity the event `event`, at `at`, is attached to: the one it is glued to by `glued`, else the one on whose edge it sits. `None` for any other shape.
pub(super) fn activity_of(
    reader: &Reader<'_>,
    holders: &Holders<'_>,
    glued: &HashMap<u32, u32>,
    event: u32,
    at: &ShapeRef,
) -> Result<Option<u32>, Problem> {
    if let Some(activity) = glued.get(&event) {
        return Ok(Some(*activity));
    }
    if !is_event(reader, at) {
        return Ok(None);
    }
    for container in holders.containers_of(event)? {
        let is_one = holders.shape_ref(container).is_some_and(|at| is_activity(reader, &at));
        if is_one && holders.on_edge_of(event, container)? {
            return Ok(Some(container));
        }
    }
    Ok(None)
}
