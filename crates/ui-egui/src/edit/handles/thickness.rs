//! The handles in the middle of the two long sides of a shape with two ends and a height of its own, and their drag (`docs/commands/shapes.md`).
//! The height changes by twice as far as the handle goes square to the line between the
//! ends, so that both ends stay, and the release is one `shape.size` in the step Size Object.

use diacraft_engine::draw::side_handle_height;
use egui::{CursorIcon, Painter};
use serde_json::json;

use crate::app::DiacraftApp;
use crate::edit::drags::gesture::{Gesture, Landing, Mode, NO_CHANGE, resize_cursor};
use crate::edit::geom::{self, Basis, Handle, P};
use crate::edit::overlay::select_look::{paint_box, paint_handle};
use crate::edit::scene::{Item, Kind};
use crate::edit::{Cx, HANDLE_REACH, LEAST_SIZE, inch};
use crate::window::theme::{Tokens, select};

/// A shape shorter between its ends than this many handles has no side handles: they would crowd the handles at its ends.
const LEAST_HANDLES: f32 = 3.0;

/// The two side handles of the one shape selected, with its frame.
pub(in crate::edit) struct SideHandles {
    basis: Basis,
    at: [(Handle, P); 2],
}

impl DiacraftApp {
    /// The side handles of `item`: none unless it has two ends three handles apart or more, a height that a person may change (the engine
    /// says which), and handles at all (`NoObjHandles`).
    fn side_handles(&self, cx: &Cx, item: &Item) -> Option<SideHandles> {
        if item.kind != Kind::Connector || item.no_obj_handles {
            return None;
        }
        let (begin, end) = item.ends?;
        if geom::distance(begin, end) < cx.reach(LEAST_HANDLES * select::HANDLE) {
            return None;
        }
        let basis = item.basis()?;
        side_handle_height(self.session.document()?, cx.page, item.id)?;
        let (lo, hi) = basis.local_box();
        Some(SideHandles { basis, at: [Handle::North, Handle::South].map(|side| (side, basis.to_page(side.at(lo, hi)))) })
    }

    /// The side handle of `item` under `p`, with the shape's frame.
    fn side_under(&self, cx: &Cx, item: &Item, p: P) -> Option<(Handle, Basis)> {
        let shown = self.side_handles(cx, item)?;
        let reach = cx.reach(HANDLE_REACH);
        let near = shown.at.iter().map(|(side, at)| (*side, geom::distance(*at, p))).filter(|(_, d)| *d <= reach);
        near.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(side, _)| (side, shown.basis))
    }

    /// The drag a press on a side handle of `item` starts.
    pub(in crate::edit) fn press_on_side(&self, cx: &Cx, item: &Item, p: P) -> Option<Mode> {
        self.side_under(cx, item, p).map(|(side, basis)| Mode::Thickness { id: item.id, side, basis })
    }

    /// The double arrow square to the line, over a side handle.
    pub(in crate::edit) fn side_cursor(&self, cx: &Cx, item: &Item, p: P) -> Option<CursorIcon> {
        self.side_under(cx, item, p).map(|(side, basis)| resize_cursor(&basis, side))
    }

    /// The landing of a drag of a control handle, of a side handle or of the handle on a bow.
    pub(in crate::edit) fn land_handle(&mut self, cx: &Cx, g: &Gesture, out: &mut Landing) {
        match &g.mode {
            Mode::Control { id, index } => self.land_control(g, (*id, *index), out),
            Mode::Thickness { id, side, basis } => self.land_side(cx, g, (*id, *side, *basis), out),
            Mode::Bow { id, bow, normal } => self.land_bow(cx, g, (*id, *bow, *normal), out),
            _ => {}
        }
    }

    /// The side handle's landing: the handle goes by as far as the pointer, is snapped as a place is, and only its way square to the line
    /// counts. The height changes by twice that, about the middle of the shape.
    fn land_side(&mut self, cx: &Cx, g: &Gesture, (id, side, basis): (u32, Handle, Basis), out: &mut Landing) {
        out.snap = false;
        let (lo, hi) = basis.local_box();
        let was = basis.to_page(side.at(lo, hi));
        let asked = (was.0 + g.now.0 - g.origin.0, was.1 + g.now.1 - g.origin.1);
        let mut marks = Vec::new();
        let to = self.land_place(cx, asked, g.alt, &[id], &mut marks);
        let along = (to.0 - was.0) * basis.ey.0 + (to.1 - was.1) * basis.ey.1;
        let outward = if side == Handle::South { -along } else { along };
        let height = (basis.h + 2.0 * outward).max(LEAST_SIZE);
        if height.is_finite() {
            out.frame = Some(((0.0, (basis.h - height) / 2.0), (basis.w, (basis.h + height) / 2.0)));
            out.marks = marks;
        }
    }

    /// The button came up on a side handle: one `shape.size` with the height, in the step Size Object. Nothing for a drag that changed nothing.
    pub(in crate::edit) fn finish_side(&mut self, cx: &Cx, gesture: &Gesture, (id, basis): (u32, Basis)) {
        let Some((lo, hi)) = gesture.landing.frame else { return };
        let height = hi.1 - lo.1;
        if (height - basis.h).abs() < NO_CHANGE {
            return;
        }
        // The step takes the name of a drag of a handle, not the one of a height typed: a batch of the one command gives it.
        let size = json!({"command": "shape.size", "params": {"ids": [id], "height": inch(height), "page": cx.page}});
        if self.run_edit("command.batch", &json!({"commands": [size], "label": "Size Object"})).is_some() {
            self.keep_preview(cx.page, &[id]);
        }
    }

    /// Paints the two side handles of the one shape selected, as the handles of a box are painted.
    pub(in crate::edit) fn paint_side_handles(&self, painter: &Painter, t: &Tokens, cx: &Cx) {
        let Some(item) = self.single() else { return };
        let Some(shown) = self.side_handles(cx, item) else { return };
        for (_, at) in shown.at {
            paint_handle(painter, t, cx.screen_at(at), false);
        }
    }

    /// Paints the drag of a side handle: the box the release would leave.
    pub(in crate::edit) fn paint_side_gesture(&self, painter: &Painter, t: &Tokens, cx: &Cx, gesture: &Gesture) {
        let Mode::Thickness { basis, .. } = &gesture.mode else { return };
        let Some((lo, hi)) = gesture.landing.frame.filter(|_| gesture.landing.worked_out()) else { return };
        paint_box(painter, t, cx, basis.corners_of(lo, hi));
    }
}
