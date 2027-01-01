//! **The room a save of a VSDX file needs**, and what a save lets go of to have it: the undo and redo steps, and then every other document but the drawing, which is then written whole.

use diacraft_doc::Document;
use diacraft_sheetxml::model::{ADDRESS_SPACE_BYTES, HeldByPart, grown, held_by_part};
use diacraft_vsdx::RUN_SHAPES;

use super::file_size::FileSize;
use crate::error::{NotMade, failed};
use crate::file::{FileFormat, OpenFile};
use crate::session::let_go::LetGo;
use crate::session::saving::SaveInputs;

/// What the process holds beside every model and file a save counts ([`check_save_peak`]).
const PROCESS_BYTES: u64 = 150 << 20;

/// The part of what a drawing holds by the count that its memory takes besides, between and round its allocations: a tenth. (A drawing counted at 1,432 MiB is opened in 1,726 MiB of address space,
/// [`PROCESS_BYTES`] among them.)
const ROUND_ALLOCATIONS: u64 = 10;

/// What the answer says of a save that let go of the undo and redo steps.
pub(in crate::cmd::file) const STEPS_GONE: &str =
    // i18n: A step is one step of the undo history: what one Undo takes back.
    crate::said!("to have the room to save, the undo and redo steps were let go of: what was done before this save cannot be undone");

/// What a refused preview of a save says of the save itself, which is made.
pub(in crate::cmd::file) const SAVE_HAS_ROOM: &str =
    // i18n: A step is one step of the undo history: what one Undo takes back.
    "there is no room to check this beside the undo and redo steps; a save has the room, because it lets go of them";

/// What a save holds beside the model that the session holds, in bytes by the engine's count, **at its worst moment** ([`Needs::of`]).
#[derive(Clone, Copy, Debug)]
pub(super) struct Needs {
    /// Where the file reads as the drawing.
    pub least: u64,
    /// Where no shape of the file is one of the drawing's: the whole drawing is then read beside it.
    pub most: u64,
    /// What of it the file made takes.
    pub file: u64,
}

/// The room a save has ([`save_peak`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Room {
    /// What it holds beside what the session holds.
    pub beside: u64,
    /// What is left of the most it may hold.
    pub spare: u64,
}

impl Needs {
    /// What a save needs that writes `copy` bytes of model of its own beside the drawing, which holds `held`, as a file of the size `size`.
    ///
    /// From its first moment to its last it holds the copy, the file that the drawing stands on, and the pictures and kept parts of the drawing, which no count of a model says. Beside them **two
    /// moments follow each other, and what is held in one is let go of before the other**:
    ///
    /// 1. The file is made: the package it is made from, inflated; the text of its parts; and one tree. (As it is packed, the parts it replaced are gone, and it holds no more than the next.)
    /// 2. The file is read back: the file; the text of its parts and a copy of its pictures; the drawing as read without its shapes; and, of one page or master, a tree and the shapes that are read
    ///    before the drawing's own take their place.
    fn of(copy: u64, held: &HeldByPart, size: &FileSize) -> Needs {
        let sum = |terms: &[u64]| terms.iter().fold(0, |sum: u64, term| sum.saturating_add(*term));
        let always = sum(&[copy, size.stands_on, size.blobs, held.whole / ROUND_ALLOCATIONS]);
        let of_a_part = held.at_once.iter().enumerate().map(|(at, shapes)| (size.tree(at), *shapes));
        let (tree, in_hand) = of_a_part.fold((size.document_tree, size.document_tree), |(tree, in_hand), (its_tree, shapes)| {
            (tree.max(its_tree), in_hand.max(its_tree.saturating_add(shapes)))
        });
        let file = size.packed(held.chars);
        let made = sum(&[size.before, size.text, tree]);
        let package = sum(&[file, size.text, size.pictures]);
        let read = sum(&[package, held.but_shapes, in_hand]);
        let read_beside = sum(&[package, held.whole, tree]);
        Needs { least: always.saturating_add(made.max(read)), most: always.saturating_add(made.max(read).max(read_beside)), file }
    }

