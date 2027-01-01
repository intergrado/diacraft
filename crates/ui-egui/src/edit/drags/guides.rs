//! Guides in the window: drawn on the drawing area, dragged out of a ruler, moved and deleted with the pointer and the keyboard; and **guide
//! points**, dragged out of the corner where the rulers meet.
//!
//! The rules are `docs/commands/page.md`, "Guides" (and "Guides in the window"), "Grid,
//! rulers, guides and snapping". **Every change to a guide is a command**: a drag out of a ruler is
//! `guide.add` at its release, a drag of guides `guide.move`, Delete `guide.delete`, each one undo step. **The lines drawn are the engine's
//! reading of the page for the snap** (`SnapPage::guides`, and `SnapPage::slanted` for a guide along no axis, `slanted_guides.rs`), so a guide
//! is drawn where shapes snap to it. Its line runs across the whole drawing area, since its geometry is an
//! unbounded line. A guide that is placed or dragged snaps to the grid within the Grid strength while Snap is on and
//! Grid is ticked, or to the ruler's ticks within the Ruler strength while Ruler is ticked, unless Alt is held; a grid line in reach goes before a tick,
//! and other shapes and other guides do not pull it.

use std::collections::HashSet;

use diacraft_engine::snap::{Axis, GuideLine, GuidePoint, SlantedGuide, SnapPage};
use diacraft_i18n::tl;
use egui::{CornerRadius, CursorIcon, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::json;

use super::ruler_drag::RulerDrag;
use crate::app::DiacraftApp;
use crate::canvas::grid::ruler_label;
use crate::edit::geom::P;
use crate::edit::{Cx, HIT_REACH, inch};
use crate::window::theme::{self, Tokens};

/// The width of a guide's line, of a selected one, and of the band under a selected one, in points.
pub(super) const LINE: f32 = 1.0;
pub(super) const SELECTED: f32 = 1.5;
pub(super) const HALO: f32 = 7.0;

/// Half the length of a guide point's arms, which is also how near its middle the pointer takes the selected one, in points.
const CROSS: f32 = 6.0;

/// The most guide points and bands of guides drawn that are noted as elements for the control channel.
const MAX_NOTED: usize = 64;

impl DiacraftApp {
    /// The page as the snap reads it, if it is read for `page` of the drawing as it is now.
    pub(in crate::edit) fn kept_page(&self, page: u32) -> Option<&SnapPage> {
        let key = (self.ui.generation, self.revision_on_view(), page);
        self.ui.edit.snap_page.as_ref().filter(|cache| cache.key() == key).map(|cache| &*cache.page)
    }

    /// The guides of the kept page.
    fn guides_now(&self, page: u32) -> &[GuideLine] {
        self.kept_page(page).map_or(&[], |kept| &kept.guides)
    }

    /// The guide points of the kept page.
    fn points_now(&self, page: u32) -> &[GuidePoint] {
        self.kept_page(page).map_or(&[], |kept| &kept.points)
    }

    /// The selected guide point, when exactly one guide is selected and it is a point of the page.
    pub(in crate::edit) fn selected_point(&self, page: u32) -> Option<GuidePoint> {
        let id = self.ui.edit.guide()?;
        self.points_now(page).iter().find(|g| g.id == id).copied()
    }

    /// The selected guide point when `p` is on its cross and guides show: what a press there takes hold of (the nearest, when several selected points lie near). A point
    /// that is not selected takes no press.
    pub(in crate::edit) fn selected_point_hit(&self, cx: &Cx, p: P) -> Option<GuidePoint> {
        if !self.ui.show_guides || self.shape_takes_press(cx, p) {
            return None;
        }
        let reach = cx.reach(CROSS);
        self.points_now(cx.page)
            .iter()
            .filter(|g| self.ui.edit.guides.contains(&g.id) && (p.0 - g.at.0).abs() <= reach && (p.1 - g.at.1).abs() <= reach)
            .min_by(|a, b| (p.0 - a.at.0).hypot(p.1 - a.at.1).total_cmp(&(p.0 - b.at.0).hypot(p.1 - b.at.1)))
            .copied()
    }

    /// The page on view and the guide point selected on it, if exactly one guide is selected and it is a point: the panes show it as they show a shape.
    pub(crate) fn selected_point_here(&mut self) -> Option<(u32, u32)> {
        let page = self.current_page()?;
        let id = self.ui.edit.guide()?;
        if self.ui.edit.selection_page != Some(page) || !self.ensure_snap_page(page) {
            return None;
        }
        self.selected_point(page).map(|_| (page, id))
    }

    /// How many shapes and how many guides are selected on the page on view, when both are: Select by Type with Shapes and Guides ticked selects them together.
    pub(crate) fn selected_mixed_here(&mut self) -> Option<(usize, usize)> {
        let page = self.current_page()?;
        let (shapes, guides) = (self.ui.edit.selection.len(), self.ui.edit.guides.len());
        (shapes > 0 && guides > 0 && self.ui.edit.selection_page == Some(page)).then_some((shapes, guides))
    }

    /// How many guides are selected on the page on view, when more than one: the panes say so as they say how many shapes are selected.
    pub(crate) fn selected_guides_here(&mut self) -> Option<usize> {
        let page = self.current_page()?;
        let count = self.ui.edit.guides.len();
        (count > 1 && self.ui.edit.selection_page == Some(page)).then_some(count)
    }

    /// Select by Type found `ids`: every guide among them is selected, points and lines, beside the shapes among them, with no word of how many.
    pub(crate) fn select_found_guides(&mut self, ids: &[u32]) {
        let Some(page) = self.current_page() else { return };
        if !self.ui.show_guides || !self.ensure_snap_page(page) {
            return;
        }
        let wanted: HashSet<u32> = ids.iter().copied().collect();
        let found: Vec<u32> = self.guide_ids_now(page).filter(|id| wanted.contains(id)).collect();
        if found.is_empty() {
            return;
        }
        self.ui.edit.selection_page = Some(page);
        self.ui.edit.guides = found;
    }

    /// The guide whose line `p` is within reach of (the nearest), when guides show. Reads the page as the last frame did.
    pub(in crate::edit) fn guide_hit(&self, cx: &Cx, p: P) -> Option<GuideLine> {
        if !self.ui.show_guides {
            return None;
        }
        let reach = cx.reach(HIT_REACH);
        self.guides_now(cx.page)
            .iter()
            .map(|g| ((along(g.axis, p) - g.at).abs(), *g))
            .filter(|(d, _)| *d <= reach)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, g)| g)
    }

    /// The guide whose line `p` is nearest to, within reach, when guides show: its `ID`, and itself when it lies along no axis.
    pub(in crate::edit) fn guide_under(&self, cx: &Cx, p: P) -> Option<(u32, Option<SlantedGuide>)> {
        let line = self.guide_hit(cx, p);
        let slanted = self.slanted_hit(cx, p).filter(|(d, _)| line.is_none_or(|g| *d < (along(g.axis, p) - g.at).abs()));
        slanted.map(|(_, g)| (g.id, Some(g))).or(line.map(|g| (g.id, None)))
    }

    /// The `ID`s of the guides of the kept page: points, then lines.
    fn guide_ids_now(&self, page: u32) -> impl Iterator<Item = u32> + '_ {
        let lines = self.guides_now(page).iter().map(|g| g.id).chain(self.slanted_now(page).iter().map(|g| g.id));
        self.points_now(page).iter().map(|g| g.id).chain(lines)
    }

    /// Selects guide `id` alone: the shapes are no longer selected, nor are other guides.
    pub(in crate::edit) fn select_guide(&mut self, page: u32, id: u32) {
        self.ui.edit.selection.clear();
        self.ui.edit.selection_page = Some(page);
        self.ui.edit.guides = vec![id];
    }

    /// Drops the guides selected that are gone from the page (an undo took them away), or all of them when guides are hidden.
    pub(in crate::edit) fn prune_guide(&mut self, page: u32) {
        if self.ui.edit.guides.is_empty() {
            return;
        }
        if self.ui.edit.selection_page != Some(page) {
            self.ui.edit.guides.clear();
            return;
        }
        if !self.ui.show_guides || !self.ensure_snap_page(page) {
            self.ui.edit.guides.clear();
            return;
        }
        let here: HashSet<u32> = self.guide_ids_now(page).collect();
        self.ui.edit.guides.retain(|id| here.contains(id));
    }

    /// The Guides box of the View tab (`view.guides`). Hidden guides cannot be selected or dragged.
    pub(crate) fn set_show_guides(&mut self, on: bool) {
        self.ui.show_guides = on;
        if !on {
            self.ui.edit.guides.clear();
            use super::gesture::Mode;
            if matches!(
                self.ui.edit.gesture.as_ref().map(|g| &g.mode),
                Some(Mode::Guide { .. } | Mode::GuidePoint { .. } | Mode::SlantedGuide { .. })
            ) {
                self.ui.edit.gesture = None;
            }
        }
    }

    /// The screen point a guide's line passes through at the middle of the drawing area, and the band along it that takes the pointer.
    pub(super) fn guide_band(cx: &Cx, axis: Axis, at: f64) -> Rect {
        let reach = HIT_REACH;
        match axis {
            Axis::X => {
                let x = cx.screen_at((at, 0.0)).x;
                Rect::from_min_max(pos2(x - reach, cx.area.top()), pos2(x + reach, cx.area.bottom()))
            }
            Axis::Y => {
                let y = cx.screen_at((0.0, at)).y;
                Rect::from_min_max(pos2(cx.area.left(), y - reach), pos2(cx.area.right(), y + reach))
            }
        }
    }

    /// Paints the guides of the page over its picture, the one selected or dragged marked, and a guide or point being dragged out of the rulers; and notes
    /// each guide's band (`canvas.guide.<id>`) and each point's cross (`canvas.guide_point.<id>`) as elements for the control channel. Nothing while guides
    /// are hidden.
    pub(crate) fn paint_guides(&mut self, painter: &Painter, t: &Tokens, cx: &Cx) {
        self.paint_ruler_zero(painter, t, cx);
        if !self.ui.show_guides || !self.ensure_snap_page(cx.page) {
            return;
        }
        let dragged = match self.ui.edit.gesture.as_ref() {
            Some(g) if g.active => match &g.mode {
                super::gesture::Mode::Guide { id, .. } => g.landing.guide_at.map(|at| (*id, at)),
                _ => None,
            },
            _ => None,
        };
        let lines: Vec<GuideLine> = self.guides_now(cx.page).to_vec();
        let group = self.group_drag();
        let mut bands = Vec::with_capacity(lines.len().min(64));
        for g in &lines {
            let moved = dragged
                .filter(|(id, _)| *id == g.id)
                .map(|(_, at)| at)
                .or_else(|| group.as_ref().filter(|(ids, _)| ids.contains(&g.id)).map(|(_, by)| g.at + if g.axis == Axis::X { by.0 } else { by.1 }));
            let at = moved.unwrap_or(g.at);
            let band = Self::guide_band(cx, g.axis, at);
            if !band.intersects(cx.area) {
                continue;
            }
            let selected = self.ui.edit.guides.contains(&g.id) || moved.is_some();
            paint_guide_line(painter, t, cx, g.axis, at, selected);
            if bands.len() < MAX_NOTED {
                bands.push((g.id, band.intersect(cx.area)));
            }
        }
        for (id, band) in bands {
            self.note(format!("canvas.guide.{id}"), band, true);
        }
        self.paint_slanted_guides(painter, t, cx);
        if let Some((_, at)) = dragged
            && let (Some(g), Some(pointer)) = (lines.iter().find(|g| Some(g.id) == dragged.map(|d| d.0)), self.ui.edit.hover)
        {
            paint_guide_tag(painter, t, cx, g.axis, at, pointer);
        }
        self.paint_guide_points(painter, t, cx);
        match self.ui.edit.ruler {
            Some(RulerDrag::Line { axis, at: Some(at) }) => {
                paint_guide_line(painter, t, cx, axis, at, true);
                if let Some(pointer) = self.ui.edit.ruler_pointer {
                    paint_guide_tag(painter, t, cx, axis, at, pointer);
                }
            }
            // A point being dragged out of the corner: two crossed lines in the accent colour, and where they cross.
            Some(RulerDrag::Point { at: Some(at) }) => {
                for (axis, value, name) in [(Axis::X, at.0, "canvas.corner_drag.vertical"), (Axis::Y, at.1, "canvas.corner_drag.horizontal")] {
                    paint_across(painter, cx, axis, value, Stroke::new(SELECTED, t.accent));
                    self.note(name, Self::guide_band(cx, axis, value).intersect(cx.area), false);
                }
                if let (Some(pointer), Some(words)) = (self.ui.edit.ruler_pointer, point_words(cx, at)) {
                    let p = cx.screen_at(pointer);
                    paint_tag(painter, t, cx, words, |size| pos2(p.x + 12.0, p.y - size.y - 10.0));
                }
            }
            _ => {}
        }
    }

    /// The guide points of the page as small crosses, the selected one marked, and one being dragged where it goes.
    fn paint_guide_points(&mut self, painter: &Painter, t: &Tokens, cx: &Cx) {
        let dragged = match self.ui.edit.gesture.as_ref() {
            Some(g) if g.active => match &g.mode {
                super::gesture::Mode::GuidePoint { id, .. } => g.landing.guide_point.map(|at| (*id, at)),
                _ => None,
            },
            _ => None,
        };
        let points: Vec<GuidePoint> = self.points_now(cx.page).to_vec();
        let group = self.group_drag();
        let mut crosses = Vec::with_capacity(points.len().min(MAX_NOTED));
        for g in &points {
            let moved = dragged
                .filter(|(id, _)| *id == g.id)
                .map(|(_, at)| at)
                .or_else(|| group.as_ref().filter(|(ids, _)| ids.contains(&g.id)).map(|(_, by)| (g.at.0 + by.0, g.at.1 + by.1)));
            let centre = cx.screen_at(moved.unwrap_or(g.at));
            let cross = Rect::from_center_size(centre, vec2(2.0 * CROSS, 2.0 * CROSS));
            if !(centre.x.is_finite() && centre.y.is_finite() && cross.intersects(cx.area)) {
                continue;
            }
            paint_cross(painter, t, centre, self.ui.edit.guides.contains(&g.id) || moved.is_some());
            if crosses.len() < MAX_NOTED {
                crosses.push((g.id, cross));
            }
        }
        for (id, cross) in crosses {
            self.note(format!("canvas.guide_point.{id}"), cross, true);
        }
        if let (Some((_, at)), Some(pointer)) = (dragged, self.ui.edit.hover)
            && let Some(words) = point_words(cx, at)
        {
            let p = cx.screen_at(pointer);
            paint_tag(painter, t, cx, words, |size| pos2(p.x + 12.0, p.y - size.y - 10.0));
        }
    }

    /// The rulers' part of the pointer: a drag out of the top ruler makes a horizontal guide, one out of the left ruler a vertical guide and one out of the
    /// corner where they meet a guide point, one `guide.add` where it is let go over the drawing area. A drag let go over the rulers, or outside the drawing
    /// area, makes nothing. Each is an element (`canvas.ruler.top`, `canvas.ruler.left`, `canvas.ruler.corner`).
    pub(crate) fn ruler_input(&mut self, ui: &Ui, bounds: Rect, cx: &Cx) {
        let area = cx.area;
        if self.is_modal_open() {
            self.ui.edit.ruler = None;
            return;
        }
        let alt = ui.input(|i| i.modifiers.alt);
        // The panels docked at the left and above register their resize handles at these shared edges before the rulers.
        // Leave their grab bands plus one point of clearance out of the rulers' interaction rectangles;
        // ruler painting still uses the full strips, and a strip of folded panes and a floating pane have no resize handle.
        let clear = self.clear_of_the_handles(ui, bounds).min;
        let start = pos2(clear.x.min(area.left()), clear.y.min(area.top()));
        let top = Rect::from_min_max(pos2(area.left(), start.y), pos2(area.right(), area.top()));
        let left = Rect::from_min_max(pos2(start.x, area.top()), pos2(area.left(), area.bottom()));
        self.corner_input(ui, Rect::from_min_max(start, pos2(area.left(), area.top())), cx);
        for (strip, axis, name) in [(top, Axis::Y, "canvas.ruler.top"), (left, Axis::X, "canvas.ruler.left")] {
            if strip.width() <= 0.0 || strip.height() <= 0.0 {
                continue;
            }
            let response = ui.interact(strip, ui.scope_id().with(name), Sense::drag());
            self.note(name, strip, true);
            if response.hovered() || response.dragged() {
                ui.ctx().set_cursor_icon(if axis == Axis::Y { CursorIcon::ResizeVertical } else { CursorIcon::ResizeHorizontal });
            }
            // The top ruler moves its own zero, the x axis, though its guide is a horizontal line.
            if self.zero_input(ui, &response, cx, (axis == Axis::Y, axis == Axis::X)) {
                continue;
            }
            if response.drag_started() && self.ui.edit.text.is_none() && !self.says_the_drawing_is_locked() {
                self.begin_ruler_drag(RulerDrag::Line { axis, at: None });
            }
            if !matches!(self.ui.edit.ruler, Some(RulerDrag::Line { axis: ours, .. }) if ours == axis) {
                continue;
            }
            let pointer = response.interact_pointer_pos().or_else(|| ui.input(|i| i.pointer.latest_pos()));
            let place = pointer.filter(|p| area.contains(*p)).map(|p| cx.page_at(p));
            // No repaint is asked for: the pointer's moves bring the frames, and a pointer held still needs none.
            let at = place.map(|p| self.guide_snapped(cx, axis, along(axis, p), alt));
            self.ui.edit.ruler = Some(RulerDrag::Line { axis, at });
            self.ui.edit.ruler_pointer = place;
            if response.drag_stopped() {
                self.ui.edit.ruler = None;
                self.ui.edit.ruler_pointer = None;
                if let Some(at) = at {
                    self.add_guide(cx.page, axis, at);
                }
            }
        }
    }

    /// The corner where the rulers meet: a drag out of it makes a guide point where it is let go over the drawing area, each axis snapped to
    /// the grid within the Grid strength or the ruler's ticks within the Ruler strength unless Alt is held.
    fn corner_input(&mut self, ui: &Ui, corner: Rect, cx: &Cx) {
        if corner.width() <= 0.0 || corner.height() <= 0.0 {
            return;
        }
        let alt = ui.input(|i| i.modifiers.alt);
        let name = "canvas.ruler.corner";
        let response = ui.interact(corner, ui.scope_id().with(name), Sense::click_and_drag());
        self.note(name, corner, true);
        if response.hovered() || response.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
        }
        if self.zero_input(ui, &response, cx, (true, true)) {
            return;
        }
        if response.drag_started() && self.ui.edit.text.is_none() && !self.says_the_drawing_is_locked() {
            self.begin_ruler_drag(RulerDrag::Point { at: None });
        }
        if !matches!(self.ui.edit.ruler, Some(RulerDrag::Point { .. })) {
            return;
        }
        let pointer = response.interact_pointer_pos().or_else(|| ui.input(|i| i.pointer.latest_pos()));
        let place = pointer.filter(|p| cx.area.contains(*p)).map(|p| cx.page_at(p));
        let at = place.map(|p| self.guide_point_snapped(cx, p, alt));
        self.ui.edit.ruler = Some(RulerDrag::Point { at });
        self.ui.edit.ruler_pointer = place;
        if response.drag_stopped() {
            self.ui.edit.ruler = None;
            self.ui.edit.ruler_pointer = None;
            if let Some(at) = at {
                self.add_guide_point(cx.page, at);
            }
        }
    }

    /// A drag begins out of the rulers.
    fn begin_ruler_drag(&mut self, drag: RulerDrag) {
        self.ui.edit.gesture = None;
        self.ui.edit.ruler = Some(drag);
        // A guide made with the guides hidden would not be seen: the drag shows them (ours), as the box would, so the drawing holds it.
        if !self.ui.show_guides {
            self.turn_view_settings(diacraft_engine::doc::WindowFlags { guides: Some(true), ..Default::default() });
        }
    }

    /// `guide.add` of a line on `page`, and the new guide selected.
    fn add_guide(&mut self, page: u32, axis: Axis, at: f64) {
        self.add_and_select(page, &json!({"page": page, "orientation": orientation(axis), "at": inch(at)}));
    }

    /// `guide.add` of a point on `page`, and the new point selected.
    fn add_guide_point(&mut self, page: u32, at: P) {
        self.add_and_select(page, &json!({"page": page, "x": inch(at.0), "y": inch(at.1)}));
    }

    fn add_and_select(&mut self, page: u32, params: &serde_json::Value) {
        if let Some(answer) = self.run_edit("guide.add", params)
            && let Some(id) = crate::answer::id_of(&answer, "id")
        {
            self.select_guide(page, id);
        }
    }

    /// The drag of guide `id` ended at `to` (paper inches along its axis): `guide.move`, and the shapes held to it are kept painted where they go until
    /// the picture shows them there.
    pub(in crate::edit) fn finish_guide_move(&mut self, page: u32, (id, from, to): (u32, f64, f64), held: &[u32]) {
        if (to - from).abs() < 1.0e-6 {
            return;
        }
        let params = json!({"id": id, "at": inch(to), "page": page});
        if self.run_edit("guide.move", &params).is_some() && !held.is_empty() {
            self.keep_preview(page, held);
        }
    }

    /// The drag of several selected guides ended, the one pressed having moved by `by` (paper inches): one `guide.move` of all of them by that offset (`ids`, `dx`, `dy`: one undo step
    /// named Move Objects; a line moves across its own direction only), and the shapes held to the one pressed are kept painted where they go until the picture shows them there.
    pub(in crate::edit) fn finish_guides_move(&mut self, page: u32, ids: Vec<u32>, by: P, held: &[u32]) {
        if by.0.abs() < 1.0e-6 && by.1.abs() < 1.0e-6 {
            return;
        }
        let params = json!({"ids": ids, "dx": inch(by.0), "dy": inch(by.1), "page": page});
        if self.run_edit("guide.move", &params).is_some() && !held.is_empty() {
            self.keep_preview(page, held);
        }
    }

    /// The drag of guide point `id` ended: `guide.move`, and the shapes held to it are kept painted where they go until the picture shows them there.
    pub(in crate::edit) fn finish_point_move(&mut self, page: u32, id: u32, (from, to): (P, P), held: &[u32]) {
        if (to.0 - from.0).abs() < 1.0e-6 && (to.1 - from.1).abs() < 1.0e-6 {
            return;
        }
        let params = json!({"id": id, "x": inch(to.0), "y": inch(to.1), "page": page});
        if self.run_edit("guide.move", &params).is_some() && !held.is_empty() {
            self.keep_preview(page, held);
        }
    }

    /// Delete on the selected guides: one `guide.delete`, of the guide or, with several, of all of them together (`ids`: one step named Delete, one Undo brings them all
    /// back). **Nothing is refused for a shape held to a guide**, a point or a line: the shapes stay where they are, released, and one Undo brings the guides and the hold back.
    pub(crate) fn delete_guides(&mut self, page: u32, ids: &[u32]) {
        let params = match ids {
            [only] => json!({"id": only, "page": page}),
            _ => json!({"ids": ids, "page": page}),
        };
        match self.execute("guide.delete", &params) {
            Ok(_) => self.ui.edit.guides.clear(),
            Err(e) => self.set_notice(&tl!("The guide was not deleted: {why}").replace("{why}", &crate::commands::refusal::refusal_reason(&e))),
        }
    }

    /// The cursor over a guide: across a line, or to move the selected point or a line along no axis.
    pub(in crate::edit) fn guide_cursor(&self, cx: &Cx, p: P) -> Option<CursorIcon> {
        if self.selected_point_hit(cx, p).is_some() {
            return Some(CursorIcon::Move);
        }
        if let (_, Some(_)) = self.guide_under(cx, p)? {
            return Some(CursorIcon::Move);
        }
        self.guide_hit(cx, p).map(|g| if g.axis == Axis::X { CursorIcon::ResizeHorizontal } else { CursorIcon::ResizeVertical })
    }
}

