//! Why a recovery copy was not written, in words.

use std::io;

use diacraft_i18n::{reason, tl};

use super::store::NoRoom;

/// Why a recovery copy was not written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct NotWritten {
    pub(super) words: String,
    /// The store has no room for it beside the copies of what is open.
    pub(super) no_room: bool,
}

impl NotWritten {
    /// The copy of the drawing or the stencil `name` was not written, for the reason `why`.
    pub(super) fn of(name: &str, why: &io::Error) -> NotWritten {
        if NoRoom::caused(why) {
            return NotWritten::for_room(name);
        }
        let name = &diacraft_engine::shown(name, 200);
        // i18n: {name}: the name of a drawing or a stencil. {error}: the reason, from the system or the store.
        let words =
            tl!("The recovery copy of {name} could not be written: {error}").replace("{error}", &reason(&why.to_string())).replace("{name}", name);
        NotWritten { words, no_room: false }
    }

    /// The drawing or the stencil `name` has no copy, as the store has no room for it.
    pub(super) fn for_room(name: &str) -> NotWritten {
        let name = &diacraft_engine::shown(name, 200);
        // i18n: {name}: the name of a drawing or a stencil.
        let words = tl!("The copies of the drawings that are open need more room than the recovery store gives. Save {name} to keep its changes.")
            .replace("{name}", name);
        NotWritten { words, no_room: true }
    }
}
