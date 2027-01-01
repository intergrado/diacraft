//! What is known of one entry that many holders may share, and the forms that were made of it.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_bpmn::model::Settings;

use super::part::{self, Facts, Texts};
use crate::bpmnfile::settings::weight;

/// The most parts of an entry that is fitted to its holders. A holder has one for each of the few things that make it up, and one for each definition of an event.
pub(super) const MOST_PARTS: usize = 64;

/// What is known of one entry.
pub(super) struct Entry {
    /// Held, so that no other takes the address by which it is known.
    pub(super) _source: Arc<Settings>,
    /// The kept texts of its parts.
    pub(super) texts: Vec<Texts>,
    /// The element of the global task that it holds.
    pub(super) global_task: Option<String>,
    /// Whether any part of it holds a detail, looked at over all of them.
    pub(super) has_detail: bool,
    /// About what a copy of it takes.
    pub(super) bytes: usize,
    /// What was made of it, and whether a detail of it was left out that is told, by what decided it.
    pub(super) forms: HashMap<Vec<Facts>, (Arc<Settings>, bool)>,
    /// It with no detail, for holders past the most ways of standing.
    pub(super) bare: Option<Arc<Settings>>,
}

impl Entry {
    pub(super) fn of(held: &Arc<Settings>) -> Entry {
        let parts = || held.parts.iter().take(MOST_PARTS);
        let global_task = parts().find_map(part::global_task).map(str::to_owned);
        let has_detail = held.parts.iter().any(|part| part.details.is_some());
        Entry {
            _source: Arc::clone(held),
            texts: parts().map(Texts::of).collect(),
            global_task,
            has_detail,
            bytes: weight(held),
            forms: HashMap::new(),
            bare: None,
        }
    }
}
