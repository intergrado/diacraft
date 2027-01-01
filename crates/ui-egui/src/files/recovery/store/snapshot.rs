//! The details of a copy, which the store keeps beside it for the card.

use serde::{Deserialize, Serialize};

use super::CopyKind;

/// The most masters the details of a copy name, which is as many as there can be master windows.
const MAX_MASTERS: usize = 8;
/// The most characters of a master's name in the details of a copy.
const MASTER_NAME_SHOWN: usize = 64;

/// What a copy is of, when it was written and what it holds.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub(in crate::files::recovery) struct Snapshot {
    pub title: String,
    pub original: Option<String>,
    pub saved: String,
    /// The copy holds a saved drawing whose file the system did not confirm is on the disk.
    #[serde(default)]
    pub unconfirmed: bool,
    #[serde(default)]
    pub kind: CopyKind,
    /// The names of the masters that hold the changes of master windows.
    #[serde(default)]
    pub masters: Vec<String>,
}

impl Snapshot {
    /// The copy holds the changes of master windows in masters called `names`, which are cut to what the details have room for.
    pub(in crate::files::recovery) fn name_masters(&mut self, names: &[String]) {
        self.masters = names.iter().take(MAX_MASTERS).map(|name| diacraft_engine::shown(name, MASTER_NAME_SHOWN)).collect();
    }
}
