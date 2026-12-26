//! The arrow keys on guides selected alone (`docs/commands/page.md`, "Guides in the window"): one press moves them one step, in one
//! `guide.move`. A guide is not snapped by a key, as it is not by a drag.

use diacraft_engine::draw::move_lock::drag_holds;
use diacraft_engine::snap::Axis;
use serde_json::json;

use super::keys::key_step;
use crate::app::DiacraftApp;
use crate::edit::drags::guides::held_by;
use crate::edit::inch;

impl DiacraftApp {
    /// One press of an arrow key on the guides selected alone: they move one ruler tick the key's way, as a shape with no stop near does, and with Shift one screen point. A line guide
    /// goes across its own direction only. A key that moves nothing sends nothing.
    pub(super) fn nudge_guides(&mut self, page: u32, (x, y): (f64, f64), fine: bool) {
        let Some(cx) = self.cx_of(page) else { return };
        let Some(ids) = self.guides_for_key(page, x != 0.0) else { return };
        let step = key_step(&cx, x != 0.0, fine);
        // The shapes held to the one guide moved stay painted where they go until the picture shows them there.
        let held = match (ids.as_slice(), self.session.document()) {
            ([only], Some(doc)) => held_by(doc, page, *only),
            _ => Vec::new(),
        };
        let params = json!({"ids": ids, "dx": inch(x * step), "dy": inch(y * step), "page": page, "keys": true});
        if self.run_edit("guide.move", &params).is_some() && !held.is_empty() {
            self.keep_preview(page, &held);
        }
    }

    /// The guides selected that are lines along an axis or points, when a key along the horizontal axis (`horizontal`), else the vertical one, moves one of them: a line goes across
    /// its own direction only, a point both ways, and neither on an axis its move lock holds. `None` when the key moves none.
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
            let Some(across) = line.or_else(|| kept.points.iter().any(|p| p.id == id).then_some(true)) else { continue };
            takes |= across && holds.gone(id, unit) != (0.0, 0.0);
            ids.push(id);
        }
        takes.then_some(ids)
    }
}