/// A small label by the pointer with where a guide being placed is, as the ruler reads it (the page's unit, at the drawing's scale).
pub(super) fn paint_guide_tag(painter: &Painter, t: &Tokens, cx: &Cx, axis: Axis, at: f64, pointer: P) {
    let s = &cx.settings;
    let unit = diacraft_engine::lengths::ruler_unit(s.ruler_unit);
    let per_unit = diacraft_engine::lengths::inches_per_unit(unit);
    let (scale, origin) = (s.drawing_scale, if axis == Axis::X { s.ruler_origin.0 } else { s.ruler_origin.1 });
    let value = (at / scale - origin) / per_unit;
    if !value.is_finite() {
        return;
    }
    let words = format!("{} {}", ruler_label(value), diacraft_engine::lengths::short_name(unit));
    let p = cx.screen_at(pointer);
    paint_tag(painter, t, cx, words, |size| match axis {
        Axis::X => pos2(cx.screen_at((at, 0.0)).x + 8.0, p.y - size.y - 10.0),
        Axis::Y => pos2(p.x + 12.0, cx.screen_at((0.0, at)).y - size.y - 6.0),
    });
}

/// The orientation `guide.add` takes for a guide of `axis`.
fn orientation(axis: Axis) -> &'static str {
    match axis {
        Axis::X => "vertical",
        Axis::Y => "horizontal",
    }
}

