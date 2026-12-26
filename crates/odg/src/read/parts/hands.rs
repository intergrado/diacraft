//! The shapes a read in parts holds until they are a part, and the hand that gives them over.

use std::sync::Arc;

use diacraft_doc::{Shape, ShapeList};

use super::finish::{Said, finish};
use super::frame::ReadFrame;
use super::taking::Weight;
use super::{ShapesPart, TakesParts};
use crate::error::{LimitKind, OdgError};
use crate::index::PageShapes;
use crate::read::Reader;

/// The shapes of a page read since the last part, and what takes the parts.
pub(super) struct Hands<'c> {
    frame: &'c ReadFrame,
    /// The items that are enough for a part.
    enough: u64,
    each: &'c mut TakesParts<'c>,
    stopped: bool,
    /// The shapes held, each with its number among those of the page.
    held: Vec<(usize, Arc<Shape>)>,
    /// What they weigh, and the items of it that stay in their outlines.
    weight: (Weight, u64),
    /// How many shapes of the page have been met.
    met: usize,
    /// How much of what the index of the page says is of the shapes handed over ([`Said`]).
    said: [usize; 3],
}

impl<'c> Hands<'c> {
    /// Gives the shapes of the file that `frame` is of to `each`, `enough` items at a time.
    pub(super) fn new(frame: &'c ReadFrame, enough: u64, each: &'c mut TakesParts<'c>) -> Hands<'c> {
        Hands { frame, enough, each, stopped: false, held: Vec::new(), weight: Default::default(), met: 0, said: [0; 3] }
    }

    pub(super) fn was_stopped(&self) -> bool {
        self.stopped
    }

    /// Takes the next shape of the page of `index`, with what it weighs and the items of it that stay in its outline, and hands over what is held once it is enough.
    pub(super) fn take(&mut self, r: &mut Reader<'_>, shape: Arc<Shape>, weight: (Weight, u64), index: &PageShapes) -> Result<(), OdgError> {
        self.held.push((self.met, shape));
        self.met = self.met.saturating_add(1);
        let (all, stays) = &mut self.weight;
        all.items = all.items.saturating_add(weight.0.items);
        all.shapes = all.shapes.saturating_add(weight.0.shapes);
        *stays = stays.saturating_add(weight.1.min(weight.0.items));
        // (What a shape holds may be said to be nothing, where most of what it cost is held for the shapes after it.)
        if all.items.max(all.shapes) >= self.enough { self.hand_over(r, index, false) } else { Ok(()) }
    }

    /// Hands over what is held of the page of `index`, whose shapes have all been taken, and the markers of the page with it.
    pub(super) fn page_ends(&mut self, r: &mut Reader<'_>, index: &PageShapes) -> Result<(), OdgError> {
        self.hand_over(r, index, true)?;
        self.met = 0;
        self.said = [0; 3];
        Ok(())
    }

    fn hand_over(&mut self, r: &mut Reader<'_>, index: &PageShapes, page_ends: bool) -> Result<(), OdgError> {
        let (weight, stays) = std::mem::take(&mut self.weight);
        r.lets_go_of(weight, stays);
        let (met, shapes): (Vec<usize>, Vec<Arc<Shape>>) = std::mem::take(&mut self.held).into_iter().unzip();
        let frame = self.frame;
        // (A master page that is a copy of another is read, and is no page.)
        let Some((page, roll)) = frame.page_of(index.source) else { return Ok(()) };
        let [stale, given, left] = self.said;
        let said = Said {
            stale: index.stale_links().get(stale..).unwrap_or_default(),
            given: index.given_alt().get(given..).unwrap_or_default(),
            left: index.left_to_master().get(left..).unwrap_or_default(),
        };
        self.said = [index.stale_links().len(), index.given_alt().len(), index.left_to_master().len()];
        let mut shapes = ShapeList::from_vec(shapes);
        finish(&mut shapes, said, frame, r.limits)?;
        let mut placed: Vec<(usize, Arc<Shape>)> =
            met.iter().zip(shapes.iter()).filter_map(|(met, shape)| Some((roll.place_of(*met)?, Arc::clone(shape)))).collect();
        if page_ends {
            placed.extend(roll.markers().iter().cloned());
        }
        if placed.is_empty() {
            return Ok(());
        }
        placed.sort_unstable_by_key(|(place, _)| *place);
        let (places, shapes): (Vec<usize>, Vec<Arc<Shape>>) = placed.into_iter().unzip();
        let part = ShapesPart { page, places, shapes: ShapeList::from_vec(shapes) };
        self.stopped = self.stopped || (self.each)(part).is_break();
        // (An error ends the read, and the caller of the read, who was asked to stop, says none.)
        if self.stopped { Err(OdgError::Limit { kind: LimitKind::Items, max: r.limits.max_items as u64 }) } else { Ok(()) }
    }
}
