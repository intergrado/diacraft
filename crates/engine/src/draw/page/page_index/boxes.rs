//! The box round what holds a sheet of the page, kept for each chunk of a page's shapes that was read, so that a page which may lose the sheets at its edges is
//! asked without a walk of its shapes.

use std::collections::HashMap;
use std::sync::{Arc, Weak};

use diacraft_doc::{Document, Master, Shape, ShapeList, Style};
use diacraft_sheetxml::model::cost::law_bytes;

use crate::draw::page_fit::Span;
use crate::memory::Hold;

use super::LOOK_AT;

/// The boxes of the chunks read, by the address of the chunk. What an [`Entry`](super::Entry) says of its chunk holds here too: a chunk that a `Weak` watches is never changed in place.
///
/// A box hangs on the cells of the shapes, on the styles and the masters they inherit from, and on the drawing units a paper inch is: with other styles or masters every box is let go of, and
/// each box keeps the units it was read with. A chunk whose reading worked a formula out is not kept, since that may read any cell of the drawing.
#[derive(Debug, Default)]
pub(super) struct Boxes {
    kept: HashMap<usize, KeptBox>,
    styles: List<Style>,
    masters: List<Master>,
    /// The entries at which those of chunks that are gone are looked for next.
    look_at: usize,
    /// What the boxes hold, published to the process's ledger; none for an index that lives for one question.
    hold: Option<Hold>,
}

/// The box of one chunk.
#[derive(Debug)]
struct KeptBox {
    chunk: Weak<Vec<Arc<Shape>>>,
    units: f64,
    span: Span,
}

/// The chunks of the list a document holds its styles or its masters in.
type Chunks<T> = Vec<Arc<Vec<Arc<T>>>>;

/// Such a list, watched.
type List<T> = Weak<Chunks<T>>;

impl Boxes {
    /// The boxes of an index kept between questions.
    pub(super) fn kept() -> Boxes {
        Boxes { hold: Some(Hold::new(0)), ..Boxes::default() }
    }

    /// What the boxes hold, as published.
    pub(super) fn held_bytes(&self) -> u64 {
        self.hold.as_ref().map_or(0, Hold::bytes)
    }

    /// The box kept of each chunk of `list`, a page's of `doc`, at `units` drawing units to a paper inch; `None` for a chunk of which none is.
    pub(super) fn of(&mut self, doc: &Document, list: &ShapeList, units: f64) -> Vec<Option<Span>> {
        self.follow(doc);
        let kept = |chunk: &Arc<Vec<Arc<Shape>>>| {
            let kept = self.kept.get(&address(chunk))?;
            (kept.chunk.as_ptr() == Arc::as_ptr(chunk) && kept.units.to_bits() == units.to_bits()).then_some(kept.span)
        };
        list.chunk_arcs().iter().map(kept).collect()
    }

    /// Keeps the boxes `read` of chunks of `list`, each with the place of its chunk.
    pub(super) fn keep(&mut self, doc: &Document, list: &ShapeList, units: f64, read: &[(usize, Span)]) {
        if read.is_empty() {
            return;
        }
        self.follow(doc);
        for (at, span) in read {
            let Some(chunk) = list.chunk_arcs().get(*at) else { continue };
            self.kept.insert(address(chunk), KeptBox { chunk: Arc::downgrade(chunk), units, span: *span });
        }
        if self.kept.len() >= self.look_at.max(LOOK_AT) {
            self.kept.retain(|_, kept| kept.chunk.strong_count() > 0);
            self.look_at = self.kept.len().saturating_mul(2);
        }
        self.publish();
    }

    /// Lets every box go when the shapes of `doc` inherit from other styles or masters than those the boxes were read with.
    fn follow(&mut self, doc: &Document) {
        let (styles, masters) = (list_of(doc.styles.top_arc()), list_of(doc.masters.top_arc()));
        if !(self.styles.ptr_eq(&styles) && self.masters.ptr_eq(&masters)) {
            self.kept.clear();
            (self.styles, self.masters) = (styles, masters);
        }
    }

    /// Publishes what the table and the headers of the chunks that it keeps from being freed take.
    fn publish(&self) {
        const COUNTS: usize = 2 * size_of::<usize>();
        const HEADER: usize = law_bytes(COUNTS + size_of::<Vec<Arc<Shape>>>());
        let Some(hold) = &self.hold else { return };
        let buckets = self.kept.capacity().checked_next_power_of_two().unwrap_or(usize::MAX);
        let table = law_bytes(buckets.saturating_mul(size_of::<(usize, KeptBox)>() + 1).saturating_add(32));
        hold.set(table.saturating_add(self.kept.len().saturating_mul(HEADER)) as u64);
    }
}

/// Where a chunk is: no other chunk is there while a `Weak` to it lives.
fn address(chunk: &Arc<Vec<Arc<Shape>>>) -> usize {
    Arc::as_ptr(chunk) as usize
}

fn list_of<T>(list: Option<&Arc<Chunks<T>>>) -> List<T> {
    list.map_or_else(Weak::new, Arc::downgrade)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/page/page_index/boxes/tests.rs"]
mod tests;