/// The value of `p` along `axis`.
fn along(axis: Axis, p: P) -> f64 {
    match axis {
        Axis::X => p.0,
        Axis::Y => p.1,
    }
}

/// Where a guide point is, as the rulers read it (the page's unit, at the drawing's scale), x then y; `None` where that is no number.
pub(in crate::edit) fn point_words(cx: &Cx, at: P) -> Option<String> {
    let s = &cx.settings;
    let unit = diacraft_engine::lengths::ruler_unit(s.ruler_unit);
    let per_unit = diacraft_engine::lengths::inches_per_unit(unit);
    let read = |at: f64, origin: f64| Some((at / s.drawing_scale - origin) / per_unit).filter(|v| v.is_finite());
    let (x, y) = (read(at.0, s.ruler_origin.0)?, read(at.1, s.ruler_origin.1)?);
    let name = diacraft_engine::lengths::short_name(unit);
    Some(format!("{} {name}, {} {name}", ruler_label(x), ruler_label(y)))
}

/// A small label by a guide being placed, its corner where `corner` puts it for the label's size, kept inside the drawing area.
pub(super) fn paint_tag(painter: &Painter, t: &Tokens, cx: &Cx, words: String, corner: impl FnOnce(egui::Vec2) -> Pos2) {
    let galley = painter.layout_no_wrap(words, theme::font(11.0), t.text);
    let size = galley.size() + vec2(10.0, 6.0);
    let at = corner(size);
    let area = cx.area.shrink(2.0);
    let min =
        pos2(at.x.clamp(area.left(), (area.right() - size.x).max(area.left())), at.y.clamp(area.top(), (area.bottom() - size.y).max(area.top())));
    let tag = Rect::from_min_size(min, size);
    painter.rect(tag, CornerRadius::same(3), t.panel_fill, Stroke::new(1.0, t.tile_border), StrokeKind::Inside);
    painter.galley(tag.min + vec2(5.0, 3.0), galley, t.text);
}

