//! Where the button of an action tag stands by its point: a square of [`SIDE`] points at every zoom, upright, seated by `XJustify` and
//! `YJustify`. The screen's `y` runs down.

use egui::{Pos2, Rect, pos2, vec2};

/// The side of the button, at every zoom, in points.
pub(crate) const SIDE: f32 = 20.0;

/// The most buttons a button of the page's moves aside past.
const MAX_STEPS: usize = 64;

/// The button of a tag whose point is at `point` of the screen. `XJustify` 0 puts the button wholly left of the point, 1 across its middle, 2 wholly right of it. `YJustify` 0 puts it
/// wholly above the point, 1 across its middle, 2 wholly below it. Any other value is 0.
pub(crate) fn seat(point: Pos2, x_justify: u8, y_justify: u8) -> Rect {
    let x = match x_justify {
        1 => -SIDE * 0.5,
        2 => 0.0,
        _ => -SIDE,
    };
    let y = match y_justify {
        1 => -SIDE * 0.5,
        2 => 0.0,
        _ => -SIDE,
    };
    Rect::from_min_size(pos2(point.x + x, point.y + y), vec2(SIDE, SIDE))
}

/// Whether the point `at` of a page of `size`, in inches, is one a tag of the page may stand at: on the paper, or within one paper's width or height beside it.
pub(crate) fn has_place(at: (f64, f64), size: (f64, f64)) -> bool {
    let near = |x: f64, length: f64| x.is_finite() && x >= -length && x <= 2.0 * length;
    near(at.0, size.0) && near(at.1, size.1)
}

/// `rect`, moved right by whole buttons until its middle lies in none of `taken`: a button that lay on another could not be pressed.
pub(crate) fn clear_of(mut rect: Rect, taken: &[Rect]) -> Rect {
    for _ in 0..MAX_STEPS {
        let middle = rect.center();
        let lies_on = |other: &Rect| (middle.x - other.center().x).abs() < SIDE * 0.5 && (middle.y - other.center().y).abs() < SIDE * 0.5;
        if !taken.iter().any(lies_on) {
            break;
        }
        rect = rect.translate(vec2(SIDE, 0.0));
    }
    rect
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/action_tags/seat/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/edit/action_tags/seat/kani_proofs.rs"]
mod kani_proofs;
