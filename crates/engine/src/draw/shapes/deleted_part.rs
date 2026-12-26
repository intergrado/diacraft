//! A part of a master's shape that leaves the instance it is a member of. What an instance leaves out comes from its master, so a part that only went from the list of
//! members would be given again: a **deleted-member marker** says that it is gone. A member that stands for nothing of a master goes with no marker.

use std::sync::Arc;

use diacraft_doc::{Document, Owner, Resolver, Shape, ShapeRef};

use super::forget::remove_paths;
use crate::draw::{Problem, shape_mut};

/// The `ID` of a deleted-member marker.
const MARKER_ID: u32 = u32::MAX;

/// The marker that says that the shape `part` of the master is deleted on the instance that holds the marker.
pub(in crate::draw) fn marker(part: u32) -> Shape {
    Shape { del: true, master_shape: Some(part), ..Shape::new(MARKER_ID) }
}

/// The shape of the master that the group round the member at `at` would be given again if the member only went from its list: the one the member stands for, when it is live and directly inside
/// the shape that the group stands for (or at the top of the master, for an instance of a master of several shapes). `None` for a member that stands for nothing there.
fn part_at(res: &Resolver<'_>, at: &ShapeRef) -> Option<u32> {
    let part = res.shape(at).filter(|shape| shape.master.is_none())?.master_shape?;
    let of = res.master_step(at).ok()??;
    let (_, up) = at.path.split_last()?;
    let (_, above) = of.shape.path.split_last()?;
    let group = ShapeRef { owner: at.owner, path: up.to_vec() };
    let given = match res.master_step(&group).ok()? {
        Some(step) => step.master == of.master && step.shape.path == above,
        None => above.is_empty() && res.shape(&group)?.master == Some(of.master),
    };
    given.then_some(part)
}

/// [`part_at`] of the members of page `page` at `places`, which are asked for before any of them leaves its group.
pub(in crate::draw) fn parts_at<'a>(doc: &Document, page: u32, places: impl Iterator<Item = &'a [u32]>) -> Vec<Option<u32>> {
    let res = Resolver::new(doc);
    places.map(|path| part_at(&res, &ShapeRef { owner: Owner::Page(page), path: path.to_vec() })).collect()
}

/// Takes the shapes at `paths` out of page `page`: the marker of a part of a master stands where the part was, and any other shape goes from its list ([`remove_paths`]).
pub(super) fn take_out(doc: &mut Document, page: u32, paths: Vec<Vec<u32>>) {
    let parts = parts_at(doc, page, paths.iter().map(Vec::as_slice));
    let mut going: Vec<Vec<u32>> = Vec::with_capacity(paths.len());
    for (path, part) in paths.into_iter().zip(parts) {
        let Some(part) = part else {
            going.push(path);
            continue;
        };
        // A marker takes the place of the part, so no other path moves; a part inside one that is a marker already went with it.
        if let Some(shape) = shape_mut(doc, page, &path) {
            *shape = marker(part);
        }
    }
    remove_paths(doc, page, going);
}

/// Takes the markers at `places` out of page `page`, whose shapes are to stand for no shape of a master: a marker there would name nothing.
pub(crate) fn drop_markers(doc: &mut Document, page: u32, places: Vec<Vec<u32>>) {
    remove_paths(doc, page, places);
}

/// Marks the shapes `parts` of the master as deleted on the group at `group` of page `page`, whose members that stood for them went elsewhere. The markers come after the members, so that no member
/// changes its place.
pub(in crate::draw) fn leave_markers(doc: &mut Document, page: u32, group: &[u32], parts: impl Iterator<Item = u32>) -> Result<(), Problem> {
    let mut parts = parts.peekable();
    if parts.peek().is_none() {
        return Ok(());
    }
    let shape = shape_mut(doc, page, group).ok_or_else(|| Problem::failed("the group went away"))?;
    for part in parts {
        shape.push_member(Arc::new(marker(part)));
    }
    Ok(())
}
