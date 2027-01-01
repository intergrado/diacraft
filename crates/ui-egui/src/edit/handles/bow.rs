//! The handle on the bow of a drawn arc and its drag (`docs/commands/shapes.md`). The bow
//! follows the pointer square to the chord, through the chord to the other side too, both ends stay, and the release is one
//! `shape.segment_bend` in the step Size Object.

use diacraft_engine::draw::pen::vertices::{self as engine, Draft};
use diacraft_engine::draw::{Bow, bow_handle};
use egui::{CursorIcon, Painter, Pos2, Shape, Stroke};
use serde_json::json;

use crate::app::DiacraftApp;
use crate::edit::drags::gesture::{Gesture, Landing, Mode, NO_CHANGE};
use crate::edit::geom::{self, P};
use crate::edit::overlay::select_look::paint_handle;
use crate::edit::scene::{Item, Kind};
use crate::edit::{Cx, HANDLE_REACH, inch};
use crate::window::theme::Tokens;

impl DiacraftApp {
    /// The handle on the bow of `item`, where it is a drawn arc with handles at all (`NoObjHandles`), and the direction square to its chord.
    fn bow_of(&self, cx: &Cx, item: &Item) -> Option<(Bow, P)> {
        if item.kind != Kind::Connector || item.no_obj_handles {
            return None;
        }
        let (begin, end) = item.ends?;
        let (dx, dy) = (end.0 - begin.0, end.1 - begin.1);
        let length = dx.hypot(dy);
        if !(length > NO_CHANGE && length.is_finite()) {
            return None;
        }
        let bow = bow_handle(self.session.document()?, cx.page, item.id)?;
        Some((bow, (-dy / length, dx / length)))
    }

    /// The drag a press on the bow's handle of `item` starts.
    pub(in crate::edit) fn press_on_bow(&self, cx: &Cx, item: &Item, p: P) -> Option<Mode> {
        let (bow, normal) = self.bow_of(cx, item)?;
        (geom::distance(bow.at, p) <= cx.reach(HANDLE_REACH)).then_some(Mode::Bow { id: item.id, bow, normal })
    }

    /// The double arrow square to the chord, over the bow's handle.
    pub(in crate::edit) fn bow_cursor(&self, cx: &Cx, item: &Item, p: P) -> Option<CursorIcon> {
        let (bow, normal) = self.bow_of(cx, item)?;
        (geom::distance(bow.at, p) <= cx.reach(HANDLE_REACH)).then(|| bow_cursor_of(normal))
    }

    /// The bow's landing: the handle goes by as far as the pointer, is snapped as a place is, and only its way square to the chord counts.
    pub(in crate::edit) fn land_bow(&mut self, cx: &Cx, g: &Gesture, (id, bow, normal): (u32, Bow, P), out: &mut Landing) {
        out.snap = false;
        let asked = (bow.at.0 + g.now.0 - g.origin.0, bow.at.1 + g.now.1 - g.origin.1);
        let mut marks = Vec::new();
        let to = self.land_place(cx, asked, g.alt, &[id], &mut marks);
        let along = (to.0 - bow.at.0) * normal.0 + (to.1 - bow.at.1) * normal.1;
        let landed = (bow.at.0 + normal.0 * along, bow.at.1 + normal.1 * along);
        if landed.0.is_finite() && landed.1.is_finite() {
            out.vertex = Some(landed);
            out.marks = marks;
        }
    }

    /// The button came up on the bow's handle: one `shape.segment_bend` through the place it landed on, in the step Size Object.
    pub(in crate::edit) fn finish_bow(&mut self, cx: &Cx, gesture: &Gesture, (id, bow): (u32, Bow)) {
        let Some(to) = gesture.landing.vertex else { return };
        if geom::distance(to, bow.at) < NO_CHANGE {
            return;
        }
        let bend = json!({"command": "shape.segment_bend",
            "params": {"id": id, "section": bow.section, "row": bow.row, "x": inch(to.0), "y": inch(to.1), "page": cx.page}});
        if self.run_edit("command.batch", &json!({"commands": [bend], "label": "Size Object"})).is_some() {
            self.keep_preview(cx.page, &[id]);
        }
    }

    /// Paints the handle on the bow of the one shape selected.
    pub(in crate::edit) fn paint_bow_handle(&self, painter: &Painter, t: &Tokens, cx: &Cx) {
        let Some((bow, _)) = self.single().and_then(|item| self.bow_of(cx, item)) else { return };
        paint_handle(painter, t, cx.screen_at(bow.at), false);
    }

    /// Paints the drag of the bow's handle: the arc the release would leave, and the handle where it lands.
    pub(in crate::edit) fn paint_bow_gesture(&self, painter: &Painter, t: &Tokens, cx: &Cx, gesture: &Gesture) {
        let Mode::Bow { id, bow, .. } = &gesture.mode else { return };
        let Some(to) = gesture.landing.vertex.filter(|_| gesture.landing.worked_out()) else { return };
        let draft = Draft::Bend { section: bow.section, row: bow.row, to };
        let outline = self.session.document().and_then(|doc| engine::outline(doc, cx.page, *id, &draft));
        for run in outline.unwrap_or_default() {
            let line: Vec<Pos2> = run.iter().map(|p| cx.screen_at(*p)).filter(|p| p.x.is_finite() && p.y.is_finite()).collect();
            if line.len() >= 2 {
                painter.add(Shape::line(line, Stroke::new(1.75, t.edit_line)));
            }
        }
        paint_handle(painter, t, cx.screen_at(to), false);
    }
}

/// The arrow over a handle that moves square to a chord whose direction square to it is `normal`: the one of the page's two it lies nearer to.
pub(in crate::edit) fn bow_cursor_of(normal: P) -> CursorIcon {
    if normal.0.abs() > normal.1.abs() { CursorIcon::ResizeHorizontal } else { CursorIcon::ResizeVertical }
}
