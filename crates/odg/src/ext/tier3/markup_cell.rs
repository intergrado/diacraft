//! What the markup of a shape says of a cell, by the styles that say it.

/// What the markup of a shape says of a cell that one attribute stands for, as fingerprints. **The style above a shape is no part of what the shape's own attribute says**: a read makes no cell of a value that the style above
/// gives as well, and a shape may get another style above it, so what is left for a cell of the shape's own does not tell what its attribute says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MarkupCell<T> {
    /// What the shape's own style says of it, or that it says nothing.
    pub own: T,
    /// What the shape shows of it by its own style and those above.
    shown: T,
    /// What a read is left with for a cell of the shape's own.
    left: T,
    /// Whether the shape's own style says it.
    is_own: bool,
}

impl<T: Copy + PartialEq> MarkupCell<T> {
    /// `is_own` says that the shape's own style says the cell, and `nothing` is the fingerprint of none.
    pub(crate) fn new(shown: T, left: T, is_own: bool, nothing: T) -> MarkupCell<T> {
        MarkupCell { own: if is_own { shown } else { nothing }, shown, left, is_own }
    }

    /// What is said of a cell that no style above the shape is asked for.
    pub(crate) fn alone(said: T) -> MarkupCell<T> {
        MarkupCell::whole(said, true)
    }

    /// What the shape's own style and those above it say together of a cell that is stamped by the whole of it. `is_own` says that the shape's own style says the cell.
    pub(crate) fn whole(said: T, is_own: bool) -> MarkupCell<T> {
        MarkupCell { own: said, shown: said, left: said, is_own }
    }

    /// The stamp for the cell now, whose stamp was `was`: of what the shape's own style says. One whose attribute another program moved to the style above keeps the stamp it had, so that it goes when that style says
    /// another value.
    pub(crate) fn stamp(&self, was: Option<T>) -> T {
        if was == Some(self.shown) { self.shown } else { self.own }
    }

    /// Whether the markup still says what it did when `stamp` was made. Another program may leave out an attribute that the style above gives as well, and then the shape shows what it did. **A file may hold a stamp of nothing for
    /// an attribute that says what the style above does**, so it holds while nothing is left for a cell.
    pub(crate) fn holds(&self, stamp: T) -> bool {
        stamp == self.shown || stamp == self.left
    }

    pub(crate) fn is_shown(&self, said: T) -> bool {
        self.shown == said
    }

    /// Whether the shape shows what a style above its own says, or nothing.
    pub(crate) fn is_from_above(&self) -> bool {
        !self.is_own
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/tier3/markup_cell/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/odg/src/ext/tier3/markup_cell/kani_proofs.rs"]
mod kani_proofs;
