//! One direction of the sheets of a page with Auto Size on, in drawing units: how many sheets a length takes and what is left of a length when the empty ones go.

use diacraft_render::print::{SHEET_TOLERANCE, Way};

use crate::draw::route::P;

use super::EDGE;

/// The sheets of a page across, or down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct SheetWay {
    /// How much further along the page each sheet starts: the paper less its two margins.
    pub(super) step: f64,
    /// The two margins together: `n` sheets hold `n` steps and these.
    margins: f64,
    /// How far past its last whole sheet a page may reach and still take no further one.
    slack: f64,
}

impl SheetWay {
    /// The sheets of `way`, printed at `scale`, on a page of `k` drawing units to a paper inch. `None` for numbers that no sheet has.
    pub(super) fn of(way: Way, scale: f64, k: f64) -> Option<SheetWay> {
        let on_page = |inches: f64| inches / scale * k;
        let found = SheetWay { step: on_page(way.step()), margins: on_page(way.near + way.far), slack: on_page(SHEET_TOLERANCE) };
        (found.step.is_finite() && found.step > 0.0 && found.margins.is_finite() && found.slack.is_finite()).then_some(found)
    }

    /// The fewest sheets that hold a length of `reach`: a whole number, at least one.
    fn sheets(self, reach: f64) -> f64 {
        ((reach - self.margins - EDGE) / self.step).ceil().max(1.0)
    }

    /// The length that `sheets` sheets hold together.
    fn held_by(self, sheets: f64) -> f64 {
        sheets * self.step + self.margins
    }

    /// How much of a page `length` long something from the low to the high end of `held`, or nothing, takes: counted from the page's low end, and from its high end. Nothing takes 1, the one sheet
    /// that every page has.
    pub(super) fn taken(self, held: Option<P>, length: f64) -> P {
        held.map_or((1.0, 1.0), |(low, high)| (self.taken_to(high, length), self.taken_to(length - low, length)))
    }

    /// The sheets that hold a length of `reach`, and those that cannot come off a page `length` long as it is without cutting into `reach`. The second tells no more than the first of a page of whole
    /// sheets. Of a page that grew from less than a sheet it tells what the growth was for.
    fn taken_to(self, reach: f64, length: f64) -> f64 {
        let others = self.sheets(length - self.slack) - 1.0;
        let first = length - others * self.step;
        let free = ((length - reach.max(first) + EDGE) / self.step).floor();
        self.sheets(reach) + others - free
    }

    /// What is left of a page `length` long when the sheets past `reach` go, or `None` when none does: as many whole sheets as hold `reach`. A page whose size was no count of whole sheets
    /// before it grew by some comes back to that size where that holds `reach` too and is no longer.
    fn without_past(self, length: f64, reach: f64) -> Option<f64> {
        let need = self.sheets(reach);
        if need >= self.sheets(length - self.slack) {
            return None;
        }
        let whole = self.held_by(need);
        let least = reach.max(self.held_by(1.0));
        let by_steps = length - ((length - least + EDGE) / self.step).floor() * self.step;
        Some(if by_steps <= whole + self.slack { by_steps } else { whole })
    }

    /// What is left of a page `length` long that holds something from the low to the high end of `held`, or nothing, when the sheets at its ends that hold nothing go: its length, and how far what is
    /// on it is carried, which is 0 or less. The sheets at the high end go first and carry nothing; those at the low end go only where the page `carries`. `None` when no sheet goes.
    pub(super) fn trimmed(self, length: f64, held: Option<P>, carries: bool) -> Option<P> {
        let Some((low, high)) = held else { return self.without_past(length, 0.0).map(|left| (left, 0.0)) };
        let far = self.without_past(length, high);
        let kept = far.unwrap_or(length);
        match self.without_past(kept, kept - low).filter(|_| carries) {
            Some(near) => Some((near, near - kept)),
            None => far.map(|left| (left, 0.0)),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/page/page_fit/sheet_way/tests.rs"]
mod tests;
