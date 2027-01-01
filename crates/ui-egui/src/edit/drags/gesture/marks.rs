//! A press on the marks of the one shape selected, and on all that stands round what is selected: which drag it starts.

use super::{Mode, OnClick, end_at, handle_at_where, rotation_handle};
use crate::app::DiacraftApp;
use crate::edit::geom::{self, P};
use crate::edit::overlay::select_look::OnBox;
use crate::edit::scene::{Item, Kind};
use crate::edit::{Cx, HANDLE_REACH};

impl DiacraftApp {
    /// A press on the marks of the one shape selected: the yellow handle at the end of a callout's leader, a control handle, a sizing handle,
    /// a connector's end, a side handle of a shape with two ends or the one on an arc's bow, the handle at the middle of a leg, and the rotation handle, in that order.
    /// → the drag it starts.
    pub(super) fn press_on_marks(&self, cx: &Cx, item: &Item, p: P) -> Option<Mode> {
        let reach = cx.reach(HANDLE_REACH);
        // The yellow handle at the end of a callout's leader (`callout.rs`).
        if let Some(mode) = self.press_on_tip(cx, item.id, p) {
            return Some(mode);
        }
        // A control handle of the shape (`controls.rs`), drawn over its sizing handles.
        if let Some(index) = self.control_press_at(cx, item, p) {
            return Some(Mode::Control { id: item.id, index });
        }
        match item.kind {
            Kind::Shape | Kind::Group if item.resizable() => {
                if let Some(basis) = item.basis()
                    && let Some(handle) = handle_at_where(&basis, p, cx, crate::window::theme::select::HANDLE, |h| item.takes_handle(h))
                {
                    return Some(Mode::Resize { id: item.id, handle, basis });
                }
            }
            Kind::Connector => {
                if let Some(end) = end_at(item, p, reach).filter(|_| !item.no_obj_handles) {
                    return Some(Mode::Reshape { id: item.id, end });
                }
                // A side handle of a shape with two ends and a height (`thickness.rs`) or the handle on a drawn arc's bow (`bow.rs`): the handles at the ends win.
                if let Some(mode) = self.press_on_side(cx, item, p).or_else(|| self.press_on_bow(cx, item, p)) {
                    return Some(mode);
                }
                // The handle at the middle of a leg (`legs.rs`).
                if let Some(mode) = self.press_on_leg(cx, item.id, p) {
                    return Some(mode);
                }
            }
            _ => {}
        }
        let (_, handle) = rotation_handle(item, cx).filter(|(_, handle)| geom::distance(*handle, p) <= reach)?;
        Some(Mode::Rotate { id: item.id, pin: item.pin, grab: handle, start: geom::normal_degrees(item.degrees), groups: item.groups_turn })
    }

    /// What the Pointer Tool takes before the shape under the pointer: a selected guide point, the pin, a mark of the one shape selected, a handle of
    /// the box round several shapes, or a line between two phases, in that order. `None`: none of them takes the press; `Some(None)`: the press is
    /// taken by a handle that has nothing to start (the selection is kept).
    pub(in crate::edit) fn press_around_selection(&mut self, cx: &Cx, p: P, additive: bool) -> Option<Option<(Mode, OnClick)>> {
        // The selected guide point is taken by its cross, whatever lies under it.
        if !additive
            && self.ensure_snap_page(cx.page)
            && let Some(point) = self.selected_point_hit(cx, p)
        {
            let held = self.session.document().map(|doc| diacraft_engine::snap::hold::followers(doc, cx.page, point.id)).unwrap_or_default();
            // Of several guides selected, the others move with the one pressed, by the same offset.
            let with: Vec<u32> = self.ui.edit.guides.iter().copied().filter(|id| *id != point.id).collect();
            return Some(Some((Mode::GuidePoint { id: point.id, at: point.at, held, with }, OnClick::Nothing)));
        }
        // The pin, when it shows, is drawn over the handles and takes the press before them (`pin.rs`).
        if let Some(mode) = self.press_on_pin(cx, p) {
            return Some(Some((mode, OnClick::Nothing)));
        }
        if let Some(mode) = self.single().and_then(|item| self.press_on_marks(cx, item, p)) {
            return Some(Some((mode, OnClick::Nothing)));
        }
        // The handles round several shapes: a handle stretches them as one, the rotation handle turns them as one. A press on one that has nothing to start keeps
        // the selection and starts nothing.
        match self.press_combined(cx, p) {
            OnBox::Start(mode) => return Some(Some((mode, OnClick::Nothing))),
            OnBox::Dead => return Some(None),
            OnBox::Off => {}
        }
        // A line between two phases is dragged by the far handle of the phase before it (`phase_line.rs`).
        if !additive && let Some(mode) = self.press_on_phase_line(cx, p) {
            return Some(Some((mode, OnClick::Nothing)));
        }
        None
    }
}
