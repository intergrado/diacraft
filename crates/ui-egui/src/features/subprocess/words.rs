//! What the status bar says after a command of the Subprocess group, and after a page with shapes leading to it was deleted.

use diacraft_i18n::{reason, tc, tn};
use serde_json::Value;

use super::Led;
use crate::answer::id_of;

/// What the engine's note of Create from Selection says when the shapes came out of a BPMN pool, and when they came out of a flowchart whose lanes it cannot copy.
const POOL_NOTE: &str = "The pool stays here";
const LANES_NOTE: &str = "swimlanes, which";

/// What Create New says: the page added, the page the shape led to before (`before`), and a Task that became a collapsed sub-process.
pub(super) fn created(answer: &Value, before: &[Led]) -> String {
    let name = text(answer, "name");
    let old = id_of(answer, "id").and_then(|id| before.iter().find(|led| led.id == id)).filter(|_| answer["replaced"] == true);
    let added = match old {
        Some(old) => filled(tc!("ribbon", "Page \"{name}\" added for this shape instead of \"{old}\"."), &[("{name}", name), ("{old}", &old.name)]),
        None if answer["converted"] == true => {
            return filled(tc!("ribbon", "Page \"{name}\" added. The task is now a collapsed sub-process."), &[("{name}", name)]);
        }
        None => filled(tc!("ribbon", "Page \"{name}\" added for this shape."), &[("{name}", name)]),
    };
    if answer["converted"] == true { format!("{added} {}", tc!("ribbon", "The task is now a collapsed sub-process.")) } else { added }
}

/// What a page of Link to Existing says of `shapes` shapes: linked, linked already, linked instead of another page, and the Tasks that became collapsed sub-processes.
pub(super) fn linked(answer: &Value, before: &[Led], shapes: usize) -> String {
    let name = text(answer, "name");
    let changed: Vec<u32> = answer["ids"].as_array().into_iter().flatten().filter_map(|id| u32::try_from(id.as_u64()?).ok()).collect();
    let said = match (changed.len(), shapes) {
        (0, 1) => filled(tc!("ribbon", "This shape is linked to page \"{name}\" already."), &[("{name}", name)]),
        (0, _) => several(shapes, name),
        (1, _) => match before.iter().find(|led| Some(&led.id) == changed.first()).filter(|_| answer["replaced"] != 0) {
            Some(old) => filled(tc!("ribbon", "Linked to page \"{name}\" instead of \"{old}\"."), &[("{name}", name), ("{old}", &old.name)]),
            None => filled(tc!("ribbon", "Linked to page \"{name}\"."), &[("{name}", name)]),
        },
        (count, _) => several(count, name),
    };
    let tasks = answer["converted"].as_array().map_or(0, Vec::len);
    if tasks == 0 {
        return said;
    }
    let turned = tn!(counted(tasks), "{n} task is now a collapsed sub-process.", "{n} tasks are now collapsed sub-processes.");
    format!("{said} {turned}")
}

/// What Create from Selection says of `count` shapes that are no connectors, with what the engine's notes add: the pool or the swimlanes left behind, and the rest as it is.
pub(super) fn moved(answer: &Value, count: usize) -> String {
    let name = text(answer, "name");
    let notes: Vec<&str> = answer["notes"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let said = if notes.iter().any(|note| note.contains(LANES_NOTE)) {
        tn!(
            counted(count),
            "{n} shape moved to page \"{name}\" without its swimlanes, which DiaCraft cannot copy.",
            "{n} shapes moved to page \"{name}\" without their swimlanes, which DiaCraft cannot copy."
        )
    } else {
        tn!(counted(count), "{n} shape moved to page \"{name}\".", "{n} shapes moved to page \"{name}\".")
    };
    let mut said = said.replace("{name}", name);
    if notes.iter().any(|note| note.contains(POOL_NOTE)) {
        said = format!("{said} {}", tc!("ribbon", "The pool stays here: a sub-process page has none."));
    }
    for note in notes.iter().filter(|note| !note.contains(POOL_NOTE) && !note.contains(LANES_NOTE)) {
        said = format!("{said} {}", reason(note));
    }
    said
}

/// What a deletion of the page `name` says while `count` shapes still link to it.
pub(super) fn deleted(name: &str, count: usize) -> String {
    let said = tn!(counted(count), "Page \"{name}\" deleted. {n} shape still links to it.", "Page \"{name}\" deleted. {n} shapes still link to it.");
    said.replace("{name}", name)
}

fn several(count: usize, name: &str) -> String {
    tn!(counted(count), "{n} shape linked to page \"{name}\".", "{n} shapes linked to page \"{name}\".").replace("{name}", name)
}

fn counted(count: usize) -> u64 {
    u64::try_from(count).unwrap_or(u64::MAX)
}

fn text<'a>(answer: &'a Value, key: &str) -> &'a str {
    answer[key].as_str().unwrap_or_default()
}

/// `words` with each `(from, to)` of `parts` put in, in order.
fn filled(words: &str, parts: &[(&str, &str)]) -> String {
    parts.iter().fold(words.to_owned(), |said, (from, to)| said.replace(from, to))
}
