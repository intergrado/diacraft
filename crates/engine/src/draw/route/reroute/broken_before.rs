//! **An end that was broken before the edit** (`docs/commands/connectors.md`, "An end that could not be worked out"): an edit is refused for an end that it broke, and never for one that could
//! not be worked out before it. A connector of ours with such an end keeps its cells and its route as they are, and the others of the page are routed.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{ShapeRef, SheetRef};

use super::ToRoute;
use super::end_index::{END_CELLS_BY_END, EndIndex, FRAME_CELLS, Glued, MAX_CROSSING_POINT_ROWS, glue_rows};
use crate::draw::Problem;
use crate::draw::connectors::TO_PART_BASE;
use crate::draw::read::{GluedPoints, Reader};
use crate::draw::scan::{Located, find_named};
use crate::draw::settle::has_error;

/// Which of the ends that could not be worked out were so in the drawing as the command found it, for the connectors that one call tries.
pub(crate) struct BrokenBefore<'a, 'd> {
    old: &'a Reader<'d>,
    page: u32,
    /// Read the first time a connector has an end that could not be worked out: a page with none pays nothing.
    found: Option<Found>,
    /// The points of the shapes as they were.
    points: GluedPoints,
    /// The points of the shapes as they are, for a copy.
    copied: GluedPoints,
}

/// The connectors that a call tries and the shapes they are glued to, found in the drawing as the command found it, and the glue that the connectors had there.
type Found = (HashMap<u32, ShapeRef>, HashMap<u32, [Option<Glued>; 2]>);

impl<'a, 'd> BrokenBefore<'a, 'd> {
    pub(crate) fn new(old: &'a Reader<'d>, page: u32) -> BrokenBefore<'a, 'd> {
        let (points, copied) = (GluedPoints::new(MAX_CROSSING_POINT_ROWS), GluedPoints::new(MAX_CROSSING_POINT_ROWS));
        BrokenBefore { old, page, found: None, points, copied }
    }

    /// Whether connector `id`, at `sheet` as `reader` finds it, **keeps its cells and its route as they are**: it is one of ours, an end of it could not be worked out, and the edit broke
    /// none of it. Each end that holds an error now was broken in the drawing as it was, and with no end broken each cell of the frame that holds an error held one. `tried` are the
    /// connectors that the call tries, `index` their glue and `located` the shapes of the page as it is that they are glued to.
    pub(crate) fn keeps(
        &mut self,
        reader: &Reader<'_>,
        (index, located): (&EndIndex, &Located),
        tried: &[ToRoute],
        id: u32,
        sheet: &SheetRef,
    ) -> Result<bool, Problem> {
        if !reader.is_routed(sheet) || !index.unworked(reader, sheet, id) {
            return Ok(false);
        }
        self.find(index, tried)?;
        let BrokenBefore { old, found, points, copied, .. } = self;
        let Some((at, had)) = found.as_ref() else { return Ok(false) };
        let old: &Reader<'_> = old;
        let was = at.get(&id).map(|at| SheetRef::Shape(at.clone()));
        let broken_then = |name: &str| was.as_ref().is_some_and(|was| has_error(old, was, name));
        let (glue_now, glue_then) = (index.glue_of(id), had.get(&id).copied().unwrap_or_default());
        let mut broken_end = false;
        for ((cells, now), then) in END_CELLS_BY_END.iter().zip(glue_now).zip(glue_then) {
            if now.is_none() || !cells.iter().any(|name| has_error(reader, sheet, name)) {
                continue;
            }
            broken_end = true;
            if cells.iter().any(|name| broken_then(name)) {
                continue;
            }
            // A connector that the edit made, a copy, has no drawing before it: its own glue is asked of the shapes as they are.
            let missing = if was.is_some() {
                names_nothing(old, points, |to| at.get(&to), then, true)
            } else {
                names_nothing(reader, copied, |to| located.get(&to), now, false)
            };
            if !missing {
                return Ok(false);
            }
        }
        Ok(broken_end || FRAME_CELLS.iter().all(|name| !has_error(reader, sheet, name) || broken_then(name)))
    }

    /// Looks up the connectors that the call tries, and the shapes they are glued to now and were, in one walk of the page as it was.
    fn find(&mut self, index: &EndIndex, tried: &[ToRoute]) -> Result<(), Problem> {
        if self.found.is_some() {
            return Ok(());
        }
        let ids: HashSet<u32> = tried.iter().map(|next| next.id).collect();
        let doc = self.old.doc();
        let page = doc.page(self.page);
        let had = page.map_or_else(HashMap::new, |p| glue_rows(p.connects.iter(), &ids));
        let wanted: HashSet<u32> = ids
            .iter()
            .copied()
            .chain(had.values().flatten().flatten().map(|glued| glued.to))
            .chain(ids.iter().flat_map(|id| index.targets(*id)).flatten())
            .collect();
        let at = if page.is_some() { find_named(doc, self.page, &wanted)? } else { HashMap::new() };
        self.found = Some((at, had));
        Ok(())
    }
}

/// Whether the glue of an end names a point that the shape does not have, in the drawing that `reader` reads and `shape_of` finds shapes in. `gone` says what a shape that is not there
/// comes to. The points of a shape that is past what one call reads are held to be there, and the edit is refused as before.
fn names_nothing<'s>(
    reader: &Reader<'_>,
    points: &mut GluedPoints,
    shape_of: impl Fn(u32) -> Option<&'s ShapeRef>,
    glue: Option<Glued>,
    gone: bool,
) -> bool {
    let Some(Glued { to, part: Some(part) }) = glue else { return false };
    let Some(index) = part.checked_sub(TO_PART_BASE) else { return false };
    let Some(shape) = shape_of(to) else { return gone };
    points.of(reader, to, shape).is_some_and(|(_, points)| !points.iter().any(|point| point.index == index))
}
