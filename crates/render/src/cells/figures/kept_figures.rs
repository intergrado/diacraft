//! The figures that one reading found, kept for the next shape that asks for them.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::ShapeRef;

use super::{Figures, MAX_MEMBERS, MAX_ROWS};
use crate::cells::read::Cx;

/// The most members and rows that are kept, together: those of one shape at the least.
const MAX_KEPT: usize = MAX_MEMBERS + MAX_ROWS;

/// The most members and rows that one reading finds: some 30,000 groups of ten members with five rows each.
const MAX_FOUND: usize = 2_000_000;

/// The figures of the shapes that a reading asked for last.
#[derive(Default)]
pub(crate) struct KeptFigures {
    kept: RefCell<HashMap<ShapeRef, Arc<Figures>>>,
    /// The members and rows of those.
    held: Cell<usize>,
    /// The members and rows of all that were found.
    found: Cell<usize>,
}

impl KeptFigures {
    /// What the shape at `outermost`, which stands on a page or a master itself, and its members paint, on the page. `None` once the reading has found as many as it may.
    pub(crate) fn of(&self, cx: &Cx<'_, '_>, outermost: &ShapeRef) -> Option<Arc<Figures>> {
        // Each borrow ends in the statement that takes it: none is open while cells are read.
        let known = self.kept.borrow().get(outermost).cloned();
        if known.is_some() || self.ran_out() {
            return known;
        }
        let figures = Arc::new(Figures::of(cx, outermost));
        self.found.set(self.found.get().saturating_add(figures.weight));
        let mut kept = self.kept.borrow_mut();
        if self.held.get().saturating_add(figures.weight) > MAX_KEPT {
            kept.clear();
            self.held.set(0);
        }
        self.held.set(self.held.get().saturating_add(figures.weight));
        kept.insert(outermost.clone(), Arc::clone(&figures));
        Some(figures)
    }

    /// Whether the reading has found as many as it may.
    pub(crate) fn ran_out(&self) -> bool {
        self.found.get() >= MAX_FOUND
    }
}
