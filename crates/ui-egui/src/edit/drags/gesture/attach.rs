//! A move of one event that lands on the outline of an activity: the drag shows it, and the release moves it and attaches it in one undo step.

use diacraft_engine::draw::attached::{attached_activity, is_event};
use diacraft_i18n::nc_;
use serde_json::{Value, json};

use super::{Gesture, Landing, NO_CHANGE};
use crate::app::DiacraftApp;
use crate::edit::{Cx, inch};

impl DiacraftApp {
    /// Where the move of the one event `ids` lands: its middle pulled onto the outline it is on, and no other snap. Nothing for a copy-drag, for several shapes, for a shape that is no event and for one
    /// that its move locks would keep from the line.
    pub(super) fn land_attach(&self, cx: &Cx, g: &mut Gesture, ids: &[u32], copy: bool, out: &mut Landing) {
        let [id] = ids else { return };
        if copy || !self.moves_an_event(cx.page, g, *id) {
            return;
        }
        let Some(middle) = self.ui.edit.scene.as_ref().and_then(|scene| scene.get(*id)).map(|item| item.centre()) else { return };
        let (held, _) = g.raw_delta();
        let Some(place) = self.event_place(cx, (middle.0 + held.0, middle.1 + held.1)) else { return };
        let delta = (place.at.0 - middle.0, place.at.1 - middle.1);
        if g.gone(*id, delta) != delta {
            return;
        }
        out.delta = delta;
        out.attach = Some(place);
        out.marks.clear();
        out.places.clear();
        out.group = None;
        out.snap = false;
    }

    /// Whether the one shape `id` that `g` moves is an event: read once for the drag, and again only when the drawing changes, so that a move of the pointer looks no shape up on the page.
    fn moves_an_event(&self, page: u32, g: &mut Gesture, id: u32) -> bool {
        let key = (self.ui.generation, self.session.revision());
        match g.event {
            Some((read, is_one)) if read == key => is_one,
            _ => {
                let is_one = self.session.document().is_some_and(|doc| is_event(doc, page, id));
                g.event = Some((key, is_one));
                is_one
            }
        }
    }

    /// Releases the move of the one event `ids` whose landing is on an outline: the move and the attach in one undo step. → whether the landing was one, so that nothing else moves the shapes.
    pub(super) fn finish_attach_move(&mut self, cx: &Cx, gesture: &Gesture, ids: &[u32]) -> bool {
        let Some(place) = gesture.landing.attach else { return false };
        let [id] = ids else { return false };
        let (dx, dy) = gesture.move_delta();
        let is_moved = dx.abs() >= NO_CHANGE || dy.abs() >= NO_CHANGE;
        if !is_moved && self.session.document().and_then(|doc| attached_activity(doc, cx.page, *id)) == Some(place.activity) {
            return true;
        }
        let attach: Value = json!({
            "command": "container.attach_edge",
            "params": {"id": id, "container": place.activity, "edge": place.edge.word(), "along": inch(place.along), "page": cx.page},
        });
        let mut commands = Vec::with_capacity(2);
        if is_moved {
            commands.push(json!({
                "command": "shape.move",
                "params": {"ids": ids, "dx": inch(dx), "dy": inch(dy), "page": cx.page, "zoom": cx.view.scale()},
            }));
        }
        commands.push(attach);
        if self.run_edit("command.batch", &json!({"commands": commands, "label": nc_!("command", "Attach Event")})).is_some() {
            self.keep_preview(cx.page, ids);
            self.say_attached(cx.page, place.activity);
        }
        true
    }
}
