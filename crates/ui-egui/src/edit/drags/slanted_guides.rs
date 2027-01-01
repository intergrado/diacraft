//! Guides that are neither level nor upright, in the window (`docs/commands/page.md`, "Guides in the window"): drawn across the drawing area through their pin,
//! selected by a click anywhere on the line, with no handle, and moved by a drag, which puts the pin where it is let go.

use diacraft_engine::snap::SlantedGuide;
use egui::{Painter, Rect, Stroke, vec2};

use super::guides::{HALO, LINE, SELECTED, paint_tag, point_words};
use crate::app::DiacraftApp;
use crate::edit::geom::P;
use crate::edit::{Cx, HIT_REACH};
use crate::window::theme::Tokens;

/// The most guides along no axis drawn in a frame (the snap reads at most 1,000 guides in all).
const MAX_DRAWN: usize = 256;

impl DiacraftApp {
    /// The guides of the kept page that lie along no axis.
    pub(super) fn slanted_now(&self, page: u32) -> &[SlantedGuide] {
        self.kept_page(page).map_or(&[], |kept| &kept.slanted)
    }

    /// The guide along no axis whose line `p` is within reach of (the nearest), and how far from it `p` is, when guides show.
    pub(super) fn slanted_hit(&self, cx: &Cx, p: P) -> Option<(f64, SlantedGuide)> {
        if !self.ui.show_guides {
            return None;
        }
        let reach = cx.reach(HIT_REACH);
        let near = self.slanted_now(cx.page).iter().map(|g| (g.off(p), *g)).filter(|(d, _)| *d <= reach);
        near.min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// Paints the guides along no axis, each across the whole drawing area along its own direction, the ones selected or dragged marked, and notes each as an element for the control channel
    /// (`canvas.slanted_guide.<id>`).
    pub(super) fn paint_slanted_guides(&mut self, painter: &Painter, t: &Tokens, cx: &Cx) {
        let dragged = self.slanted_drag();
        let group = self.group_drag();
        let guides: Vec<SlantedGuide> = self.slanted_now(cx.page).iter().take(MAX_DRAWN).copied().collect();
        for g in guides {
            let alone = dragged.filter(|(id, _)| *id == g.id).map(|(_, to)| (to.0 - g.pin.0, to.1 - g.pin.1));
            let moved = alone.or_else(|| group.as_ref().filter(|(ids, _)| ids.contains(&g.id)).map(|(_, by)| *by));
            let by = moved.unwrap_or((0.0, 0.0));
            let shown = SlantedGuide { at: (g.at.0 + by.0, g.at.1 + by.1), ..g };
            if paint_slanted(painter, t, cx, &shown, self.ui.edit.guides.contains(&g.id) || moved.is_some()) {
                self.note(format!("canvas.slanted_guide.{}", g.id), cx.area, true);
            }
        }
        if let (Some((_, to)), Some(pointer)) = (dragged, self.ui.edit.hover)
            && let Some(words) = point_words(cx, to)
        {
            let p = cx.screen_at(pointer);
            paint_tag(painter, t, cx, words, |size| egui::pos2(p.x + 12.0, p.y - size.y - 10.0));
        }
    }

    /// The guide along no axis that a drag moves by itself, and where its pin goes.
    fn slanted_drag(&self) -> Option<(u32, P)> {
        let g = self.ui.edit.gesture.as_ref().filter(|g| g.active)?;
        match &g.mode {
            super::gesture::Mode::SlantedGuide { id, .. } => g.landing.guide_point.map(|to| (*id, to)),
            _ => None,
        }
    }
}

/// How far a drag of the guide at `angle` by `by` takes what is held to it: square to the line, since a held shape stands at the foot of the square line through its place.
pub(in crate::edit) fn across(angle: f64, by: P) -> P {
    let (sin, cos) = angle.sin_cos();
    let square = by.1 * cos - by.0 * sin;
    (-square * sin, square * cos)
}

/// A guide along no axis, drawn across the drawing area; a selected one wider, in the selection's color, over a band. → whether it was drawn: its line meets the area and its numbers are finite.
fn paint_slanted(painter: &Painter, t: &Tokens, cx: &Cx, g: &SlantedGuide, selected: bool) -> bool {
    let p = cx.screen_at(g.at);
    // The page's y runs up, the screen's down; far enough to leave the area on both sides whatever the angle.
    let dir = vec2(g.angle.cos() as f32, -(g.angle.sin() as f32));
    let far = cx.area.size().length() + (p - cx.area.center()).length();
    let ends = [p - dir * far, p + dir * far];
    if !(dir.x.is_finite() && dir.y.is_finite() && far.is_finite() && ends.iter().all(|e| e.x.is_finite() && e.y.is_finite())) {
        return false;
    }
    let strokes: &[Stroke] =
        if selected { &[Stroke::new(HALO, t.guide_halo), Stroke::new(SELECTED, t.guide_selected)] } else { &[Stroke::new(LINE, t.guide_line)] };
    for stroke in strokes {
        painter.line_segment(ends, *stroke);
    }
    crosses(cx.area, p, dir)
}

/// Whether the line through `p` along `dir` crosses `area`: its corners are not all on one side.
fn crosses(area: Rect, p: egui::Pos2, dir: egui::Vec2) -> bool {
    let sides = [area.left_top(), area.right_top(), area.left_bottom(), area.right_bottom()].map(|c| (c - p).x * dir.y - (c - p).y * dir.x);
    sides.iter().any(|s| *s >= 0.0) && sides.iter().any(|s| *s <= 0.0)
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/edit/drags/slanted_guides/kani_proofs.rs"]
mod kani_proofs;
