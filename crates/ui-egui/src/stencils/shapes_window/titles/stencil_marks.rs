//! The mark of a stencil with changes that are not saved: a small pencil in the accent colour at the right of its title row,
//! and words in the row's accessible name. A stencil open to read only never has one.

use diacraft_i18n::tl;
use egui::{Painter, Rect, pos2, vec2};

use crate::stencils::StencilInfo;
use crate::window::icons::{self, Base, Icon};
use crate::window::theme::Tokens;

/// The side of the pencil, and the room between it and the row's right edge, in points.
const SIDE: f32 = 14.0;
const GAP: f32 = 6.0;

/// The row's accessible name.
pub(super) fn row_name(stencil: &StencilInfo) -> String {
    if stencil.unsaved { tl!("{name}, not saved").replace("{name}", stencil.shown_name()) } else { stencil.shown_name().to_owned() }
}

/// Paints the pencil in the row `r` of a changed stencil. → where it stands.
pub(super) fn paint(painter: &Painter, t: &Tokens, r: Rect, stencil: &StencilInfo) -> Option<Rect> {
    if !stencil.unsaved {
        return None;
    }
    let at = Rect::from_center_size(pos2(r.right() - GAP - SIDE / 2.0, r.center().y), vec2(SIDE, SIDE));
    let ink = Tokens { icon_ink: t.accent, icon_accent: t.accent, ..*t };
    icons::paint(painter, at, Icon::of(Base::Pencil), &ink, true);
    Some(at)
}
