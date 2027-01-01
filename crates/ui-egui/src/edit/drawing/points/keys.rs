//! The keys of Edit Points: Tab and Shift+Tab select a vertex, the arrows move it and Insert adds one after it. Delete and Escape are `points.rs`'s.

use diacraft_engine::draw::pen::Tool as PenTool;
use diacraft_engine::draw::pen::vertices::Listing;
use diacraft_i18n::tl;
use egui::{Context, Event, Key, Modifiers};
use serde_json::json;

use super::marks::{marks, point_of, row_of};
use crate::app::DiacraftApp;
use crate::edit::geom::P;
use crate::edit::{HIT_REACH, Tool, inch};

impl DiacraftApp {
    /// Whether the vertex editor's keys are the window's now: the Pencil shows marks whose vertex can be selected, no drag is on, and nothing else has the keyboard.
    fn points_keys_live(&self, ctx: &Context) -> bool {
        let pencil = self.ui.edit.tool == Tool::Draw(PenTool::Pencil);
        pencil
            && self.points_listing().is_some_and(|l| !l.vertex_lock)
            && self.ui.edit.gesture.is_none()
            && !self.keyboard_taken(ctx)
            && !self.menu_open(ctx)
    }

    /// Reads the vertex editor's keys before egui does (called from the window's `raw_input_hook`): Tab and the arrows would move the keyboard focus from control to control, so
    /// they are taken out of the frame's events and kept for [`DiacraftApp::points_keys`]. Tab is taken whenever the marks show; the arrows and Insert only with a vertex selected, so
    /// that an arrow key moves the shape as it did when none is.
    pub(crate) fn points_input(&mut self, ctx: &Context, events: &mut Vec<Event>) {
        if !self.points_keys_live(ctx) {
            return;
        }
        let selected = self.ui.edit.points.vertex.is_some();
        let mut kept = Vec::with_capacity(events.len());
        for event in std::mem::take(events) {
            if let Event::Key { key, pressed: true, modifiers, .. } = &event
                && is_points_key(*key, *modifiers)
                && (selected || *key == Key::Tab)
            {
                self.ui.edit.points.keys.push((*key, *modifiers));
                continue;
            }
            kept.push(event);
        }
        *events = kept;
    }

    /// Acts on the keys [`DiacraftApp::points_input`] took, in the order they came. With Scroll Lock on the arrows, with Shift too, scroll the drawing, and what is selected stays.
    pub(crate) fn points_keys(&mut self, ctx: &Context) {
        let keys = std::mem::take(&mut self.ui.edit.points.keys);
        let scrolls = keys.iter().any(|(key, _)| arrow_of(*key).is_some()) && self.ui.scroll.lock.ask();
        for (key, mods) in keys {
            match key {
                Key::Tab => self.points_step(mods.shift),
                Key::Insert => self.points_insert(),
                other => {
                    let Some(way) = arrow_of(other) else { continue };
                    match self.current_page().filter(|_| scrolls) {
                        Some(page) => self.scroll_by_keys(ctx, page, &[other]),
                        None => self.points_nudge(way, mods.shift),
                    }
                }
            }
        }
    }

    /// Tab and Shift+Tab: the next and the previous mark are selected, round the path: the vertices and, where a row has them, its control points. With none selected Tab
    /// takes the first and Shift+Tab the last.
    fn points_step(&mut self, back: bool) {
        if self.points_current().is_none() {
            return;
        }
        let Some(listing) = self.points_listing() else { return };
        let steps = steps_of(listing);
        if steps.is_empty() {
            return;
        }
        let chosen = self.ui.edit.points.vertex.map(|(section, row)| (section, row, self.ui.edit.points.point));
        let now = chosen.and_then(|v| steps.iter().position(|s| *s == v));
        let next = match (now, back) {
            (Some(at), false) => (at + 1) % steps.len(),
            (Some(at), true) => (at + steps.len() - 1) % steps.len(),
            (None, false) => 0,
            (None, true) => steps.len() - 1,
        };
        if let Some((section, row, point)) = steps.get(next).copied() {
            (self.ui.edit.points.vertex, self.ui.edit.points.point) = (Some((section, row)), point);
        }
    }

