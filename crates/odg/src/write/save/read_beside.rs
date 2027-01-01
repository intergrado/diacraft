//! How a file may be read while the drawing it was made from is held: whole, or in parts ([`crate::read_frame`]), by the memory there is.

use diacraft_container::Work;
use diacraft_doc::Document;

use crate::index::ITEM_BYTES;
use crate::limits::Limits;
use crate::write::save::budget;
use crate::{Form, package};

/// How a file may be read beside the drawing it was made from.
#[derive(Clone, Debug)]
pub struct ReadBeside {
    /// The limits of a read of all of it. `None` when a second drawing like the one that is held may take more than half of the memory.
    pub whole: Option<Limits>,
    /// The limits of a read in parts, and the most bytes of a part ([`crate::read_parts`]). `None` when what the file inflates to has no room.
    pub in_parts: Option<(Limits, u64)>,
}

impl ReadBeside {
    /// How `bytes`, a file made from `doc`, may be read within `limits` with `room` bytes of memory for all that is held for it.
    ///
    /// The bytes of pictures and of files that nothing reads are held to `limits` alone, as in every read: a read that has fewer of them than the file holds refuses it, or leaves a picture out.
    pub fn of(bytes: &[u8], doc: &Document, room: u64, limits: &Limits) -> ReadBeside {
        let Some((held, kept)) = inflated(bytes, limits) else {
            // (No read opens a package that does not open, and each says why.)
            return ReadBeside { whole: Some(limits.clone()), in_parts: None };
        };
        let likely = budget::likely_items(doc).saturating_mul(ITEM_BYTES).saturating_add(held);
        ReadBeside {
            whole: if likely <= room / 2 { within(held, room, limits) } else { None },
            // The drawing without its shapes holds what it keeps of the file while the second read inflates that again.
            in_parts: within(held.saturating_add(kept), room, limits).map(|within| (within, room / 4)),
        }
    }
}

/// The bytes that a read of `bytes` inflates, and how many of them the drawing it gives may hold: those of the pictures, and of each file that nothing reads. `None` when the package does not open.
fn inflated(bytes: &[u8], limits: &Limits) -> Option<(u64, u64)> {
    if Form::of(bytes) == Form::Flat {
        let len = bytes.len() as u64;
        return Some((len, len));
    }
    let opened = package::open(bytes, limits, &mut Work::default()).ok()?;
    let files = opened.archive.entries().iter().filter(|e| !e.folder);
    Some(files.fold((0u64, 0u64), |(held, kept), file| {
        let let_go = file.name == package::MANIFEST_PATH || package::ALWAYS_READ.contains(&file.name.as_str());
        (held.saturating_add(file.size), if let_go { kept } else { kept.saturating_add(file.size) })
    }))
}

/// What a read is held to with `room` bytes of memory, `inflated` of them taken by what the file inflates to: the trees and the drawing share the rest. Every other cap is that of `limits`, so that the
/// read gives the drawing that they give, or is refused. `None` when what it inflates is past the room.
fn within(inflated: u64, room: u64, limits: &Limits) -> Option<Limits> {
    let rest = room.checked_sub(inflated)?;
    Some(Limits { max_held_items: usize::try_from(rest / ITEM_BYTES).unwrap_or(usize::MAX), ..limits.clone() })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/save/read_beside/tests.rs"]
mod tests;
