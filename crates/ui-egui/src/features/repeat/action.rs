//! How a thing a person did goes again, read from the command that did it and its values: a value that names a shape is never taken over.

use serde_json::{Map, Value};

use super::kinds::{Kind, row_of};
use crate::answer::id_of;

/// The values of a change that name shapes or characters of one shape: they cannot be taken over to another.
const CHANGE_NAMES: [&str; 3] = ["into_group", "start", "end"];

/// The commands that a handle of the drawing also sends, as a batch of one with the handle's name: in a batch such a command is that handle's drag, which is not done again, unless the
/// Size & Position pane sent it.
const HANDLE_SENT: [&str; 4] = ["shape.size", "shape.place", "shape.set_end", "shape.set_length"];

/// What goes again, and how.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Action {
    /// A command that made shapes: the same command with its values, on the page on view.
    Make { command: &'static str, params: Value },
    /// A copy of the shapes selected, as far from them as the first one was from its originals. `None`: the step of a Duplicate.
    Copy { dx: Option<f64>, dy: Option<f64> },
    /// One copy more of what a Paste made: the step of a Paste is the step of a Duplicate.
    Paste,
    /// One more picture, the same as the one the insert made (`id` on `page`): its bytes are in the drawing, and are not held here.
    Picture { page: u32, id: u32 },
    /// Words typed into a shape: the same words into each shape selected.
    Words(String),
    /// A character put into a shape's text: the same into each shape selected.
    Symbol { text: String, font: Option<String> },
    /// A change of the shapes selected: `command` with `params`, whose `id` or `ids` are those selected then. A batch of such changes is one change.
    Change { command: &'static str, params: Value },
}

impl Action {
    /// What the command `id`, run with `params` and answering `answer`, records; `None` for a command that is not repeated. `typed` says that the Size & Position pane sent it for a value
    /// a person typed.
    pub(super) fn of(id: &str, params: &Value, answer: &Value, typed: bool) -> Option<(&'static str, Action)> {
        let (command, kind) = row_of(id)?;
        let action = match kind {
            Kind::Made => made(command, params, answer)?,
            Kind::Copied => copied(command, params)?,
            Kind::Selection => change(command, params)?,
            Kind::FromPane if typed => change(command, params)?,
            Kind::Batch => batch(command, params, typed)?,
            Kind::FromPane | Kind::Typed | Kind::Never => return None,
        };
        Some((command, action))
    }

    /// The command of [`Action::Make`] or [`Action::Change`] and its parameters on the page `page`, at the view's `zoom`.
    pub(super) fn on(command: &'static str, params: &Value, page: u32, zoom: Option<f64>) -> (&'static str, Value) {
        let mut params = params.clone();
        if command == "command.batch" {
            for step in params.get_mut("commands").and_then(Value::as_array_mut).into_iter().flatten() {
                if let Some(step) = step.get_mut("params").and_then(Value::as_object_mut) {
                    on_page(step, page, zoom);
                }
            }
        } else if let Some(map) = params.as_object_mut() {
            on_page(map, page, zoom);
        }
        (command, params)
    }
}

/// What a command that made something records.
fn made(command: &'static str, params: &Value, answer: &Value) -> Option<Action> {
    let again = |holds: bool| holds.then(|| Action::Make { command, params: params.clone() });
    match command {
        "shape.draw" => again(names_no_shape(params, &["continue", "begin", "end"])),
        "text.box" => again(true),
        "connector.add" => again(free_ends(params)),
        "insert.picture" => {
            let page = answer.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok())?;
            Some(Action::Picture { page, id: id_of(answer, "id")? })
        }
        "text.insert" => {
            let text = params.get("text").and_then(Value::as_str).filter(|text| !text.is_empty())?;
            let font = params.get("font").and_then(Value::as_str).map(str::to_owned);
            Some(Action::Symbol { text: text.to_owned(), font })
        }
        _ => None,
    }
}

/// What a command that made a copy records.
fn copied(command: &'static str, params: &Value) -> Option<Action> {
    if command != "shape.duplicate" {
        return Some(Action::Paste);
    }
    let distance = |key: &str| params.get(key).and_then(Value::as_f64);
    names_no_shape(params, &["into_group"]).then(|| Action::Copy { dx: distance("dx"), dy: distance("dy") })
}

/// What a change of shapes records: `None` where it named none (it was of the page) or holds a value that cannot be taken over.
fn change(command: &'static str, params: &Value) -> Option<Action> {
    let map = params.as_object()?;
    named_ids(map)?;
    if !names_no_shape(params, &CHANGE_NAMES) {
        return None;
    }
    let mut kept = map.clone();
    kept.remove("snap");
    Some(Action::Change { command, params: Value::Object(kept) })
}

/// What a batch records: it is one change where each of its steps is a change of the same shapes, as Paste Format is. `typed` says that the Size & Position pane sent it.
fn batch(command: &'static str, params: &Value, typed: bool) -> Option<Action> {
    let mut shapes: Option<Vec<u32>> = None;
    for step in params.get("commands").and_then(Value::as_array)? {
        let (of_step, kind) = row_of(step.get("command").and_then(Value::as_str)?)?;
        let values = step.get("params")?;
        let ids = named_ids(values.as_object().filter(|values| values.contains_key("ids"))?)?;
        let another = shapes.as_ref().is_some_and(|shapes| *shapes != ids);
        let dragged = !typed && HANDLE_SENT.contains(&of_step);
        if kind != Kind::Selection || another || dragged || !names_no_shape(values, &CHANGE_NAMES) {
            return None;
        }
        shapes = Some(ids);
    }
    shapes.map(|_| Action::Change { command, params: params.clone() })
}

/// The shapes a command names by `id` or `ids`; `None` where it names none.
fn named_ids(params: &Map<String, Value>) -> Option<Vec<u32>> {
    let number = |value: &Value| value.as_u64().and_then(|id| u32::try_from(id).ok());
    let ids: Vec<u32> = match params.get("ids").and_then(Value::as_array) {
        Some(ids) => ids.iter().filter_map(number).collect(),
        None => params.get("id").and_then(number).into_iter().collect(),
    };
    (!ids.is_empty()).then_some(ids)
}

fn on_page(params: &mut Map<String, Value>, page: u32, zoom: Option<f64>) {
    params.insert("page".to_owned(), page.into());
    if let Some(zoom) = zoom
        && params.contains_key("zoom")
    {
        params.insert("zoom".to_owned(), zoom.into());
    }
}

/// Whether none of the values `keys` is in `params`.
fn names_no_shape(params: &Value, keys: &[&str]) -> bool {
    keys.iter().all(|key| params.get(*key).is_none_or(Value::is_null))
}

/// Whether both ends of a connector are free places, so that they name no shape.
fn free_ends(params: &Value) -> bool {
    ["from", "to"].iter().all(|end| params.get(*end).is_some_and(|end| end.is_object() && end.get("id").is_none()))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/repeat/action/tests.rs"]
mod tests;
