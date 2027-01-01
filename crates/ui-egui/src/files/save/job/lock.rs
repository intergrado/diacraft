//! The drawing that is being saved takes no changes until the save has ended: which commands are refused meanwhile, and why.

use diacraft_engine::{EngineError, Result, find_command};
use diacraft_i18n::tl;

use crate::app::DiacraftApp;
use crate::features::simulation::lock::changes_the_drawing;

/// The commands that the simulation view lets through and a save does not: what they do is in the file, or decides what is.
const HELD: &[&str] = &[
    "bpmn.resource_add",
    "bpmn.resource_delete",
    "bpmn.resource_set",
    "document.activate",
    "edit.redo",
    "edit.undo",
    "file.save",
    "file.save_as",
    "window.settings.set",
];

/// The commands that put another drawing in the place of the one in front. A person's New and Open are no such call: each waits for the save, and has a tab of its own.
const REPLACING: [&str; 2] = ["file.new", "file.open"];

/// The commands whose keys work while the drawing in front is being saved: they show another window, or are kept until the save has ended.
const BESIDE_A_SAVE: [&str; 4] = ["file.new", "window.closeView", "window.nextView", "window.previousView"];

impl DiacraftApp {
    /// Why the command `id` cannot run in the drawing in the window's fields: it is being saved, and the command would change it.
    pub(crate) fn refused_by_a_save(&self, id: &str) -> Option<String> {
        (self.is_saving_this_drawing() && is_held(id)).then(save_under_way)
    }

    /// The same of a command that would put another drawing in its place.
    pub(crate) fn replacing_refused_by_a_save(&self, id: &str) -> Option<String> {
        (self.is_saving_this_drawing() && REPLACING.contains(&id)).then(save_under_way)
    }

    /// Refuses `cmd` while the drawing in front is being saved.
    pub(crate) fn refuse_while_saving(&self, cmd: &str) -> Result<()> {
        if self.is_saving_this_drawing() { Err(EngineError::Disabled { cmd: cmd.to_owned(), reason: save_under_way() }) } else { Ok(()) }
    }
}

/// Whether the command `id` waits for the end of a save.
fn is_held(id: &str) -> bool {
    let is_of_a_run = id.starts_with("simulation.") && find_command(id).is_some_and(|spec| spec.journal);
    is_of_a_run || HELD.contains(&id) || changes_the_drawing(id)
}

/// Whether the key of the command `id` works while the drawing in front is being saved.
pub(crate) fn runs_beside_a_save(id: &str) -> bool {
    BESIDE_A_SAVE.contains(&id)
}

/// What a person or a program is told that asks for what has to wait.
pub(crate) fn save_under_way() -> String {
    // i18n: Said when a person or a program tries to change a drawing while its file is being written.
    tl!("A save is under way. Try again when it has ended.").to_owned()
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/files/save/job/lock/tests.rs"]
mod tests;