/// A guide point's cross; a selected one wider, in the selection's colour, over a band.
fn paint_cross(painter: &Painter, t: &Tokens, centre: Pos2, selected: bool) {
    let arms = [[centre - vec2(CROSS, 0.0), centre + vec2(CROSS, 0.0)], [centre - vec2(0.0, CROSS), centre + vec2(0.0, CROSS)]];
    for ends in arms {
        if selected {
            painter.line_segment(ends, Stroke::new(HALO, t.guide_halo));
            painter.line_segment(ends, Stroke::new(SELECTED, t.guide_selected));
        } else {
            painter.line_segment(ends, Stroke::new(LINE, t.guide_line));
        }
    }
}

/// One guide's line across the drawing area, at `at` paper inches along `axis`; a selected one wider, in the selection's colour, over a band.
fn paint_guide_line(painter: &Painter, t: &Tokens, cx: &Cx, axis: Axis, at: f64, selected: bool) {
    if selected {
        paint_across(painter, cx, axis, at, Stroke::new(HALO, t.guide_halo));
        paint_across(painter, cx, axis, at, Stroke::new(SELECTED, t.guide_selected));
    } else {
        paint_across(painter, cx, axis, at, Stroke::new(LINE, t.guide_line));
    }
}

/// A line across the whole drawing area at `at` paper inches along `axis`.
fn paint_across(painter: &Painter, cx: &Cx, axis: Axis, at: f64, stroke: Stroke) {
    let ends: [Pos2; 2] = match axis {
        Axis::X => {
            let x = cx.screen_at((at, 0.0)).x;
            [pos2(x, cx.area.top()), pos2(x, cx.area.bottom())]
        }
        Axis::Y => {
            let y = cx.screen_at((0.0, at)).y;
            [pos2(cx.area.left(), y), pos2(cx.area.right(), y)]
        }
    };
    if ends[0].x.is_finite() && ends[0].y.is_finite() && ends[1].x.is_finite() && ends[1].y.is_finite() {
        painter.line_segment(ends, stroke);
    }
}
