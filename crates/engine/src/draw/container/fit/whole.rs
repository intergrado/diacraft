//! What moves together by one vector goes along whole: a container that a command moved with all it holds needs no fit, since nothing changed between them.

use std::collections::HashSet;

use diacraft_doc::Document;

use super::is_connector;
use crate::draw::Problem;
use crate::draw::container::page::Page;

/// How near two vectors are the same one, in inches on paper: the arithmetic of a move and of a recalculation is this good.
const SAME_INCHES: f64 = 1.0e-6;

/// The containers of `containers` that are to be fitted after a command moved the shapes `moved`: all but those that went whole. `before` is the drawing before the command; for shapes that are new
/// on the page, the drawing with them where they were put, for they were made by one vector.
pub(in crate::draw::container) fn without_whole(
    doc: &Document,
    before: &Document,
    page: u32,
    moved: &[u32],
    containers: Vec<u32>,
) -> Result<Vec<u32>, Problem> {
    let moved: HashSet<u32> = moved.iter().copied().collect();
    if before.page(page).is_none() || !containers.iter().any(|id| moved.contains(id)) {
        return Ok(containers);
    }
    let (was, now) = (Page::read(before, page)?, Page::read(doc, page)?);
    let mut out = Vec::with_capacity(containers.len());
    for id in containers {
        if !moved.contains(&id) || !went_whole(&was, &now, id)? {
            out.push(id);
        }
    }
    Ok(out)
}

/// Whether the container `id` went with all it holds, and lost no member. A connector is routed again after a move and asks a container for no room, so it is not looked at.
fn went_whole(was: &Page<'_>, now: &Page<'_>, id: u32) -> Result<bool, Problem> {
    let members = now.members_of(id)?;
    let held: HashSet<u32> = members.iter().copied().collect();
    if was.members_of(id)?.iter().any(|member| !held.contains(member)) {
        return Ok(false);
    }
    by_one_vector(was, now, std::iter::once(id).chain(members.into_iter().filter(|member| !is_connector(now, *member))))
}

/// Whether the shapes `ids` all went by one vector from the page `was` to the page `now`, each as large as it was. A shape with no box on either is nowhere, and did not go along.
fn by_one_vector(was: &Page<'_>, now: &Page<'_>, ids: impl Iterator<Item = u32>) -> Result<bool, Problem> {
    let near = SAME_INCHES * now.k.abs();
    let mut all: Option<(f64, f64)> = None;
    for id in ids {
        let (Some(from), Some(to)) = (was.bounds(id)?, now.bounds(id)?) else { return Ok(false) };
        let Some(by) = from.vector_to(&to, near) else { return Ok(false) };
        let first = *all.get_or_insert(by);
        if (by.0 - first.0).abs() > near || (by.1 - first.1).abs() > near {
            return Ok(false);
        }
    }
    Ok(true)
}
