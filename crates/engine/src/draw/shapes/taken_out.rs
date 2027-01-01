//! Shapes taken off their page: what named them is forgotten, they go, and the page is settled **once**, also where a connector leads on in the same step.

use std::collections::BTreeSet;

use diacraft_doc::Document;

use super::{deleted_part, subtree_ids};
use crate::draw::heal::Since;
use crate::draw::settle::settle;
use crate::draw::{Problem, jumps, scan};

/// Deletes shapes and everything inside them. A connector glued to a deleted shape stays, and the end that was glued becomes a plain
/// point where it was (ours); its `Connect` row goes. The `Connect` rows of a deleted connector go too. Masters stay in the
/// document whether or not an instance is left. → how many shapes were named, an `ID` named twice counted
/// once.
pub fn delete_shapes(doc: &mut Document, page: u32, ids: &[u32]) -> Result<usize, Problem> {
    delete_shapes_since(doc, page, ids, None)
}

/// [`delete_shapes`] in a step that glued a connector anew before the shapes go ([`crate::draw::heal::leading_on`]): `since` says where that step began.
pub(crate) fn delete_shapes_since(doc: &mut Document, page: u32, ids: &[u32], since: Option<Since<'_>>) -> Result<usize, Problem> {
    let ids: BTreeSet<u32> = ids.iter().copied().collect();
    let mut paths: Vec<Vec<u32>> = Vec::with_capacity(ids.len());
    let mut gone: BTreeSet<u32> = BTreeSet::new();
    // Found in one walk of the page, where a search for each walks the page from its top for each; the lowest `ID` missing is refused.
    let named = scan::Named::of(doc, page, ids.iter().copied())?;
    for id in &ids {
        let at = named.require(*id)?;
        if let Some(shape) = doc.shape(&at) {
            gone.extend(subtree_ids(shape));
        }
        paths.push(at.path);
    }
    delete_paths_with_callouts(doc, page, paths, &gone, since)?;
    Ok(ids.len())
}

/// Takes out the shapes at `paths` (their members go with them), whose `ID`s and those of everything inside them are `gone`: the rest of
/// [`delete_shapes`], for a caller that has found the shapes already (`edit.cut`, which found them in one walk of the page).
pub(crate) fn delete_paths(doc: &mut Document, page: u32, paths: Vec<Vec<u32>>, gone: &BTreeSet<u32>) -> Result<(), Problem> {
    delete_inner(doc, page, paths, gone, false, None)
}

/// [`delete_paths`] for a delete the person asks for (`shape.delete`, a cut, the shapes of a layer): **the callouts tied to the shapes that go go with them**, and a callout that goes is taken out of the
/// `Relationships` of the shape it points at, which stays (`callouts.rs`). A shape operation deletes its originals with [`delete_paths`]: their callouts are left, tied to nothing, as
/// `shape-operations.md` R14 says.
pub(in crate::draw) fn delete_paths_with_callouts(
    doc: &mut Document,
    page: u32,
    paths: Vec<Vec<u32>>,
    gone: &BTreeSet<u32>,
    since: Option<Since<'_>>,
) -> Result<(), Problem> {
    delete_inner(doc, page, paths, gone, true, since)
}

fn delete_inner(
    doc: &mut Document,
    page: u32,
    mut paths: Vec<Vec<u32>>,
    gone: &BTreeSet<u32>,
    callouts: bool,
    since: Option<Since<'_>>,
) -> Result<(), Problem> {
    // What the page is settled from: where the step began, and the connectors it glued anew, which are routed with the rest.
    let own;
    let (before, led): (&Document, &[u32]) = match since {
        Some(since) => (since.before, since.kept),
        None => {
            own = doc.clone();
            (&own, &[])
        }
    };
    let forgotten = super::forget::forget(doc, page, &mut paths, gone, callouts)?;
    deleted_part::take_out(doc, page, paths);
    settle(doc, before, page, led, &forgotten.unglued)?;
    // A connector that went takes its jumps with it: the connectors it crossed are plain where it was.
    let removed: Vec<u32> = forgotten.gone.iter().copied().collect();
    jumps::refresh(doc, before, page, &removed, false)
}
