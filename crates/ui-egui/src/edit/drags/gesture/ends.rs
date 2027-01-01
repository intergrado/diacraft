//! The release of a drag of a connector's end: an AutoConnect arrow's and a handle of a connector (the Connector tool's is `join_master.rs`). Each sends one command, or none where the end is on a shape that it
//! may not join.

use serde_json::{Value, json};

use super::{Gesture, Target, Which};
use crate::app::DiacraftApp;
use crate::edit::connectors::autoconnect::Side;
use crate::edit::drags::live_ends::sent_end;
use crate::edit::{Cx, inch};

impl DiacraftApp {
    /// The button came up on a press that began on an AutoConnect arrow. A click joins the nearest neighbour in the arrow's direction, or makes a copy there; a drag onto a shape
    /// joins it, at the connection point or the place on its edge it was let go on, and **a drag onto a drawn line makes a connector whose end is loose at the place on the line
    /// nearest where it was let go**. A drag let go over bare page (or the shape it began on) makes nothing.
    pub(super) fn finish_arrow(&mut self, cx: &Cx, gesture: &Gesture, from: u32, side: Side) {
        if self.keeps_the_refusal(gesture) {
            return;
        }
        let mut params = json!({"from": from, "direction": side.word(), "page": cx.page});
        let Some(map) = params.as_object_mut() else { return };
        if !gesture.active {
            map.insert("existing".to_owned(), json!(true));
        } else {
            match gesture.target {
                Target::Point { id, .. } | Target::Shape(id)
                    if id != from && self.session.document().is_some_and(|doc| diacraft_engine::draw::pen::is_drawn_line(doc, cx.page, id)) =>
                {
                    map.insert("to".to_owned(), json!(id));
                    map.insert("at".to_owned(), json!([inch(gesture.now.0), inch(gesture.now.1)]));
                }
                Target::Along { id, at } if id != from => {
                    map.insert("to".to_owned(), json!(id));
                    map.insert("at".to_owned(), json!([inch(at.0), inch(at.1)]));
                }
                Target::Point { id, index, .. } if id != from => {
                    map.insert("to".to_owned(), json!(id));
                    map.insert("to_point".to_owned(), json!(index));
                }
                Target::Shape(id) if id != from => {
                    map.insert("to".to_owned(), json!(id));
                }
                _ => return,
            }
        }
        self.auto_run(cx.page, &params);
    }

    /// A handle of a connector let go: `connector.reconnect`.
    pub(super) fn finish_reshape(&mut self, cx: &Cx, gesture: &Gesture, id: u32, end: Which) {
        if self.keeps_the_refusal(gesture) {
            return;
        }
        let target = match sent_end(gesture) {
            Target::Guides { by, at } => json!({"guides": by.ids(), "x": inch(at.0), "y": inch(at.1)}),
            target => target.param(),
        };
        let mut params = json!({"id": id, "end": end.word(), "target": target, "page": cx.page});
        if let (true, Some(map)) = (gesture.landing.snap, params.as_object_mut()) {
            let mut snap = self.snap_param(cx);
            // The shapes the pointer came near, whose extension lines the preview pulled the end along (`extend.rs`).
            let hovered: Vec<Value> =
                self.ui.edit.extend.for_end().list().map(|over| json!({"shape": over.shape, "x": over.at.0, "y": over.at.1})).collect();
            if let (false, Some(snap)) = (hovered.is_empty(), snap.as_object_mut()) {
                snap.insert("hovered".to_owned(), json!(hovered));
            }
            map.insert("snap".to_owned(), snap);
        }
        if let Some(answer) = self.run_edit("connector.reconnect", &params) {
            self.noted_snap(&answer);
            self.keep_preview(cx.page, &[id]);
        }
    }
}
