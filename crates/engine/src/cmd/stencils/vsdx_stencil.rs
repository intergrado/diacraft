//! The read of a `.vssx` or `.vssm` as a stencil that keeps its file.

use std::path::Path;

use diacraft_sheetxml::model::held_bytes_of;
use diacraft_vsdx::{Kind, LazyStencil, LimitKind, Limits, Variant, VsdxError, check_extension};

use super::read_model::ReadModel;
use super::{ReadStencil, WARNINGS_SHOWN};
use crate::Session;
use crate::cmd::file::{Alone, problem_beside, refused_beside};
use crate::error::{Result, cannot_open, failed, shown};
use crate::memory::Reservation;
use crate::nativefile::open::held_by;
use crate::stencil::{self, LazyFile, Listing, ModelCost};

/// The command whose refusals these are.
const ID: &str = "stencil.open";

/// Reads `bytes`, the file at `path`, under the brief reservation `reading` (a slice beside the read that runs, none waited for). Every part is read once, as a whole read reads it, so what is
/// said of the file and what it is refused for are that read's; **each master is listed and let go before the next is read**, and the stencil keeps the bytes. What it cost is what the
/// reader's report says of the limits, no picture among them, and what is held: the bytes, the document part and the listing.
///
/// The pages of a stencil are drawn by nothing: they are read and let go, and no loop of containers of theirs is looked for, as in a `.diacraft-stencil`.
///
/// # Errors
/// The file cannot be read, or there is no room to read it (`cannot_open`), or it is a drawing or a template, in words.
pub(super) fn read_vsdx_stencil(s: &Session, bytes: Vec<u8>, path: &Path, reading: &Reservation) -> Result<ReadStencil> {
    stencil::note_model_parse();
    let extension = path.extension().and_then(|e| e.to_str());
    let held = held_by(s, reading);
    // A read refused for want of room holds one master at a time, and does not say what the whole file needs: the doubt is for the file.
    let refused = |e: &VsdxError| {
        cannot_open(ID, problem_beside(e, &held, Alone::MayFit), refused_beside(e, &held, Alone::MayFit, reading.beside_reads(), extension))
    };
    let (own_bytes, room) = (u64::try_from(bytes.len()).unwrap_or(u64::MAX), reading.bytes());
    if room <= own_bytes {
        // The reader counts the file in its budget: a file that is all the room is not read.
        return Err(refused(&VsdxError::Limit { kind: LimitKind::Memory, max: room }));
    }
    let limits = Limits { threads: crate::open_threads(), ..reading.limits() };
    let mut listing = Box::<Listing>::default();
    let file = LazyStencil::open_checked(bytes, &limits, &mut |skeleton, position, master| listing.take_alone(skeleton, position, master))
        .map_err(|e| refused(&e))?;
    let variant = file.variant();
    refuse_no_stencil(variant)?;
    let report = file.notes();
    let mut warnings: Vec<String> = report.warnings.iter().take(WARNINGS_SHOWN).cloned().collect();
    let mut warning_count: u64 = report.warning_counts.values().sum();
    if let Some(why) = extension.and_then(|extension| check_extension(variant, extension)) {
        warnings.insert(0, why);
        warnings.truncate(WARNINGS_SHOWN);
        warning_count = warning_count.saturating_add(1);
    }
    let skipped_count: u64 = report.skipped_counts.values().sum();
    // What the read took of the reader's limits, and not the size of the file: a small file may inflate to a very large one (S6).
    let memory_bytes = own_bytes.saturating_add(held_bytes_of([file.skeleton()], u64::MAX)).saturating_add(listing.bytes());
    let cost = ModelCost { media_bytes: 0, memory_bytes, ..ModelCost::of(&report.stats) };
    // The title a stencil's core properties give it is what a window calls it (F1); the file's name where there is none.
    let title = Some(file.skeleton().title.trim()).filter(|t| !t.is_empty()).map(shown);
    let model = ReadModel::new(LazyFile::Vsdx(Box::new(file)), listing);
    Ok(ReadStencil { model, cost, warnings, warning_count, skipped_count, variant: variant.map(|v| v.extension()), title })
}

/// Refuses in words a package that is no stencil, by the content type of its document part.
fn refuse_no_stencil(variant: Option<Variant>) -> Result<()> {
    match variant {
        Some(v) if v.kind == Kind::Stencil => Ok(()),
        Some(v) => Err(failed(
            ID,
            // i18n: A word with a dot, such as stencil.list, is the name of a command and stays as it is.
            // i18n: kind_word_macros = drawing | drawing that allows macros | template | template that allows macros
            format!("this is a {}, not a stencil: open it with file.open, or choose a .diacraft-stencil, .vssx or .vssm file", v.kind_word_macros()),
        )),
        None => Err(failed(ID, "this is not a stencil: choose a .diacraft-stencil, .vssx or .vssm file")),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/stencils/vsdx_stencil/tests.rs"]
mod tests;
