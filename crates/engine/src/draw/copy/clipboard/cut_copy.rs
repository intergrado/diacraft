//! The copy a cut makes ([`cut_copy`]), with where its shapes are, and what it takes off the page ([`cut_remove`]).

use std::collections::HashSet;

use diacraft_doc::{Document, Owner, ShapeRef};

use super::{Clipboard, Copied, CopyScope, copy_inner, removal, take_off};
use crate::draw::heal;
use crate::draw::shapes::subtree_ids;
use crate::draw::{Problem, glued_connectors, scan};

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

/// Takes off page `page` what a cut of `named` removes: what `split` says a delete takes, with the callouts and the data graphics that follow it, and the connectors that a
/// delete takes with it. When the locks keep nothing, the shapes are the copy's own. → how many shapes went, not counting their members or the connectors, and the
/// connectors joined.
pub(crate) fn cut_remove(
    doc: &mut Document,
    page: u32,
    named: &[u32],
    copy: &CutCopy,
    split: &crate::draw::protect::Deletable,
) -> Result<(usize, Vec<heal::Join>), Problem> {
    let (mut paths, mut gone) = if split.passed.is_empty() {
        (copy.0.paths.clone(), copy.0.gone.clone())
    } else {
        let going = split.taken();
        if going.is_empty() {
            return Ok((0, Vec::new()));
        }
        removal(doc, page, &going)?
    };
    let (taken, joins) = connectors_of(doc, page, &paths)?;
    if !taken.is_empty() {
        crate::draw::container::check_delete(doc, page, split, &taken, "cut")?;
        for at in scan::find_named(doc, page, &taken.iter().copied().collect())?.into_values() {
            gone.extend(doc.shape(&at).map(|shape| subtree_ids(shape)).into_iter().flatten());
            paths.push(at.path);
        }
    }
    let went = heal::leading_on(doc, page, &joins, |doc, since| take_off(doc, page, named, paths, &gone, "cut", since))?;
    Ok((went.saturating_sub(taken.len()), joins))
}

/// The connectors that a cut of the shapes at `paths` takes with them, as a delete does, and those it joins: none that a lock or a layer keeps.
fn connectors_of(doc: &Document, page: u32, paths: &[Vec<u32>]) -> Result<(Vec<u32>, Vec<heal::Join>), Problem> {
    let owner = Owner::Page(page);
    let going: Vec<u32> = paths.iter().filter_map(|path| doc.shape(&ShapeRef { owner, path: path.clone() }).map(|shape| shape.id)).collect();
    let (along, _) = crate::draw::protect::split_along(doc, page, &glued_connectors(doc, page, &going)?)?;
    let joins = heal::plan(doc, page, &going, &along)?;
    let taken = heal::taken_along(doc, page, &going, along, &joins)?;
    Ok((taken, joins))
}
