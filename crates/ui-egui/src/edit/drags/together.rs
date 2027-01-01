//! Shapes and guides selected together, as Select All and Select by Type leave them (`docs/commands/page.md`, "Shapes and guides selected together").
//!
//! **This is the one place that says for each act whether the guides go along** ([`Act::takes_guides`]). A command for shapes alone, such as a format or Group, takes the shapes and never
//! asks.

use diacraft_engine::snap::Axis;
use serde_json::json;

use super::gesture::Mode;
use crate::app::DiacraftApp;
use crate::edit::geom::P;
use crate::edit::{Cx, inch};

/// An act on a selection that holds shapes and guides.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Act {
    Delete,
    ArrowKeys,
    /// A drag of the shapes selected.
    Drag,
    /// Copy, Paste, Duplicate and a drag with Ctrl: the copies hold a second guide beside the shapes, by the same step.
    Copy,
    Cut,
}

impl Act {
    /// Whether the guides selected go along with the act.
    pub(crate) const fn takes_guides(self) -> bool {
        match self {
            Act::Delete => true,
            Act::ArrowKeys => true,
            Act::Drag => true,
            Act::Copy => true,
            Act::Cut => true,
        }
    }
}

impl DiacraftApp {
    /// The guides selected on the page on view when `act` takes them along: else none.
    pub(crate) fn guides_for(&mut self, act: Act) -> Vec<u32> {
        if !act.takes_guides() || self.ui.edit.selection_page() != self.current_page() {
            return Vec::new();
        }
        self.ui.edit.guides().to_vec()
    }

    /// The page and what `act` takes: the shapes selected and the guides it takes along. With guides selected alone they are all of it, and with nothing selected it is refused as
    /// [`DiacraftApp::selection_target`] refuses the command `cmd`.
    pub(crate) fn acted_on(&mut self, act: Act, cmd: &str) -> diacraft_engine::Result<(u32, Vec<u32>)> {
        let guides = self.guides_for(act);
        if self.ui.edit.selection().is_empty()
            && !guides.is_empty()
            && let Some(page) = self.current_page()
        {
            return Ok((page, guides));
        }
        let (page, mut ids) = self.selection_target(cmd)?;
        ids.extend(guides);
        Ok((page, ids))
    }

    /// The shapes `moving` of a drag and, when a drag takes them along, the guides selected: what the drag must not snap to.
    pub(in crate::edit) fn moving_with_guides(&self, moving: &[u32]) -> Vec<u32> {
        let mut ids = moving.to_vec();
        if Act::Drag.takes_guides() {
            ids.extend_from_slice(self.ui.edit.guides());
        }
        ids
    }

    /// A press on a shape, `on_selected` when it is selected already: the guides stay selected only then, and only when a drag takes them along.
    pub(in crate::edit) fn guides_at_a_press(&mut self, on_selected: bool) {
        if !(on_selected && Act::Drag.takes_guides()) {
            self.ui.edit.guides.clear();
        }
    }

    /// The release of a drag of the shapes `shapes` by `(dx, dy)` paper inches, when a drag takes the guides selected along: one `guide.move` of both. → whether it was sent in the place of the
    /// shapes' own move.
    pub(in crate::edit) fn finish_move_together(&mut self, cx: &Cx, shapes: &[u32], (dx, dy): P) -> bool {
        if !Act::Drag.takes_guides() || self.ui.edit.guides.is_empty() {
            return false;
        }
        let params = json!({"ids": self.ui.edit.guides, "shapes": shapes, "dx": inch(dx), "dy": inch(dy), "page": cx.page});
        if self.run_edit("guide.move", &params).is_some() {
            self.keep_preview(cx.page, shapes);
        }
        true
    }

    /// The guides a drag moves besides the one pressed, and how far they go: the others of several guides dragged, or with a drag of shapes those selected with them.
    pub(in crate::edit) fn group_drag(&self) -> Option<(Vec<u32>, P)> {
        let g = self.ui.edit.gesture.as_ref().filter(|g| g.active)?;
        match &g.mode {
            Mode::Guide { id, axis, at, with, .. } if !with.is_empty() => {
                let to = g.landing.guide_at?;
                let by = if *axis == Axis::X { (to - at, 0.0) } else { (0.0, to - at) };
                Some((std::iter::once(*id).chain(with.iter().copied()).collect(), by))
            }
            Mode::GuidePoint { id, at, with, .. } | Mode::SlantedGuide { id, pin: at, with, .. } if !with.is_empty() => {
                let to = g.landing.guide_point?;
                Some((std::iter::once(*id).chain(with.iter().copied()).collect(), (to.0 - at.0, to.1 - at.1)))
            }
            Mode::Move { copy: false, .. } if Act::Drag.takes_guides() && !self.ui.edit.guides.is_empty() => {
                Some((self.ui.edit.guides.clone(), g.move_delta()))
            }
            _ => None,
        }
    }
}
