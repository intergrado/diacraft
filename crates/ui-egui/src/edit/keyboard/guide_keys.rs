//! The arrow keys on guides selected, alone or with shapes (`docs/commands/page.md`, "Guides in the window"): one press moves them one step, in one
//! `guide.move`, which takes the shapes selected with them by the same step. A guide is not snapped by a key, as it is not by a drag.

use diacraft_engine::draw::move_lock::drag_holds;
use diacraft_engine::snap::Axis;
use diacraft_engine::snap::hold::followers;
use serde_json::json;

use super::keys::key_step;
use crate::app::DiacraftApp;
use crate::canvas::view::POINTS_PER_INCH;
use crate::edit::inch;

/// How far an arrow key moves a guide that is neither level nor upright, in paper inches, from each zoom on (read at these six; between two of them the lower one's, and under
/// the first the first's).
const SLANTED_STEPS: [(f64, f64); 6] =
    [(0.5, 1.0 / 60.0), (0.75, 1.0 / 88.0), (1.0, 1.0 / 48.0), (1.5, 3.0 / 176.0), (2.0, 1.0 / 48.0), (4.0, 1.0 / 960.0)];

/// How near a zoom is to one of the six to be it.
const SAME_ZOOM: f64 = 1.0e-6;

impl DiacraftApp {
    /// One press of an arrow key on the guides selected alone: they move one ruler tick the key's way, as a shape with no stop near does, and with Shift one screen point. A line guide
    /// goes across its own direction only, and one that is neither level nor upright goes the key's way by a step of its own ([`slanted_step`]) when no other guide is selected with it. A key that
    /// moves nothing sends nothing.
    pub(super) fn nudge_guides(&mut self, page: u32, (x, y): (f64, f64), fine: bool) {
        let Some(cx) = self.cx_of(page) else { return };
        let Some(ids) = self.guides_for_key(page, x != 0.0) else { return };
        let all_slanted = self.kept_page(page).is_some_and(|kept| ids.iter().all(|id| kept.slanted.iter().any(|g| g.id == *id)));
        let step = if all_slanted && !fine { slanted_step(cx.view.scale() / POINTS_PER_INCH) } else { key_step(&cx, self.scaling(), x != 0.0, fine) };
        // The shapes held to the one guide moved stay painted where they go until the picture shows them there.
        let held = match (ids.as_slice(), self.session.document()) {
            ([only], Some(doc)) => followers(doc, page, *only),
            _ => Vec::new(),
        };
        let params = json!({"ids": ids, "dx": inch(x * step), "dy": inch(y * step), "page": page, "keys": true});
        if self.run_edit("guide.move", &params).is_some() && !held.is_empty() {
            self.keep_preview(page, &held);
        }
    }

    /// One press of an arrow key with shapes and guides selected: both go one step, in one `guide.move` with `shapes`, and a shape held to a guide that moves goes with it once. The step is a
    /// tick of the ruler (a screen point with Shift), and the shapes are not snapped, as the places they would snap to move too. `false` when no guide selected moves that way: the key then
    /// moves the shapes as it does without guides.
    pub(super) fn nudge_together(&mut self, page: u32, (x, y): (f64, f64), fine: bool) -> bool {
        let Some(cx) = self.cx_of(page) else { return false };
        let Some(guides) = self.guides_for_key(page, x != 0.0) else { return false };
        let step = key_step(&cx, self.scaling(), x != 0.0, fine);
        let shapes = self.ui.edit.selection.clone();
        let params = json!({"ids": guides, "shapes": shapes, "dx": inch(x * step), "dy": inch(y * step), "page": page, "keys": true});
        if self.run_edit("guide.move", &params).is_some() {
            self.keep_preview(page, &shapes);
        }
        true
    }

    /// The guides selected, when a key along the horizontal axis (`horizontal`), else the vertical one, moves one of them: a level or an upright line goes across its own direction only, a
    /// point and any other line both ways, and none on an axis its move lock holds. `None` when the key moves none.
    fn guides_for_key(&mut self, page: u32, horizontal: bool) -> Option<Vec<u32>> {
        if !self.ensure_snap_page(page) {
            return None;
        }
        let selected = self.ui.edit.guides.clone();
        let holds = drag_holds(self.session.document()?, page, &selected).ok()?;
        let kept = self.kept_page(page)?;
        let unit = if horizontal { (1.0, 0.0) } else { (0.0, 1.0) };
        let (mut ids, mut takes) = (Vec::with_capacity(selected.len()), false);
        for id in selected {
            let line = kept.guides.iter().find(|g| g.id == id).map(|g| (g.axis == Axis::X) == horizontal);
            let Some(across) = line.or_else(|| (kept.points.iter().any(|p| p.id == id) || kept.slanted.iter().any(|g| g.id == id)).then_some(true))
            else {
                continue;
            };
            takes |= across && holds.gone(id, unit) != (0.0, 0.0);
            ids.push(id);
        }
        takes.then_some(ids)
    }
}

/// The step of an arrow key for a guide that is neither level nor upright at `zoom` (1 at 100 %), in paper inches.
fn slanted_step(zoom: f64) -> f64 {
    let [(_, first), ..] = SLANTED_STEPS;
    SLANTED_STEPS.iter().rev().find(|(from, _)| zoom >= from - SAME_ZOOM).map_or(first, |(_, step)| *step)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/keyboard/guide_keys/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/edit/keyboard/guide_keys/kani_proofs.rs"]
mod kani_proofs;
