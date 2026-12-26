//! A press on the marker of a sub-process page on the drawing area: let go where it was pressed it opens the page and changes no selection; dragged it moves
//! the shape; a selection handle under the pointer wins.

use egui::{Context, Modifiers, Pos2};

use super::gesture::{Mode, OnClick};
use crate::app::DiacraftApp;
use crate::edit::{Cx, Tool};
use crate::features::subprocess::marker::{Marker, Pressed};

impl DiacraftApp {
    /// The marker that answers a press at `at`: the Pointer Tool's, where no handle of the selection is.
    pub(in crate::edit) fn marker_answers(&self, cx: &Cx, at: Pos2) -> Option<Marker> {
        let busy = self.ui.edit.tool != Tool::Pointer || self.ui.edit.painter.is_some() || self.ui.edit.text.is_some() || self.auto_in_flyout(at);
        if busy {
            return None;
        }
        let marker = self.subprocess_marker_under(cx, at)?;
        self.handle_cursor(cx, cx.page_at(at)).is_none().then_some(marker)
    }

    /// The press of the drawing area at `at`: on a marker it is held for the marker and starts the move of its shape if it is dragged, else it is the gesture's.
    pub(in crate::edit) fn begin_canvas_press(&mut self, cx: &Cx, at: Pos2, mods: Modifiers) {
        self.ui.subprocess.pressed = None;
        let Some(marker) = self.marker_answers(cx, at) else { return self.begin_gesture(cx, at, mods) };
        let (selected, guides) = (self.ui.edit.selection.clone(), self.ui.edit.guides.clone());
        // With nothing selected no handle takes the press, and a shift held drops no shape.
        self.ui.edit.selection.clear();
        self.begin_gesture(cx, at, mods);
        let ids = if selected.contains(&marker.id) { selected.clone() } else { vec![marker.id] };
        self.ui.edit.selection.clone_from(&ids);
        self.ui.edit.selection_page = Some(cx.page);
        let is_locked = self.is_drawing_locked();
        if let Some(gesture) = self.ui.edit.gesture.as_mut() {
            (gesture.mode, gesture.on_click, gesture.held) = (Mode::Move { ids, copy: mods.command || mods.ctrl }, OnClick::Nothing, is_locked);
        }
        self.ui.subprocess.pressed = Some(Pressed { id: marker.id, link: marker.link, selected, guides });
    }

    /// The button let go at `at`: a press on a marker that did not become a drag opens its page where it was pressed, and leaves the selection as it was.
    pub(in crate::edit) fn release_canvas_press(&mut self, ctx: &Context, cx: &Cx, at: Pos2, mods: Modifiers) {
        let Some(pressed) = self.ui.subprocess.pressed.take() else { return self.finish_gesture(ctx, cx, at, mods) };
        self.update_gesture(cx, at, mods);
        // The simulation view let go of the drag.
        if self.ui.edit.gesture.is_none() {
            return;
        }
        if self.ui.edit.gesture.as_ref().is_some_and(|gesture| gesture.active) {
            return self.finish_gesture(ctx, cx, at, mods);
        }
        self.ui.edit.gesture = None;
        (self.ui.edit.selection, self.ui.edit.guides) = (pressed.selected, pressed.guides);
        if self.subprocess_marker_under(cx, at).is_some_and(|marker| marker.id == pressed.id) {
            self.follow_subprocess_link(pressed.id, &pressed.link);
        }
    }
}
