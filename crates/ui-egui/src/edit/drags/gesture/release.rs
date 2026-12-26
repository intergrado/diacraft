//! The release of a move: to another page by its tab, as copies, onto an activity's outline or as an ordinary move.

use serde_json::json;

use super::{Gesture, NO_CHANGE};
use crate::answer::ids_of;
use crate::app::DiacraftApp;
use crate::edit::{Cx, inch};

impl DiacraftApp {
    /// A move lets go: on a page tab it goes to that page (`shape.transfer_page`), anywhere else it is an ordinary move.
    pub(super) fn drop_move(&mut self, cx: &Cx, gesture: &Gesture, ids: &[u32], copy: bool) {
        // A member that its group holds goes nowhere, not to another page either.
        if gesture.held {
            return;
        }
        match self.ui.tabs.transfer_target() {
            Some(page) => self.finish_page_transfer(cx.page, page, ids, copy),
            None => self.finish_move(cx, gesture, ids, copy),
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
            let mut params = json!({"ids": ids, "dx": inch(dx), "dy": inch(dy), "page": cx.page, "zoom": cx.view.scale()});
            // Copies let go over a group that takes drops join it.
            if let (Some(group), Some(map)) = (landing.group, params.as_object_mut()) {
                map.insert("into_group".to_owned(), json!(group));
            }
            if let Some(answer) = self.run_edit("shape.duplicate", &params) {
                let made = ids_of(&answer, "ids");
                self.select(&made);
                self.keep_preview(cx.page, &made);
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
