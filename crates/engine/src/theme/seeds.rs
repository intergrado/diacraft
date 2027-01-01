//! The new sketch seeds a page's shapes get when the page is given another theme (what the sketch reaches).

use std::collections::HashSet;

use diacraft_calc::Since;
use diacraft_doc::{
    Cell, CellAddr, CellEdit, CellWrite, Document, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, Shape, ShapeList, ShapeRef, ShapeType, SheetRef,
    Value, WriteOrigin, WriteOutcome,
};

use super::allow::cleared_on;
use super::apply::{MAX_THEMED_SHAPES, recalculate_page};
use crate::draw::Problem;
use crate::draw::layers::Locks;
use crate::draw::worked::Worked;
use crate::formatting::{LookReader, holds_own_seed, is_sketched, look_eval_ctx, seed_of};
use crate::session::clocks::SketchSeeds;

/// A walk of the shapes of one page, with what it asks of them.
struct Walk<'a, 'r, 'c> {
    page: u32,
    doc: &'a Document,
    reader: &'r LookReader<'a, 'c>,
    worked: Worked<'a>,
    locks: Locks,
}

impl<'a, 'r, 'c> Walk<'a, 'r, 'c> {
    fn of(doc: &'a Document, page: u32, reader: &'r LookReader<'a, 'c>) -> Walk<'a, 'r, 'c> {
        Walk { page, doc, reader, worked: Worked::new(doc), locks: Locks::default() }
    }

    /// Hands `visit` each shape of the page and of its groups, but deleted members, with where it is and whether Allow Themes is cleared on a group above it.
    fn each(mut self, mut visit: impl FnMut(&mut Self, &'a Shape, &ShapeRef, bool) -> Result<(), Problem>) -> Result<(), Problem> {
        let Some(held) = self.doc.page(self.page) else { return Ok(()) };
        // The list walked, the place of the next shape in it, and whether Allow Themes is cleared above it: one frame for each level.
        let mut stack: Vec<(&'a ShapeList, usize, bool)> = vec![(&held.shapes, 0, false)];
        let mut path: Vec<u32> = Vec::new();
        let mut seen = 0_usize;
        while let Some(frame) = stack.last_mut() {
            let (list, place, cleared_above) = *frame;
            let Some(shape) = list.get(place) else {
                stack.pop();
                continue;
            };
            frame.1 = place.saturating_add(1);
            seen = seen.saturating_add(1);
            if seen > MAX_SHAPES_PER_PAGE {
                return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
            }
            let depth = stack.len();
            path.truncate(depth.saturating_sub(1));
            path.push(u32::try_from(place).unwrap_or(u32::MAX));
            if shape.del {
                continue;
            }
            let at = ShapeRef { owner: Owner::Page(self.page), path: path.clone() };
            if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
                let cleared = cleared_above || cleared_on(&self.reader.res, &self.worked, &at);
                stack.push((&shape.children, 0, cleared));
            }
            visit(&mut self, shape, &at, cleared_above)?;
        }
        Ok(())
    }

    /// Whether the shape takes a seed at all: no guide, which is drawn plain, Allow Themes ticked on it and on its groups, and not on a locked layer.
    fn takes_a_seed(&mut self, shape: &Shape, at: &ShapeRef, cleared_above: bool) -> Result<bool, Problem> {
        if shape.kind == ShapeType::Guide || cleared_above || cleared_on(&self.reader.res, &self.worked, at) {
            return Ok(false);
        }
        Ok(self.locks.of(&self.worked, self.page, shape, || SheetRef::Shape(at.clone()))?.is_none())
    }
}

/// The places, in the page's shape list and the lists inside it, of the shapes of page `page` that are sketched and hold a seed of their own: read before the theme changes, since the new one may
/// end the sketch.
pub(crate) fn seeded_shapes(doc: &Document, page: u32) -> Result<HashSet<Vec<u32>>, Problem> {
    let mut ctx = look_eval_ctx();
    let reader = LookReader::new(doc, &mut ctx);
    let mut found = HashSet::new();
    Walk::of(doc, page, &reader).each(|walk, shape, at, cleared_above| {
        // A shape with no cell of its own is passed over before anything else is asked.
        if shape.sheet.cell("SketchSeed").is_none() {
            return Ok(());
        }
        let sheet = SheetRef::Shape(at.clone());
        if walk.takes_a_seed(shape, at, cleared_above)? && is_sketched(&reader, &sheet) && holds_own_seed(&reader, &sheet) {
            found.insert(at.path.clone());
        }
        Ok(())
    })?;
    Ok(found)
}

/// Gives a new seed, a plain number, to each shape of page `page`, which has been given another theme, that is sketched now, and to each of `before` ([`seeded_shapes`]) that is not; in one batch
/// of writes, and the page is worked out again only when a seed was written. A guarded cell is left. → how many shapes were given one.
pub(crate) fn renew_seeds(doc: &mut Document, page: u32, before: &HashSet<Vec<u32>>, seeds: &mut SketchSeeds) -> Result<usize, Problem> {
    if !seeds.draws() {
        return Ok(0);
    }
    let writes = new_seed_writes(doc, page, before, seeds)?;
    if writes.is_empty() {
        return Ok(0);
    }
    let since = Since::of(doc);
    let written = doc.write_batch(writes)?.iter().filter(|outcome| **outcome == WriteOutcome::Written).count();
    if written > 0 {
        recalculate_page(doc, &since, page)?;
    }
    Ok(written)
}

/// The writes [`renew_seeds`] makes.
fn new_seed_writes(doc: &Document, page: u32, before: &HashSet<Vec<u32>>, seeds: &mut SketchSeeds) -> Result<Vec<(SheetRef, CellWrite)>, Problem> {
    let mut ctx = look_eval_ctx();
    let reader = LookReader::new(doc, &mut ctx);
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    Walk::of(doc, page, &reader).each(|walk, shape, at, cleared_above| {
        let sheet = SheetRef::Shape(at.clone());
        if !(is_sketched(&reader, &sheet) || before.contains(&at.path)) || !walk.takes_a_seed(shape, at, cleared_above)? {
            return Ok(());
        }
        if writes.len() >= MAX_THEMED_SHAPES {
            return Err(Problem::failed(format!("new sketch seeds are given to at most {MAX_THEMED_SHAPES} shapes of a page at a time")));
        }
        let seed = seeds.next(seed_of(&reader, &sheet));
        let edit = CellEdit::Cell(Cell::constant(Value::from_text(&seed.to_string())));
        writes.push((sheet, CellWrite { addr: CellAddr::direct("SketchSeed"), edit, origin: WriteOrigin::Drawing }));
        Ok(())
    })?;
    Ok(writes)
}
