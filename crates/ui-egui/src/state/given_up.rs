//! What became of the connectors and groups that edits gave up (`groups_left`), kept until the outermost command has ended, and the status bar's words for them.

use std::collections::BTreeSet;

use diacraft_i18n::{tl, tn};
use serde_json::Value;

/// The connectors left as they were.
const LEFT: usize = 0;
/// The connectors laid without going round other shapes.
const AROUND: usize = 1;
/// The groups not fitted to their members.
const GROUPS: usize = 2;

/// The connectors and groups that the commands run since the words were last taken gave up.
#[derive(Default)]
pub(crate) struct GivenUp {
    /// The `(page, ID)` pairs of each kind, each once: a batch that routes one connector twice lists it twice.
    ids: [BTreeSet<(u64, u64)>; 3],
    /// Whether an answer's list was full (`groups_left_unlisted`) and of this kind alone, so that there are more than the pairs kept.
    more: [bool; 3],
}

impl GivenUp {
    /// Adds the connectors and groups that `answer` lists in `groups_left`; whether it listed any. The entry of a page read in part is not one.
    pub(crate) fn take_in(&mut self, answer: &Value) -> bool {
        let list = answer.get("groups_left").and_then(Value::as_array).into_iter().flatten();
        let listed: Vec<(usize, &Value)> = list.filter_map(|one| Some((kind_of(one)?, one))).collect();
        for &(kind, one) in &listed {
            let number = |key: &str| one.get(key).and_then(Value::as_u64).unwrap_or(0);
            if let Some(ids) = self.ids.get_mut(kind) {
                ids.insert((number("page"), number("id")));
            }
        }
        if answer.get("groups_left_unlisted").and_then(Value::as_u64).is_some_and(|unlisted| unlisted > 0) {
            for (kind, more) in self.more.iter_mut().enumerate() {
                *more |= !listed.is_empty() && listed.iter().all(|&(one, _)| one == kind);
            }
        }
        !listed.is_empty()
    }

    /// The sentence of each kind given up, in one line, or `None` where nothing was.
    pub(crate) fn words(&self) -> Option<String> {
        let said: Vec<String> = [LEFT, AROUND, GROUPS].into_iter().filter_map(|kind| self.sentence(kind)).collect();
        (!said.is_empty()).then(|| said.join(" "))
    }

    /// How many of the kind `kind` were given up, and what became of them.
    fn sentence(&self, kind: usize) -> Option<String> {
        let n = u64::try_from(self.ids.get(kind)?.len()).unwrap_or(u64::MAX);
        if n == 0 {
            return None;
        }
        let count = n.to_string();
        Some(match (kind, self.more.get(kind).copied().unwrap_or_default()) {
            // i18n: In the status bar, after an edit: how many connectors the edit left on their old way, since it reached the most work one edit may do.
            (LEFT, false) => tn!(
                n,
                "{n} connector was not laid again: this page needs more work than one edit may do.",
                "{n} connectors were not laid again: this page needs more work than one edit may do."
            ),
            // i18n: In the status bar, after an edit: connectors left on their old way, more of them than the list of 100 holds.
            (LEFT, true) => {
                tl!("More than {n} connectors were not laid again: this page needs more work than one edit may do.").replace("{n}", &count)
            }
            // i18n: In the status bar, after an edit: how many connectors the edit laid straight through shapes, since it reached the most work one edit may do.
            (AROUND, false) => tn!(
                n,
                "{n} connector was laid without going round other shapes: this page needs more work than one edit may do.",
                "{n} connectors were laid without going round other shapes: this page needs more work than one edit may do."
            ),
            // i18n: In the status bar, after an edit: connectors laid straight through shapes, more of them than the list of 100 holds.
            (AROUND, true) => {
                tl!("More than {n} connectors were laid without going round other shapes: this page needs more work than one edit may do.")
                    .replace("{n}", &count)
            }
            // i18n: In the status bar, after an edit: how many groups kept the size they had, since the edit reached the most work one edit may do.
            (GROUPS, false) => tn!(
                n,
                "{n} group was not fitted to its members: this page needs more work than one edit may do.",
                "{n} groups were not fitted to their members: this page needs more work than one edit may do."
            ),
            // i18n: In the status bar, after an edit: groups that kept the size they had, more of them than the list of 100 holds.
            (GROUPS, true) => {
                tl!("More than {n} groups were not fitted to their members: this page needs more work than one edit may do.").replace("{n}", &count)
            }
            _ => return None,
        })
    }
}

/// Which kind of thing the entry `one` of `groups_left` is, `None` for a page.
fn kind_of(one: &Value) -> Option<usize> {
    match one.get("kind").and_then(Value::as_str)? {
        "group" => Some(GROUPS),
        "connector" => {
            let why = one.get("why").and_then(Value::as_str).unwrap_or_default();
            Some(if why.starts_with(diacraft_engine::draw::NOT_AROUND_START) { AROUND } else { LEFT })
        }
        _ => None,
    }
}
