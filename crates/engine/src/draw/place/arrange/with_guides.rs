//! Guides and shapes moved together by one distance, as the arrow keys do with both selected (`docs/commands/page.md`, "Guides").
//!
//! **The guides move first and the shapes after.** A shape held to a guide goes with it by recalculation, so a move of it by the whole distance would take it twice. Each shape is moved by
//! what is left of the distance: nothing on an axis a guide carried it on, and all of it on an axis none did.

use diacraft_doc::Document;

use super::{glued_ends, outermost, page_points, targets};
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::shapes::{ShapesMoved, move_each_held};
use crate::draw::{Problem, SAME_PLACE, checked, units_per_inch};
use crate::snap::guides::{GuideMoved, move_guides};

/// Moves the guides `guides` and the shapes `shapes` of a page by `(dx, dy)` paper inches, the shapes held to a moved guide going with it once. → what the guides did and what the shapes
/// did, a shape carried by a guide not counted among those moved.
pub(crate) fn move_with_guides(
    doc: &mut Document,
    page: u32,
    guides: &[u32],
    shapes: &[u32],
    (dx, dy): P,
) -> Result<(GuideMoved, ShapesMoved), Problem> {
    let before = places(doc, page, shapes)?;
    let carried = move_guides(doc, page, guides, dx, dy)?;
    let after = places(doc, page, shapes)?;
    let k = units_per_inch(doc, page);
    let (dx, dy) = (checked("dx", dx * k)?, checked("dy", dy * k)?);
    let tidy = |left: f64| if left.abs() > SAME_PLACE { left } else { 0.0 };
    let moves: Vec<(u32, P)> = before
        .iter()
        .zip(&after)
        .map(|(&(id, was), &(_, now))| (id, (tidy(dx - (now.0 - was.0)), tidy(dy - (now.1 - was.1)))))
        .filter(|(_, left)| left.0 != 0.0 || left.1 != 0.0)
        .collect();
    let moved = if moves.is_empty() { ShapesMoved::default() } else { move_each_held(doc, page, &moves)? };
    Ok((carried, moved))
}

/// Where each shape of `ids` stands on the page, as its first corner, since a move takes all the corners of a shape alike. A line stands by its begin, or by its end when the begin is glued:
/// a move leaves a glued end to what it is glued to.
fn places(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<(u32, P)>, Problem> {
    let reader = Reader::new(doc);
    // A shape named with a group that holds it goes with the group.
    outermost(targets(doc, &reader, page, ids)?)
        .iter()
        .map(|t| {
            let by_its_end = t.one_d && glued_ends(doc, page, t.id).0;
            let points = page_points(&reader, t);
            points.get(usize::from(by_its_end)).map(|p| (t.id, *p)).ok_or_else(|| Problem::failed("a shape has no place on the page"))
        })
        .collect()
}
