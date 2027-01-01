//! The stems of the lifelines a page's connectors end on, each found once.

use std::collections::{HashMap, HashSet};

use super::super::super::outline;
use super::{Mapper, NamedFigure, Node};
use crate::draw::route::P;

/// How near an end must be to the place draw.io gives it for its place to be left to draw.io, in px.
const AGAIN: f64 = 0.5;

/// The stems of the lifelines a page's connectors end on, each found once.
#[derive(Default)]
pub(in crate::draw::copy::diagram_copy) struct Stems {
    /// The cell ids of the groups whose outline goes to a front cell: their own cell is a plain group, with no stem.
    pub(in crate::draw::copy::diagram_copy) fronted: HashSet<String>,
    /// The stem of each shape asked for, on the page in px.
    found: HashMap<u32, Option<[P; 2]>>,
}

impl Mapper<'_, '_> {
    /// Whether draw.io, and the reader, put an end that floats on the shape `id` at `at` again, when `next` is the point of the route beside it (both page px): the shape is written as a lifeline whose
    /// stem is its perimeter, and the stem's point nearest to `next` is there.
    pub(in crate::draw::copy::diagram_copy) fn stem_puts_again(&mut self, id: u32, at: P, next: P) -> bool {
        let Some([from, to]) = self.stem_of(id) else { return false };
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let share = ((next.0 - from.0) * dx + (next.1 - from.1) * dy) / (dx * dx + dy * dy);
        let share = if share.is_finite() { share.clamp(0.0, 1.0) } else { 0.0 };
        (from.0 + dx * share - at.0).hypot(from.1 + dy * share - at.1) <= AGAIN
    }

    /// The stem of the shape `id` on the page, in px; `None` for a shape whose cell has none.
    fn stem_of(&mut self, id: u32) -> Option<[P; 2]> {
        if let Some(held) = self.stems.found.get(&id) {
            return *held;
        }
        let found = self.find_stem(id);
        self.stems.found.insert(id, found);
        found
    }

    fn find_stem(&self, id: u32) -> Option<[P; 2]> {
        if self.ids.get(&id).is_none_or(|cell| self.stems.fronted.contains(cell)) {
            return None;
        }
        let node = Node::of(self.refs.get(&id)?.clone());
        let sheet = node.sheet();
        let shape = self.reader.resolver().shape(node.at())?;
        // Most shapes are left here, before their outline is read.
        super::figure::own_outline(&super::user_text(self.reader, &sheet, "drawio_shape")?).filter(|row| row.key == "umlLifeline")?;
        let (sections, cut) = outline::shown_for(self.reader, &sheet, self.rows, self.is_hidden(&sheet));
        let stem = NamedFigure::of(self, &node, &sheet, shape, (sections.as_slice(), cut))?.upright_stem()?;
        Some(stem.map(|p| self.px(node.to_page(self.reader, p), (0.0, 0.0))))
    }
}
