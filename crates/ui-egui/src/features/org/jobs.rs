//! What the Org Chart tab has under way that takes more than a frame: the dialog that names the file of Export or the folder of Multiple Pictures, the read of that folder, and
//! the file the browser is still to be handed. A press asks ([`OrgJobs::ask`]), the next frame shows the dialog, and the answer is taken in a later frame
//! ([`DiacraftApp::advance_org`]), as a picture's is.

use std::path::PathBuf;

use egui::Context;
use serde_json::Value;

use super::task::Task;
use crate::app::DiacraftApp;
use crate::features::data::file::chooser_closed;
use crate::features::data::reads::DataRead;
use crate::files::chooser::{self, Answer, Chooser};
use crate::files::export::ExportPicker;
use crate::files::file_dialog::FileDialog;
use crate::files::folder_picker::FolderPicker;

/// The read of a folder of pictures: what the command was asked, the drawing it was asked of and the files to come.
struct Reading {
    params: Value,
    generation: u64,
    read: DataRead,
}

/// The dialogs and files of the Org Chart tab under way.
#[derive(Default)]
pub(crate) struct OrgJobs {
    /// The desktop app's Save dialog for the file of Export.
    pub(crate) people_picker: Option<ExportPicker>,
    /// The desktop app's dialog that chooses the folder of Multiple Pictures.
    pub(crate) folder_picker: Option<FolderPicker>,
    reading: Option<Reading>,
    /// Asked for by a press; the next frame shows the dialog.
    wanted: Option<Task>,
    /// The dialog on its thread, or the page's, until it answers.
    pick: Option<(Task, Chooser)>,
    /// A file the browser is to be handed: its place, and the words the status bar starts and ends with.
    handing: Option<(PathBuf, String, String)>,
}

impl OrgJobs {
    /// The next frame shows the dialog of `task`.
    pub(crate) fn ask(&mut self, task: Task) {
        self.wanted = Some(task);
    }

    /// The dialog that is asked for and not yet on the screen.
    pub(crate) fn dialog_wanted(&self) -> Option<FileDialog> {
        self.wanted.as_ref().map(Task::dialog)
    }

    /// The next frame hands the file at `path` to the browser.
    pub(crate) fn hand_over(&mut self, path: PathBuf, head: String, tail: String) {
        self.handing = Some((path, head, tail));
    }

    /// Whether a folder of pictures is being read.
    pub(crate) fn reading(&self) -> bool {
        self.reading.is_some()
    }

    /// The folder asked for with `params` of the drawing of `generation` is being read.
    pub(crate) fn read_started(&mut self, params: Value, generation: u64, read: DataRead) {
        self.reading = Some(Reading { params, generation, read });
    }

    /// Lets go of what was asked of the drawing that is gone. A dialog that is on the screen keeps its own count of it (`files/chooser.rs`). `true` when a folder that was being
    /// read is let go of: the person is to be told.
    pub(crate) fn forget_the_drawing(&mut self) -> bool {
        self.wanted = None;
        self.reading.take().is_some()
    }
}

impl DiacraftApp {
    /// Whether a dialog of the Org Chart tab is asked for or on the screen, or a folder of pictures is being read. **A caller that waits for the answer waits on this.**
    pub fn org_job_open(&self) -> bool {
        self.ui.org_jobs.wanted.is_some() || self.ui.org_jobs.pick.is_some() || self.ui.org_jobs.reading()
    }

    /// Shows the dialog a press asked for, takes its answer and what was read when they have come, and hands a file to the browser. Runs before every frame.
    pub(crate) fn advance_org(&mut self, ctx: &Context) {
        if let Some(task) = self.ui.org_jobs.wanted.take() {
            self.show_org_dialog(ctx, task);
        }
        self.take_org_answer(ctx);
        self.take_org_read(ctx);
        if let Some((path, head, tail)) = self.ui.org_jobs.handing.take() {
            self.hand_over(ctx, &path, &head, &tail);
        }
    }

    fn show_org_dialog(&mut self, ctx: &Context, task: Task) {
        match task {
            Task::People { suggestion } => {
                if let Some(chooser) = self.people_dialog(ctx, suggestion.clone()) {
                    self.ui.org_jobs.pick = Some((Task::People { suggestion }, chooser));
                }
            }
            Task::Pictures { page, generation } => {
                let Some(picker) = self.ui.org_jobs.folder_picker.clone() else { return };
                match self.start_chooser(ctx, FileDialog::PictureFolder, "diacraft-org-pictures-dialog", move || picker()) {
                    Ok(chooser) => self.ui.org_jobs.pick = Some((Task::Pictures { page, generation }, chooser)),
                    Err(words) => self.set_notice(&words),
                }
            }
        }
        ctx.request_repaint();
    }

    fn take_org_answer(&mut self, ctx: &Context) {
        let Some((task, mut waiting)) = self.ui.org_jobs.pick.take() else { return };
        let Some(answer) = waiting.take() else {
            ctx.request_repaint_after(chooser::POLL);
            self.ui.org_jobs.pick = Some((task, waiting));
            return;
        };
        match (answer, task) {
            (Answer::Chosen(path), Task::People { .. }) => self.people_named(ctx, path),
            (Answer::Chosen(folder), Task::Pictures { page, generation }) => self.folder_named(page, generation, &folder),
            (Answer::Failed, _) => self.set_notice(chooser_closed()),
            (Answer::Nothing, _) => {}
        }
        ctx.request_repaint();
    }

    /// A read asks for a frame when it is over.
    fn take_org_read(&mut self, ctx: &Context) {
        let Some(reading) = self.ui.org_jobs.reading.take() else { return };
        let Some(read) = reading.read.take() else {
            self.ui.org_jobs.reading = Some(reading);
            return;
        };
        self.pictures_read(reading.generation, &reading.params, read);
        ctx.request_repaint();
    }
}
