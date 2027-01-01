//! The step of a VSDX save that gives the labels of connectors a block other programs keep whole.

use std::borrow::Cow;

use super::write::without_what_is_the_files;
use super::{Inputs, VsdxSave, WriterDoc};
use crate::across::line_words::{Filed, Given, put_in};
use crate::error::Result;

/// **The label of a connector goes by its words in the file and not in the drawing**: on every page of a new file and of a Save As, on the pages that an edit changed for a save into the drawing's
/// file, and for a save with no edit where the file has it so.
pub(super) fn keep(save: &VsdxSave<'_>, inputs: &Inputs, to_write: &mut WriterDoc) -> Result<()> {
    let held = inputs.file();
    let without = held.and_then(without_what_is_the_files);
    let file = held.map(|held| Filed { held, plain: without.as_ref().unwrap_or(held) });
    let given = if file.is_none() || save.plan.ask.by_extension {
        Given::All
    } else if save.plan.taken.is_dirty() {
        Given::Edited(&inputs.doc)
    } else {
        Given::AsFiled
    };
    to_write.change(|doc| Ok(put_in(doc, file, given).map_or(Cow::Borrowed(doc), Cow::Owned)))?;
    Ok(())
}
