//! A save that a program asks for: its request is answered when the save has ended, with what the command answers.

use egui::Context;
use serde_json::Value;

use super::ask::{Ask, Asker};
use crate::app::DiacraftApp;
use crate::host::control::ControlRequest;
use crate::state::drawings::DrawingId;

/// The commands that save a drawing.
const SAVES: [&str; 2] = ["file.save", "file.save_as"];

impl DiacraftApp {
    /// Runs the save `command` of `request` in the open drawing `behind`, or in the one in front, and answers when it has ended. One of a drawing that is being saved waits for that save. → whether it
    /// does: any other command, and a save in the browser, which has no thread for it, is for the caller to run.
    pub(crate) fn save_for_program(
        &mut self,
        ctx: &Context,
        request: &ControlRequest,
        behind: Option<DrawingId>,
        command: &str,
        params: &Value,
    ) -> bool {
        let Some(command) = SAVES.into_iter().find(|save| *save == command) else { return false };
        if self.has_file_host() {
            return false;
        }
        let Some(drawing) = behind.or_else(|| self.drawings.front()) else { return false };
        let name = self.name_of_save(drawing, params);
        self.start_save(ctx, drawing, Ask::new(command, params.clone(), name, Asker::Program(request.later())), None);
        true
    }
}
