//! A side of the blue box: where it lies, how far a press reaches it, and which side of the drawing area stays when it is dragged.

use egui::{Pos2, Rect, Vec2, vec2};

/// One of the four sides of the box. A side dragged sizes the box, which keeps the shape of the drawing area, about the middle of the side opposite it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::panes) enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

impl Side {
    pub(in crate::panes) const ALL: [Side; 4] = [Side::Left, Side::Right, Side::Top, Side::Bottom];

    /// Whether this side is upright, so that it goes across and not up and down.
    pub(in crate::panes) fn upright(self) -> bool {
        matches!(self, Side::Left | Side::Right)
    }

    /// Where this side of `r` lies, across for an upright side and down for a level one.
    pub(in crate::panes) fn place(self, r: Rect) -> f32 {
        match self {
            Side::Left => r.left(),
            Side::Right => r.right(),
            Side::Top => r.top(),
            Side::Bottom => r.bottom(),
        }
    }

    /// The part of `p` this side goes along: across for an upright side, down for a level one.
    pub(in crate::panes) fn of(self, p: Pos2) -> f32 {
        if self.upright() { p.x } else { p.y }
    }

    /// The box's half size when this side of `r` stands at `at`: the width or the height across to the opposite side, never less than a hair (a side
    /// dragged past the opposite one stops there, at the top of the range).
    pub(in crate::panes) fn half_of(self, r: Rect, at: f32) -> Vec2 {
        let opposite = self.opposite().place(r);
        let outward = if matches!(self, Side::Left | Side::Top) { opposite - at } else { at - opposite };
        let half = outward.max(0.001) / 2.0;
        if self.upright() { vec2(half, 0.0) } else { vec2(0.0, half) }
    }

    /// The point of the drawing area `area` that a drag of this side keeps: the middle of the area's side opposite it.
    pub(in crate::panes) fn anchor(self, area: Rect) -> Pos2 {
        match self {
            Side::Left => area.right_center(),
            Side::Right => area.left_center(),
            Side::Top => area.center_bottom(),
            Side::Bottom => area.center_top(),
        }
    }

    /// Whether `p` is within `reach` of the side's line, beside the middle half of it (a small box's sides keep their middles from its corners).
    pub(in crate::panes) fn reaches_middle(self, r: Rect, p: Pos2, reach: f32) -> bool {
        let (along, middle, length) = if self.upright() { (p.y, r.center().y, r.height()) } else { (p.x, r.center().x, r.width()) };
        (self.of(p) - self.place(r)).abs() <= reach && (along - middle).abs() <= length / 4.0
    }

    /// Whether `p` is within `reach` of the side, anywhere along it.
    pub(in crate::panes) fn reaches(self, r: Rect, p: Pos2, reach: f32) -> bool {
        let (along, from, to) = if self.upright() { (p.y, r.top(), r.bottom()) } else { (p.x, r.left(), r.right()) };
        let past = (from - along).max(along - to).max(0.0);
        (self.of(p) - self.place(r)).hypot(past) <= reach
    }

    fn opposite(self) -> Side {
        match self {
            Side::Left => Side::Right,
            Side::Right => Side::Left,
            Side::Top => Side::Bottom,
            Side::Bottom => Side::Top,
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/pan_zoom/side/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/panes/pan_zoom/side/kani_proofs.rs"]
mod kani_proofs;
