//! A shape a command named that a lock made it pass over.

use super::Lock;

/// A shape a command named that a lock made it pass over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Passed {
    pub id: u32,
    /// The name it is shown by (its name, else its universal name, else `Sheet.<ID>`).
    pub name: String,
    pub why: Why,
}

/// Why a shape named was passed over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// Its own lock.
    Own(Lock),
    /// It holds a shape, `member` by its name, whose lock bars the act: a group deleted with a member locked against deletion under [`GroupDelete::Refuse`], and a list selected
    /// itself that holds such a shape and stays for it (`split_holders`; it may still give up its free items, `keep_list_items`).
    Holds { member: String, lock: Lock },
    /// It is in a group, `group` by its name, whose `LockGroup` keeps its members.
    InGroup { group: String },
    /// It is a phase that its flowchart keeps, which would have none without it. No lock keeps it.
    LastPhase,
    /// It is a callout of the Insert tab, which an Ungroup leaves whole. No lock keeps it.
    Callout,
    /// It is a list, or a frame, a lane or a phase of a flowchart or a pool, whose members an Ungroup would leave with no order. No lock keeps it.
    KeepsOrder,
    /// It is on a locked layer, by the layer's name, for a command that passes such a shape over.
    OnLockedLayer { layer: String },
}

impl Passed {
    /// Whether an Ungroup leaves the shape whole for what it is, and no lock keeps it.
    pub(super) fn is_whole_by_kind(&self) -> bool {
        matches!(self.why, Why::Callout | Why::KeepsOrder)
    }

    /// The words of why: "is locked against deletion", "holds Sheet.4, which is locked against deletion", "is in Sheet.2, whose members are locked (`LockGroup`)".
    pub(super) fn reason(&self) -> String {
        match &self.why {
            Why::Own(lock) => format!("is locked against {}", lock.against()),
            Why::Holds { member, lock } => format!("holds {member}, which is locked against {}", lock.against()),
            Why::InGroup { group } => format!("is in {group}, which is locked against {}", Lock::Group.against()),
            Why::LastPhase => "is the last phase of its flowchart".to_owned(),
            Why::Callout => "is a callout".to_owned(),
            Why::KeepsOrder => "keeps the shapes in it in order".to_owned(),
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
            Why::Callout => format!(
                // i18n: what = ungrouped
                crate::said!("{name} is a callout, so it was not {what}"),
                name = name,
                what = done
            ),
            Why::KeepsOrder => format!(
                // i18n: what = ungrouped
                crate::said!("{name} keeps the shapes in it in order, so it was not {what}"),
                name = name,
                what = done
            ),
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
