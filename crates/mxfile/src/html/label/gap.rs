//! The gap between two lines of words that the blocks ending and beginning there give (S-R62).

use super::room::MOST_PX;

/// The spaces since the last words: the margins that go through one another, and what a padding, a line or the side of a cell has closed off.
#[derive(Debug, Default)]
pub(super) struct Gap {
    closed: f64,
    /// The largest of the positive spaces that go through one another, and the least of the negative ones.
    most: f64,
    least: f64,
}

impl Gap {
    /// A margin, which goes through the ones beside it.
    pub(super) fn margin(&mut self, px: f64) {
        if !px.is_finite() {
            return;
        }
        self.most = self.most.max(px).min(MOST_PX);
        self.least = self.least.min(px).max(-MOST_PX);
    }

    /// A padding: added, and it ends what goes through, when it is not 0.
    pub(super) fn padding(&mut self, px: f64) {
        if px != 0.0 {
            self.wall(px);
        }
    }

    /// Ends what goes through and adds `px`: a padding, the side of a table's cell or a line.
    pub(super) fn wall(&mut self, px: f64) {
        let px = if px.is_finite() { px } else { 0.0 };
        self.closed = (self.closed + self.most + self.least + px).clamp(-MOST_PX, MOST_PX);
        self.most = 0.0;
        self.least = 0.0;
    }

    /// The whole gap, at least 0, and a new one begins.
    pub(super) fn take(&mut self) -> f64 {
        let total = (self.closed + self.most + self.least).clamp(0.0, MOST_PX);
        *self = Gap::default();
        total
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/html/label/gap/tests.rs"]
mod tests;
