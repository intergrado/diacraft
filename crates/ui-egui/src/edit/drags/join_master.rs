//! The drag of the Connector tool, from its press to the connector it makes (**Connector tool uses the selected master**): when a connector master is
//! selected in the Shapes window, the first one of the stencil on view as the drag begins, every connector drawn is of it; with none, the tool draws the plain one.

use std::sync::Arc;

use diacraft_engine::EngineError;
use diacraft_i18n::tl;
use serde_json::json;

use super::gesture::{Gesture, Mode, Target};
use super::live_ends::sent_end;
use crate::answer::id_of;
use crate::app::DiacraftApp;
use crate::edit::geom::{self, P};
use crate::edit::{Cx, POINT_REACH, Tool};

/// The connector master a drag of the Connector tool draws, kept from the start of the drag, so that a change of the selection during it does nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct JoinMaster {
    /// What `connector.add` takes as `stencil` and as `master`.
    stencil: String,
    master: String,
    /// What the status bar calls it.
    name: String,
}

/// What of the Shapes window the status bar last spoke of while the Connector tool was on: the stencil on view, the keys selected and the master they gave.
pub(crate) struct Followed {
    current: Option<String>,
    keys: Vec<String>,
    said: Option<JoinMaster>,
}

impl DiacraftApp {
    /// The press of the Connector tool at `p`: a connector from what is there, of the connector master selected.
    pub(in crate::edit) fn press_with_connector(&mut self, cx: &Cx, p: P) -> Mode {
        let master = self.selected_connector().map(Arc::new);
        Mode::Join { from: self.target_at(cx, p), master }
    }

    /// The release of the drag from `from`: the connector to what the pointer was let go on, of `master` when one was selected as the drag began.
    pub(in crate::edit) fn finish_join(&mut self, cx: &Cx, gesture: &Gesture, from: Target, master: Option<&JoinMaster>) {
        if self.keeps_the_refusal(gesture) {
            return;
        }
        // With no `snap` the begin is sent as the preview has it too (`sent_end`).
        let from = gesture.landing.start.filter(|_| !gesture.landing.snap).unwrap_or(from);
        let to = sent_end(gesture);
        // A short drag, or one that comes back to where it began, joins nothing.
        let travelled = geom::distance(gesture.origin, gesture.now) * cx.view.scale();
        if travelled < f64::from(POINT_REACH) || from == to {
            return;
        }
        // A free end is sent where the pointer was, with `snap`: the engine snaps it as the preview did, onto a connection point as glue.
        // With no master the tool makes the Dynamic connector, whatever stencils are open or on view.
        let mut params = json!({"from": from.param(), "to": to.param(), "page": cx.page, "context": "tool"});
        if let (Some(master), Some(map)) = (master, params.as_object_mut()) {
            map.insert("stencil".to_owned(), json!(master.stencil));
            map.insert("master".to_owned(), json!(master.master));
        }
        if let (true, Some(map)) = (gesture.landing.snap, params.as_object_mut()) {
            map.insert("snap".to_owned(), self.snap_param(cx));
        }
        match self.execute("connector.add", &params) {
            Ok(answer) => {
                if let Some(id) = id_of(&answer, "id") {
                    self.noted_snap(&answer);
                    self.keep_preview(cx.page, &[id]);
                    self.select(&[id]);
                }
            }
            // The stencil's file is on its way: the status bar says so, and the connector is drawn when it has come.
            Err(EngineError::NotLoaded { .. }) => {}
            Err(e) => self.say_failure(&e),
        }
    }

    /// Escape with the Connector tool on ends the connector master it draws: the Shapes window's selection goes with the tool.
    pub(in crate::edit) fn end_join_master(&mut self) {
        if self.ui.edit.tool == Tool::Connector && self.selected_connector().is_some() {
            self.ui.stencils.pane.selection.clear();
        }
    }

    /// Each frame: while the Connector tool is on, the status bar says which connector master it draws when that changes, and the file of the master's stencil is asked for.
    pub(crate) fn follow_join_master(&mut self, ctx: &egui::Context) {
        if self.ui.edit.tool != Tool::Connector {
            self.ui.stencils.followed = None;
            return;
        }
        let (current, keys) = (&self.ui.stencils.current, self.ui.stencils.pane.selection.keys());
        if self.ui.stencils.followed.as_ref().is_some_and(|seen| seen.current == *current && seen.keys == keys) {
            return;
        }
        let (current, keys) = (current.clone(), keys.to_vec());
        let said = self.ui.stencils.followed.take().and_then(|seen| seen.said);
        let master = self.selected_connector();
        if let Some(master) = master.as_ref().filter(|&master| said.as_ref() != Some(master)) {
            // i18n: Said while a connector is drawn with a master. {name} is the name of the master.
            self.set_notice(&tl!("Drawing with {name}.").replace("{name}", &master.name));
            self.ask_for_stencil_of(master);
            ctx.request_repaint();
        }
        self.ui.stencils.followed = Some(Followed { current, keys, said: master });
    }

    /// The first connector master in the selection of the stencil on view: one drawn along a line that is no part of a structure and no report.
    fn selected_connector(&mut self) -> Option<JoinMaster> {
        if self.ui.stencils.pane.selection.keys().is_empty() {
            return None;
        }
        let master = self.selected_masters().into_iter().find(|master| master.one_d && !master.part && !master.report)?;
        // A built-in stencil's master names no stencil of its own: the one it is listed under does.
        let stencil = master.stencil.or(master.member_of).or_else(|| master.home.map(|home| home.id)).or_else(|| self.current_stencil())?;
        Some(JoinMaster { stencil, master: master.id, name: master.name })
    }

    /// Asks for the file of the built-in stencil of `master`, which the browser fetches before a drop of it.
    fn ask_for_stencil_of(&mut self, master: &JoinMaster) {
        if self.stencil_list().iter().any(|stencil| stencil.builtin && stencil.id == master.stencil) {
            self.stencil_file_state(&master.stencil);
        }
    }
}
