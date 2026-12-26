//! The copy a cut makes ([`cut_copy`]), with where its shapes are.

use std::collections::HashSet;

use diacraft_doc::{Document, ShapeRef};

use super::Clipboard;
use super::{Copied, CopyScope, copy_inner};
use crate::draw::{Problem, scan};

/// The copy a cut makes ([`cut_copy`]), with where its shapes are.
pub(crate) struct CutCopy(pub(super) Copied);

impl CutCopy {
    /// How many shapes are on the clipboard, not counting their members.
    pub(crate) fn len(&self) -> usize {
        self.0.clipboard.len()
    }

    pub(crate) fn into_clipboard(self) -> Clipboard {
        self.0.clipboard
    }
}

/// **What a cut copies** (the Cut's clipboard): **what a delete takes, so that what stays is not on the clipboard**. With nothing kept that is every shape
/// named with all it holds, as [`super::copy_shapes`] takes them, and the frames that a list of lanes named takes with it (`draw::protect::Deletable::frames`, which the caller has
/// worked out: asking again would walk the page again), with all each holds: a copy of the list alone would lose the frame and the phases for good. With a shape kept it is
/// `split.taken()` and nothing more. A cut that removes nothing still copies every shape named, the locked ones too (observed: a Cut of a locked shape alone).
/// The reference's rows name the formats of a Cut and say nothing of what they hold, so this is a project rule. **This is the one place to change** when it is read: `edit.cut`,
/// the window's Cut (`edit.cut` with `copy_only`) and [`super::cut_takes`] all ask here. The document is not touched.
pub(crate) fn cut_copy(doc: &Document, page: u32, ids: &[u32], split: &crate::draw::protect::Deletable) -> Result<CutCopy, Problem> {
    let taken = split.taken();
    if split.passed.is_empty() || taken.is_empty() {
        let named: Vec<u32> = ids.iter().chain(&split.frames).copied().collect();
        return Ok(CutCopy(copy_inner(doc, page, &named, CopyScope::Selection)?));
    }
    Ok(CutCopy(copy_inner(doc, page, &taken, CopyScope::Going)?))
}

/// The shapes `going` that a delete takes, each once, with what follows them (the labels of connectors, the callouts tied to them and their data graphics). The set is
/// exact: what a container among them holds is not asked for again, which would take a locked member along.
pub(super) fn going_shapes(doc: &Document, page: u32, going: &[u32]) -> Result<Vec<(u32, ShapeRef)>, Problem> {
    let mut seen: HashSet<u32> = HashSet::with_capacity(going.len());
    let going: Vec<u32> = going.iter().copied().filter(|id| seen.insert(*id)).collect();
    let shapes = scan::outermost(scan::named(doc, page, &going)?.1);
    let shapes = crate::draw::connect::path_label::with_labels(doc, page, shapes, false)?;
    let shapes = crate::draw::callouts::staying::with_callouts_going(doc, page, shapes)?;
    crate::draw::data_graphic::with_graphics(doc, page, shapes)
}
