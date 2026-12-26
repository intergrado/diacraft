//! A shape a command named that a lock made it pass over.

use super::{Lock, Why};

/// A shape a command named that a lock made it pass over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Passed {
    pub id: u32,
    /// The name it is shown by (its name, else its universal name, else `Sheet.<ID>`).
    pub name: String,
    pub why: Why,
}

impl Passed {
    /// The words of why: "is locked against deletion", "holds Sheet.4, which is locked against deletion", "is in Sheet.2, whose members are locked (`LockGroup`)".
    pub(super) fn reason(&self) -> String {
        match &self.why {
            Why::Own(lock) => format!("is locked against {}", lock.against()),
            Why::Holds { member, lock } => format!("holds {member}, which is locked against {}", lock.against()),
            Why::InGroup { group } => format!("is in {group}, which is locked against {}", Lock::Group.against()),
            Why::LastPhase => "is the last phase of its flowchart".to_owned(),
            Why::OnLockedLayer { layer } => format!("is on the locked layer \"{layer}\""),
        }
    }

    /// The whole sentence of a shape that a lock made a route pass over: its name, why, and that it was not `done`.
    pub(super) fn sentence(&self, done: &str) -> String {
        let name = &self.name;
        match &self.why {
            Why::Own(lock) => format!(
                // i18n: what = deleted | grouped | ungrouped | removed | sized | sized as asked | turned | flipped | changed | formatted | moved | disbanded | converted | joined by the shapes dropped on it
                crate::said!("{name} is locked against {why}, so it was not {what}"),
                name = name,
                why = lock.against(),
                what = done
            ),
            Why::Holds { member, lock } => format!(
                // i18n: what = deleted | grouped | ungrouped | removed | sized | sized as asked | turned | flipped | changed | formatted | moved | disbanded | converted | joined by the shapes dropped on it
                crate::said!("{name} holds {member}, which is locked against {why}, so it was not {what}"),
                name = name,
                member = member,
                why = lock.against(),
                what = done
            ),
            Why::InGroup { group } => format!(
                // i18n: what = deleted | grouped | ungrouped | removed | sized | sized as asked | turned | flipped | changed | formatted | moved | disbanded | converted | joined by the shapes dropped on it
                crate::said!("{name} is in {group}, which is locked against changes to its members, so it was not {what}"),
                name = name,
                group = group,
                what = done
            ),
            // A phase has a sentence of its own after the others (`words.rs`).
            Why::LastPhase => format!("{name} {}, so it was not {done}", self.reason()),
            Why::OnLockedLayer { layer } => format!(
                // i18n: what = deleted | grouped | ungrouped | removed | sized | sized as asked | turned | flipped | changed | formatted | moved | disbanded | converted | joined by the shapes dropped on it
                crate::said!("{name} is on the locked layer \"{layer}\", so it was not {what}"),
                name = name,
                layer = layer,
                what = done
            ),
        }
    }
}
