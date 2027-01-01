//! One axis of the scrolling of a view: where the view is and how far a scroll bar, a key or a drag takes it.

/// Inches along one axis of the screen, growing to the right or downwards.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Axis {
    /// Where the view starts, and how much of the page it shows.
    pub(crate) view_start: f64,
    pub(crate) view_length: f64,
    /// The ends of what a bar scrolls over: the page and what lies beside it with room round them, and the view where it lies farther.
    pub(crate) low: f64,
    pub(crate) high: f64,
}

impl Axis {
    /// The axis of a view from `view.0` that is `view.1` long, over content from `content.0` to `content.1`. The room beside the content is `page_room`, and never less than half a
    /// view. A view that lies farther than the room stays in the range. A number that is none gives a range with nothing to scroll.
    pub(crate) fn of(view: (f64, f64), content: (f64, f64), page_room: f64) -> Axis {
        let (start, length) = view;
        let none = Axis { view_start: 0.0, view_length: 1.0, low: 0.0, high: 1.0 };
        if ![start, length, content.0, content.1, page_room].iter().all(|v| v.is_finite()) || length <= 0.0 {
            return none;
        }
        let room = page_room.max(length / 2.0);
        let low = (content.0.min(content.1) - room).min(start);
        let high = (content.0.max(content.1) + room).max(start + length);
        if low.is_finite() && high.is_finite() && high > low { Axis { view_start: start, view_length: length, low, high } } else { none }
    }

    /// How far the view can go from one end of the range to the other.
    pub(crate) fn travel(&self) -> f64 {
        (self.high - self.low - self.view_length).max(0.0)
    }

    /// How far of a move `by` the view goes: up to the end of the range and no farther.
    pub(crate) fn step(&self, by: f64) -> f64 {
        if !by.is_finite() {
            return 0.0;
        }
        if by > 0.0 { by.min((self.high - self.view_start - self.view_length).max(0.0)) } else { by.max((self.low - self.view_start).min(0.0)) }
    }

    /// Where the view is along its travel, from 0 at the start of the range to 1 at its end.
    pub(crate) fn fraction(&self) -> f64 {
        let travel = self.travel();
        if travel > 0.0 { ((self.view_start - self.low) / travel).clamp(0.0, 1.0) } else { 0.0 }
    }

    /// Where the view starts at `fraction` of its travel.
    pub(crate) fn start_at(&self, fraction: f64) -> f64 {
        let fraction = if fraction.is_finite() { fraction.clamp(0.0, 1.0) } else { 0.0 };
        self.low + fraction * self.travel()
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/canvas/scroll/axis/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/canvas/scroll/axis/kani_proofs.rs"]
mod kani_proofs;