    /// An arrow key with a vertex or a control point selected: it moves by the step a shape's nudge goes (one ruler tick at the zoom), Shift by one screen point: `shape.vertex_move`.
    fn points_nudge(&mut self, (x, y): (f64, f64), fine: bool) {
        let Some((page, cx)) = self.points_current() else { return };
        let (Some((section, row)), Some(id)) = (self.ui.edit.points.vertex, self.ui.edit.selection.first().copied()) else { return };
        let point = self.ui.edit.points.point;
        let found = self.points_listing().and_then(|l| row_of(l, section, row)).filter(|r| r.editable);
        let Some(from) = found.and_then(|r| point.map_or(Some(r.at), |n| point_of(r, n))) else { return };
        let tick = || crate::canvas::grid::ruler_tick(&cx.settings, cx.view.scale(), self.scaling(), x != 0.0).unwrap_or(0.125).max(1.0e-6);
        let step = if fine { cx.reach(1.0) } else { tick() };
        let mut params = json!({"id": id, "section": section, "row": row, "x": inch(from.0 + x * step), "y": inch(from.1 + y * step), "page": page});
        if let (Some(point), Some(map)) = (point, params.as_object_mut()) {
            map.insert("point".to_owned(), json!(point));
        }
        self.points_command("shape.vertex_move", &params, id, &cx);
    }

    /// Insert: a vertex is added at the middle of the next segment, the one that starts at the vertex selected. At the last vertex of an open path no segment follows, and
    /// nothing changes but the status bar's words. The new vertex is selected.
    fn points_insert(&mut self) {
        let Some((page, cx)) = self.points_current() else { return };
        let (Some((section, row)), Some(id)) = (self.ui.edit.points.vertex, self.ui.edit.selection.first().copied()) else { return };
        if self.ui.edit.points.point.is_some() {
            self.set_notice(tl!("A control point of a curve or an ellipse can only be moved."));
            return;
        }
        let Some((next_row, middle)) = self.points_listing().and_then(|l| next_segment(l, section, row)) else {
            self.set_notice(tl!("No segment follows the last vertex of an open path, so there is nowhere to add a vertex."));
            return;
        };
        let params =
            json!({"id": id, "section": section, "x": inch(middle.0), "y": inch(middle.1), "reach": inch(cx.reach(HIT_REACH)), "page": page});
        if self.run_edit("shape.vertex_add", &params).is_some() {
            // The vertex added is the end of the segment's first half, which keeps the next row's `IX`.
            self.ui.edit.points.vertex = Some((section, next_row));
            self.keep_preview(page, &[id]);
        }
    }
}

/// The keys of the vertex editor (Q-EP-KEYS (a)): Tab and Shift+Tab, the arrows (Shift too) and Insert.
fn is_points_key(key: Key, mods: Modifiers) -> bool {
    if mods.alt || mods.ctrl || mods.command || mods.mac_cmd {
        return false;
    }
    match key {
        Key::Tab | Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight => true,
        Key::Insert => !mods.shift,
        _ => false,
    }
}

/// The way an arrow key moves a vertex: (x, y), y up.
fn arrow_of(key: Key) -> Option<(f64, f64)> {
    match key {
        Key::ArrowLeft => Some((-1.0, 0.0)),
        Key::ArrowRight => Some((1.0, 0.0)),
        Key::ArrowUp => Some((0.0, 1.0)),
        Key::ArrowDown => Some((0.0, -1.0)),
        _ => None,
    }
}

/// The marks Tab steps through, in the order of the path: of the sections shown, each row's control points and then its vertex (no closing row, which is the first vertex's twin,
/// and no vertex of an ellipse), and none the engine will not edit.
fn steps_of(listing: &Listing) -> Vec<(u32, u32, Option<u32>)> {
    marks(listing)
        .filter(|m| m.row.editable)
        .flat_map(|m| {
            let (section, row) = (m.section, m.row.row);
            let points = (1_u32..).zip(m.points).map(move |(n, _)| (section, row, Some(n)));
            points.chain((!m.closing && !m.whole).then_some((section, row, None)))
        })
        .collect()
}

/// The segment that starts at the vertex of `row` of `section`: the next row and the middle of its segment. A closed path's last vertex (the row before the closing row) is followed
/// by the closing row, and the closing row itself is the first vertex's twin, followed by the second row. `None` at the last vertex of an open path and where the next row has no
/// middle (a curve of more points).
fn next_segment(listing: &Listing, section: u32, row: u32) -> Option<(u32, P)> {
    let sec = listing.sections.iter().find(|s| s.section == section)?;
    let at = sec.rows.iter().position(|r| r.row == row)?;
    let at = if sec.closed && at + 1 == sec.rows.len() { 0 } else { at };
    let next = sec.rows.get(at + 1)?;
    next.control.map(|middle| (next.row, middle))
}
