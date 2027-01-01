//! What a command moved: the shapes of a page before it and after it, compared by where they stand.

use std::cell::OnceCell;
use std::collections::HashMap;
use std::sync::Arc;

use diacraft_engine::doc::{Document, Owner, Resolver, Shape, ShapeList, ShapeRef, ShapeType, SheetRef};
use diacraft_engine::draw::units_per_inch;
use diacraft_engine::draw::worked::Worked;

use super::change::{Change, SAME};
use super::frame::Frame;
use super::pace::{MAX_ON_THE_PAGE, MAX_ON_THEIR_WAY};
use crate::canvas::picture::Coverage;
use crate::edit::geom::P;

/// Shapes that go the same way.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Way {
    /// From where they stand now to where they stood, in paper inches, y up.
    pub(crate) back: P,
    /// Top shapes, in the page's order.
    pub(crate) shapes: Vec<u32>,
}

/// The shapes of a page that a command moved, and are in view before it or after it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Moves {
    pub(crate) ways: Vec<Way>,
    /// Shapes that do more than move: a connector laid anew, a shape with another size or turn. They fade from the old look to the new.
    pub(crate) redrawn: Vec<u32>,
}

impl Moves {
    /// What is another between `before` and `now` on page `page`, of what lies in `seen`. The page was carried by `carried` inches, which nobody saw: the view went with it.
    ///
    /// A shape that `before` does not hold, such as a guide the same step made, stands where it is from the start. `None` where nothing in view moved, and where a glide is too much or
    /// makes no sense: shapes are gone or too many, or the page has another scale.
    pub(crate) fn between(before: &Document, now: &Document, page: u32, carried: P, seen: &Coverage) -> Option<Moves> {
        let (old, new) = (before.page(page)?, now.page(page)?);
        let per_inch = units_per_inch(now, page);
        if new.shapes.len() < old.shapes.len() || new.shapes.len() > MAX_ON_THE_PAGE || per_inch != units_per_inch(before, page) {
            return None;
        }
        let (old_cells, new_cells) = ((Resolver::new(before), Worked::new(before)), (Resolver::new(now), Worked::new(now)));
        let places = OnceCell::new();
        let (mut moves, mut ways) = (Moves::default(), HashMap::new());
        let (mut known, mut count) = (0_usize, 0_usize);
        for (at, is) in new.shapes.iter().enumerate() {
            let Some((was_at, was)) = place_of(&old.shapes, &places, at, is.id) else { continue };
            known += 1;
            // A shape the command did not write is the same object: a page of thousands costs a look at each.
            if Arc::ptr_eq(was, is) && carried == (0.0, 0.0) {
                continue;
            }
            if was.del != is.del {
                return None;
            }
            if is.del || is.kind == ShapeType::Guide {
                continue;
            }
            let from = Frame::of(&old_cells, &top_sheet(page, was_at), per_inch, carried);
            let to = Frame::of(&new_cells, &top_sheet(page, at), per_inch, (0.0, 0.0));
            let change = Change::of(&from, &to, was, is);
            if change == Change::None || !(from.may_show(seen) || to.may_show(seen)) {
                continue;
            }
            count += 1;
            if count > MAX_ON_THEIR_WAY {
                return None;
            }
            moves.add(is.id, change, &mut ways);
        }
        // A shape that is gone was no layout's to take, and lines that are laid anew round shapes that all stay are no move.
        (known >= old.shapes.len() && !moves.ways.is_empty()).then_some(moves)
    }

    /// How many shapes move or change their look.
    pub(crate) fn count(&self) -> usize {
        self.ways.iter().map(|way| way.shapes.len()).sum::<usize>().saturating_add(self.redrawn.len())
    }

    /// Adds the shape `id`, which `change` became of, to those that go its way. `ways` holds the place of each way among [`Moves::ways`].
    fn add(&mut self, id: u32, change: Change, ways: &mut HashMap<(i64, i64), usize>) {
        let Change::Moved(back) = change else {
            self.redrawn.push(id);
            return;
        };
        let way = *ways.entry((key(back.0), key(back.1))).or_insert(self.ways.len());
        match self.ways.get_mut(way) {
            Some(way) => way.shapes.push(id),
            None => self.ways.push(Way { back, shapes: vec![id] }),
        }
    }
}

/// The shape of `old` with the `ID` `id`, and its place: the one at `at`, where nearly every shape stands as it stood, or the one `places` says, which is made when it is first asked for.
fn place_of<'a>(old: &'a ShapeList, places: &OnceCell<HashMap<u32, usize>>, at: usize, id: u32) -> Option<(usize, &'a Arc<Shape>)> {
    if let Some(shape) = old.get(at).filter(|shape| shape.id == id) {
        return Some((at, shape));
    }
    let every = || old.iter().enumerate().map(|(at, shape)| (shape.id, at)).collect();
    let at = *places.get_or_init(every).get(&id)?;
    Some((at, old.get(at)?))
}

/// The sheet of the top shape at `at` of page `page`.
fn top_sheet(page: u32, at: usize) -> SheetRef {
    SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path: u32::try_from(at).into_iter().collect() })
}

/// A length in inches as a whole number of the smallest steps told apart. The cast stops at the ends of the numbers there are.
fn key(inches: f64) -> i64 {
    (inches / SAME).round() as i64
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/canvas/glide/moves/tests.rs"]
mod tests;
