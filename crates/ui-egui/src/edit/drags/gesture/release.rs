//! The release of a move: to another page by its tab, as copies, onto an activity's outline or as an ordinary move.

use egui::Pos2;
use serde_json::json;

use super::{Gesture, Mode, NO_CHANGE, OnClick};
use crate::answer::ids_of;
use crate::app::DiacraftApp;
use crate::edit::drags::together::Act;
use crate::edit::{Cx, inch};

impl DiacraftApp {
    /// Whether the drag in progress is a copy: the copy key is held now and the release will duplicate the shapes.
    pub fn drag_is_copy(&self) -> bool {
        self.ui.edit.gesture.as_ref().is_some_and(|g| g.active && matches!(g.mode, Mode::Move { copy: true, .. }))
    }

    /// The shapes a move carries once the pointer, now at `pointer`, has made it a drag: none for a member its group holds, which moves nothing.
    pub(crate) fn shapes_being_moved(&self, pointer: Pos2) -> Option<Vec<u32>> {
        let gesture = self.ui.edit.gesture.as_ref().filter(|gesture| !gesture.held)?;
        match &gesture.mode {
            Mode::Move { ids, .. } if self.is_moving_shapes(Some(pointer)) => Some(ids.clone()),
            _ => None,
        }
    }

    /// A move lets go: on a page tab it goes to that page (`shape.transfer_page`), anywhere else it is an ordinary move.
    pub(super) fn drop_move(&mut self, cx: &Cx, gesture: &Gesture, ids: &[u32], copy: bool) {
        // A Ctrl press on a shape that was not selected moved it as a plain drag does: it is selected when the button comes up.
        if !copy && matches!(gesture.on_click, OnClick::Toggle(_)) {
            self.select(ids);
        }
        // A member that its group holds goes nowhere, not to another page either.
        if gesture.held {
            return;
        }
        match self.ui.tabs.transfer_target() {
            Some(page) => self.finish_page_transfer(cx.page, page, ids, copy),
            None => {
                self.ui.edit.look.let_go(gesture.moves_by());
                self.finish_move(cx, gesture, ids, copy);
            }
        }
    }

    fn finish_page_transfer(&mut self, source: u32, page: u32, ids: &[u32], copy: bool) {
        let Some(answer) = self.run_edit("shape.transfer_page", &json!({"page":source, "to":page, "ids":ids, "copy":copy})) else { return };
        if let Err(error) = self.show_page_of_step(&json!(page)) {
            self.say_failure(&error);
            return;
        }
        self.select(&ids_of(&answer, "ids"));
    }

    fn finish_move(&mut self, cx: &Cx, gesture: &Gesture, ids: &[u32], copy: bool) {
        let landing = &gesture.landing;
        let (dx, dy) = gesture.move_delta();
        if copy {
            // A copy-drag: the originals stay and the copies are where the drag landed (`shape.duplicate` takes no `snap`, so the
            // distance sent is the one the snap gave); the copies are selected. A drag that ends where it began copies nothing.
            if dx.abs() < NO_CHANGE && dy.abs() < NO_CHANGE {
                return;
            }
            let mut originals = ids.to_vec();
            originals.extend(self.guides_for(Act::Copy));
            let mut params = json!({"ids": originals, "dx": inch(dx), "dy": inch(dy), "page": cx.page, "zoom": cx.view.scale()});
            // Copies let go over a group that takes drops join it.
            if let (Some(group), Some(map)) = (landing.group, params.as_object_mut()) {
                map.insert("into_group".to_owned(), json!(group));
            }
            if let Some(answer) = self.run_edit("shape.duplicate", &params) {
                let made = ids_of(&answer, "ids");
                self.select(&made);
                self.select_found_guides(&made);
                self.keep_preview(cx.page, &made);
                self.after_user_copy(cx.page, &made);
            }
            return;
        }
        // A connector with both ends glued stays with its shapes; sending it would change nothing.
        if self.ui.edit.scene.is_none() {
            return;
        }
        let moving = self.moving_of(ids);
        if self.finish_attach_move(cx, gesture, &moving) || moving.is_empty() || (dx.abs() < NO_CHANGE && dy.abs() < NO_CHANGE) {
            return;
        }
        if self.finish_move_together(cx, &moving, (dx, dy)) {
            return;
        }
        // With `snap` the distance the pointer gave is sent, with the axis Shift keeps it to (`lock`), and the engine holds and snaps it as the preview did, and holds the
        // shapes to a guide it pulled them to; without, the distance the preview showed (held to its axis by the window).
        let mut params = if landing.snap && landing.worked_out() {
            let mut snap = self.snap_param(cx);
            if let (Some(axis), Some(words)) = (landing.lock, snap.as_object_mut()) {
                words.insert("lock".to_owned(), json!(axis.name()));
            }
            json!({"ids": moving, "dx": inch(landing.raw.0), "dy": inch(landing.raw.1), "page": cx.page, "snap": snap})
        } else {
            json!({"ids": moving, "dx": inch(dx), "dy": inch(dy), "page": cx.page, "zoom": cx.view.scale()})
        };
        // The shapes let go over a group that takes drops join it, in the same step as the move.
        if let (Some(group), Some(map)) = (landing.group, params.as_object_mut()) {
            map.insert("into_group".to_owned(), json!(group));
        }
        let were_attached = self.attached_among(cx.page, &moving);
        if let Some(answer) = self.run_edit("shape.move", &params) {
            self.noted_snap(&answer);
            self.keep_preview(cx.page, &[moving.as_slice(), gesture.along()].concat());
            self.say_if_let_go(cx.page, &were_attached);
        }
    }
}
