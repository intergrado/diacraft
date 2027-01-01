//! What a press in the picture takes hold of: the inside of the blue box, one of its corners or sides, or, beside it and where no box shows, a box to draw.

use egui::{CursorIcon, Pos2, Rect, Vec2, vec2};

use super::corners;
use super::side::Side;

/// What a drag in the picture has hold of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::panes) enum Grab {
    /// The inside of the box: the view moves, by where in the box it was taken from its middle.
    Move(Vec2),
    /// A corner of the box: the view zooms about its middle.
    Corner,
    /// A side of the box, taken that far from it: the box is sized about the middle of the opposite side.
    Side(Side, f32),
    /// Beside the box, or where no box shows: the box drawn from the press.
    Draw(Pos2),
}

impl Grab {
    /// What a press at `p` takes hold of, `shown` being the box and `thumb` the picture. A corner or a side is reached `reach` points to either way,
    /// but never more than a quarter of the box inward, so that the middle of a small box still moves it.
    pub(in crate::panes) fn at(shown: Rect, thumb: Rect, p: Pos2, reach: f32) -> Grab {
        if !shows(shown, thumb) {
            return Grab::Draw(p);
        }
        let inner = shown.shrink2(vec2(reach.min(shown.width() / 4.0), reach.min(shown.height() / 4.0)));
        if inner.contains(p) {
            return Grab::Move(p - shown.center());
        }
        if let Some(side) = Side::ALL.into_iter().find(|side| side.reaches_middle(shown, p, reach)) {
            return Grab::Side(side, side.of(p) - side.place(shown));
        }
        if corners(shown).iter().any(|c| c.distance(p) <= reach) {
            return Grab::Corner;
        }
        if let Some(side) = Side::ALL.into_iter().find(|side| side.reaches(shown, p, reach)) {
            return Grab::Side(side, side.of(p) - side.place(shown));
        }
        // A press inside the box holds it where it was pressed; one beside it draws a new box from there.
        if shown.contains(p) { Grab::Move(p - shown.center()) } else { Grab::Draw(p) }
    }

    /// The pointer over what it would take hold of.
    pub(in crate::panes) fn cursor(self) -> CursorIcon {
        match self {
            Grab::Corner => CursorIcon::ResizeNwSe,
            Grab::Side(side, _) if side.upright() => CursorIcon::ResizeHorizontal,
            Grab::Side(..) => CursorIcon::ResizeVertical,
            Grab::Draw(_) => CursorIcon::Crosshair,
            Grab::Move(_) => CursorIcon::Grab,
        }
    }

    /// Whether a click here (no drag) centres the view: inside the box, beside it, or where no box shows. A click on a side or a corner does nothing.
    pub(in crate::panes) fn takes_click(self) -> bool {
        matches!(self, Grab::Move(_) | Grab::Draw(_))
    }
}

/// Whether a side of the box can be seen in the picture: not for a box wholly off it, nor for one larger than it on every side.
fn shows(shown: Rect, thumb: Rect) -> bool {
    let around = shown.left() < thumb.left() && shown.top() < thumb.top() && shown.right() > thumb.right() && shown.bottom() > thumb.bottom();
    shown.intersects(thumb) && !around
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/pan_zoom/grab/tests.rs"]
mod tests;
