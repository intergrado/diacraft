//! How the header of a pane stands: over its body, or upright beside it.

use egui::{Rect, pos2, vec2};

use super::Side;
use crate::panes::HEAD_H;

/// The width of an upright header, in points.
pub(in crate::panes) const UPRIGHT_W: f32 = 24.0;

/// How the header of a pane stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::panes) enum Form {
    /// Over the body, with the title from the left: in a floating pane and at the right of the drawing.
    Over,
    /// Along the left edge, with the title running up: at every other side of the drawing.
    Beside,
}

impl Form {
    /// The form of a pane docked at `side`.
    pub(in crate::panes) const fn at(side: Side) -> Form {
        if matches!(side, Side::Right) { Form::Over } else { Form::Beside }
    }

    /// The header and the body of a pane in `rect`, over `tabs` points for the tab row of a space that holds several panes.
    pub(in crate::panes) fn parts(self, rect: Rect, tabs: f32) -> (Rect, Rect) {
        let bottom = rect.bottom() - tabs;
        match self {
            Form::Over => {
                let head = Rect::from_min_size(rect.min, vec2(rect.width(), HEAD_H));
                (head, Rect::from_min_max(pos2(rect.left(), head.bottom()), pos2(rect.right(), bottom.max(head.bottom()))))
            }
            Form::Beside => {
                let across = rect.left() + UPRIGHT_W.min(rect.width());
                let bottom = bottom.max(rect.top());
                (Rect::from_min_max(rect.min, pos2(across, bottom)), Rect::from_min_max(pos2(across, rect.top()), pos2(rect.right(), bottom)))
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/dock/form/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/panes/dock/form/kani_proofs.rs"]
mod kani_proofs;
