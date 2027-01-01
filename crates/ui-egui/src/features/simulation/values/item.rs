//! The answer of `simulation.values` for one shape.

use serde_json::{Map, Value};

use super::{Key, NO_SUCH_NAME, Source, common_of};
use crate::answer::id_of;

/// The answer of `simulation.values` for one shape.
#[derive(Debug)]
pub(in super::super) struct Item {
    pub id: u32,
    pub kind: String,
    pub takes: Vec<Key>,
    pub(super) values: Map<String, Value>,
    /// The name that `unread` gives each value kept and not used, and why.
    pub unread: Vec<(String, String)>,
}

impl Item {
    /// Whether the chosen scenario holds a value of `key` of this shape, or a value of it is there and cannot be used. A name of Responsible that the drawing's list lacks is no
    /// value of a scenario.
    pub(super) fn can_clear(&self, key: Key) -> bool {
        let common = common_of(self, key);
        common.from == Source::Scenario || common.unusable.is_some_and(|what| !what.starts_with(NO_SUCH_NAME))
    }
}

fn item_of(one: &Value, unread: &[(u32, String, String)]) -> Option<Item> {
    let id = id_of(one, "id")?;
    let takes = one["takes"].as_array().into_iter().flatten().filter_map(Value::as_str);
    let takes = takes.filter_map(|word| Key::ALL.into_iter().find(|key| key.word() == word)).collect();
    let unread = unread.iter().filter(|(of, ..)| *of == id).map(|(_, parameter, what)| (parameter.clone(), what.clone())).collect();
    Some(Item { id, kind: one["kind"].as_str().unwrap_or_default().to_owned(), takes, values: one.as_object()?.clone(), unread })
}

/// The items of an answer of `simulation.values`, with what is unread of each.
pub(super) fn items_of(answer: &Value) -> Vec<Item> {
    let unread: Vec<(u32, String, String)> = answer["unread"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|one| Some((id_of(one, "id")?, one["parameter"].as_str()?.to_owned(), one["what"].as_str()?.to_owned())))
        .collect();
    answer["values"].as_array().into_iter().flatten().filter_map(|one| item_of(one, &unread)).collect()
}
