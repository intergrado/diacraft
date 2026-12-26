//! The calls of a plain global task. The rows of such a call say what those of a call of nothing say, so only what the drawing keeps of the opened file tells the
//! two apart.

use std::collections::HashMap;

use diacraft_bpmn::KEEP_LIMITS;
use diacraft_bpmn::model::{Of, Settings, Task};
use diacraft_doc::{Document, Sheet};

use crate::solutions::process::settings::{Store, key_in};

/// Which entries of a drawing hold a plain global task. The drawing's data is read for the first call that asks, and each entry once.
#[derive(Debug, Default)]
pub(in super::super) struct PlainCalls<'d> {
    store: Option<Store<'d>>,
    read: HashMap<&'d str, bool>,
}

impl<'d> PlainCalls<'d> {
    /// Whether the shape of `doc` whose own sheet is `sheet` holds a plain global task. One past the most entries of a drawing holds none.
    pub(in super::super) fn has(&mut self, doc: &'d Document, sheet: &'d Sheet) -> bool {
        let Some(key) = key_in(sheet) else { return false };
        if let Some(holds) = self.read.get(key) {
            return *holds;
        }
        if self.read.len() >= KEEP_LIMITS.entries {
            return false;
        }
        let store = self.store.get_or_insert_with(|| Store::of(doc));
        let holds = store.get(key).is_some_and(|entry| holds_plain(&entry));
        self.read.insert(key, holds);
        holds
    }
}

fn holds_plain(entry: &Settings) -> bool {
    let plain = Task::Plain.global_name();
    entry.parts.iter().any(|part| part.of == Of::Behind && part.details.is_some() && part.was.as_deref() == Some(plain))
}