    /// [`Needs::of`] the save of `doc`, made from the drawing `drawing`, which stands on `file`: the new one is made from that by a splice when `whole` is `None`, and else whole from the
    /// drawing ([`FileSize::of`]).
    pub(super) fn to_write(drawing: &Document, doc: &Document, file: Option<&OpenFile>, whole: Option<bool>) -> Needs {
        let copy = if std::ptr::eq(drawing, doc) { 0 } else { grown(drawing, doc, u64::MAX).bytes };
        let size = FileSize::of(doc, file.map(OpenFile::bytes), whole);
        let held = held_by_part(doc, |at| size.by_shape(at).then_some(RUN_SHAPES));
        Needs::of(copy, &held, &size)
    }
}

/// **The least that the session lets go of for the save `not` to have its room**: the undo and redo steps, or every document but the drawing. `None` for one refused for another reason, and for one
/// that would have no room for the drawing alone: nothing is let go of then, and the refusal names a type of file that takes the drawing ([`super::ways`]).
///
/// The save is made again once it is gone, and the answer's first warnings say so. One that is refused for another reason then leaves the drawing as it was, without its steps. A check lets go of
/// nothing, and says that the save has the room ([`SAVE_HAS_ROOM`]).
pub(in crate::cmd::file) fn lets_go(s: &SaveInputs, not: &NotMade) -> Option<LetGo> {
    match not {
        NotMade::NoRoom { beside, .. } => makes_room(s, *beside),
        NotMade::TooLarge(_) | NotMade::Refused(_) => None,
    }
}

/// The least that `s` lets go of for a save that holds `beside` bytes beside it to have its room, or `None` when it would have none for the drawing alone. **A stencil keeps the document its file holds**,
/// which ending its editing goes back to, and so does a drawing that stands on an `.odg`, whose package data is judged by it.
pub(super) fn makes_room(s: &SaveInputs, beside: u64) -> Option<LetGo> {
    let only_steps = s.is_stencil() || s.source().and_then(OpenFile::format) == Some(FileFormat::Odg);
    [LetGo::Steps, LetGo::AllButTheDrawing]
        .into_iter()
        .filter(|what| *what == LetGo::Steps || !only_steps)
        .find(|what| save_peak(s.held_without(*what), beside).is_ok())
}

/// The most a save may hold: the address space less its sixty-fourth.
fn most() -> u64 {
    let space = crate::tally::io::space_override().unwrap_or(ADDRESS_SPACE_BYTES);
    space - space / 64
}

/// The arithmetic of [`check_save_peak`] for a session that holds `held` bytes and a save that holds `beside` more: the room there is, or, for a peak past what a save may hold, that peak.
pub(crate) fn save_peak(held: u64, beside: u64) -> std::result::Result<Room, u64> {
    let beside = beside.saturating_add(PROCESS_BYTES);
    let peak = held.saturating_add(beside);
    most().checked_sub(peak).map(|spare| Room { beside, spare }).ok_or(peak)
}

/// **The peak of a save of a `.vsdx`**: the writer makes the file and **reads it back to check it**, a page at a time, and puts the drawing's own shapes in the place of the equal ones as soon as a page,
/// or a run of the shapes of a large one, is read ([`diacraft_vsdx::WriteOptions::check_room`]). So the save holds what the session holds and, beside it, what [`Needs`] says. A drawing whose peak would pass the address space (less its
/// sixty-fourth, 2,883 MiB) is refused **before anything is made**, in words, and not left to abort the process; so is a file whose pages say otherwise than the drawing by more than the room
/// there is, once it is made. **Gives what the save holds beside what the session holds**, beside which the threads of the save are held to the address space where the process has a limit
/// ([`crate::threads::save_threads_within`]: a drawing near the edge of what a save may hold is saved on one thread), and what is left.
pub(super) fn check_save_peak(cmd: &str, s: &SaveInputs, needs: Needs) -> std::result::Result<Room, NotMade> {
    let held = s.model_held();
    save_peak(held, needs.least).map_err(|peak| NotMade::NoRoom {
        beside: needs.least,
        refusal: failed(
            cmd,
            format!(
                // i18n: A step is one step of the undo history: what one Undo takes back.
                "the drawing could not be saved: the save reads the file it makes back to check it, which holds a second copy of the largest page beside the drawing (the drawing and its undo steps are {} MiB of \
                 model, and the save would hold about {} MiB, more than the {} MiB a save may hold); remove shapes or pages, or save the drawing in parts",
                held >> 20,
                peak >> 20,
                most() >> 20
            ),
        ),
    })
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/cmd/file/save_plan/room/kani_proofs.rs"]
mod kani_proofs;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/cmd/file/save_plan/room/tests.rs"]
mod tests;
