//! Org Chart, Picture, Insert Picture, Multiple Pictures: the pictures of a folder, each file named after a person (`window.orgChartDo {op: "pictures", path?}`).
//! The engine's `orgchart.pictures_from_folder` reads them and puts them on; the window asks for the folder, has it read beside its own thread and says who got none.

use std::path::Path;

use diacraft_engine::{FilesRead, Result};
use diacraft_i18n::{tl, tn};
use serde_json::{Value, json};

use super::refused;
use super::task::Task;
use crate::app::DiacraftApp;

const ID: &str = "window.orgChartDo";

const PICTURES: &str = "orgchart.pictures_from_folder";

/// The most names of people without a picture that the status bar gives.
const NAMES_SAID: usize = 3;

impl DiacraftApp {
    /// `op: "pictures"` on `page`: from the folder at `path` with one, else from the folder the person chooses.
    pub(super) fn org_pictures(&mut self, page: u32, path: Option<&str>) -> Result<()> {
        if let Some(folder) = path {
            let answer = self.execute(PICTURES, &json!({"folder": folder, "page": page}))?;
            self.ui.insert.note = Some(pictures_words(&answer));
            return Ok(());
        }
        if self.in_control_request {
            return Err(refused(ID, "a program's call opens no file dialog: give a `path`"));
        }
        self.org_pictures_verdict().map_err(|why| refused(ID, &why))?;
        self.commit_pending_text();
        let generation = self.ui.generation;
        self.ui.org_jobs.ask(Task::Pictures { page, generation });
        Ok(())
    }

    /// Whether Multiple Pictures can be used now, and if not why.
    pub(crate) fn org_pictures_verdict(&self) -> std::result::Result<(), String> {
        self.command_enabled("orgchart.relayout")?;
        if self.has_file_host() {
            return Err(tl!("a browser cannot open a folder: Insert Picture puts on one at a time").to_owned());
        }
        if self.ui.org_jobs.folder_picker.is_none() {
            return Err("there is no file dialog in this build".to_owned());
        }
        if self.ui.org_jobs.reading() {
            return Err(tl!("the pictures of a folder are being read").to_owned());
        }
        match self.file_dialog_busy() {
            Some(words) => Err(words),
            None => Ok(()),
        }
    }

    /// The folder dialog answered with `folder`, for `page` of the drawing of `generation`.
    pub(super) fn folder_named(&mut self, page: u32, generation: u64, folder: &Path) {
        if generation != self.ui.generation {
            self.tell_that_the_drawing_changed();
            return;
        }
        if let Err(e) = self.start_pictures_read(page, folder) {
            self.say_failure(&e);
        }
    }

    fn start_pictures_read(&mut self, page: u32, folder: &Path) -> Result<()> {
        let text = folder.to_str().ok_or_else(|| refused(ID, "the name of the folder is not text"))?;
        let params = json!({"folder": text, "page": page});
        match self.read_for_command(PICTURES, &params)? {
            Some(read) => self.ui.org_jobs.read_started(params, self.ui.generation, read),
            None => {
                let answer = self.execute(PICTURES, &params)?;
                self.set_notice(&pictures_words(&answer));
            }
        }
        Ok(())
    }

    /// The folder asked of the drawing of `generation` has been read: the pictures go on, and the status bar says who has none.
    pub(super) fn pictures_read(&mut self, generation: u64, params: &Value, read: Result<FilesRead>) {
        if generation != self.ui.generation {
            self.tell_that_the_drawing_changed();
            return;
        }
        self.commit_pending_text();
        match read.and_then(|files| self.execute_read(PICTURES, params, files)) {
            Ok(answer) => self.set_notice(&pictures_words(&answer)),
            Err(e) => self.say_failure(&e),
        }
    }
}

/// What the status bar says of the answer of `orgchart.pictures_from_folder`.
fn pictures_words(answer: &Value) -> String {
    let given = answer["given"].as_u64().unwrap_or(0);
    let passed_over = &answer["passed_over"];
    let passed = passed_over["count"].as_u64().unwrap_or(0);
    if given == 0 && passed == 0 {
        return tl!("No file in this folder has the name of a person of this chart.").to_owned();
    }
    let mut said = Vec::new();
    if given > 0 {
        said.push(tn!(given, "{n} person got a picture.", "{n} people got a picture."));
    }
    let missing = answer["without_picture"]["count"].as_u64().unwrap_or(0);
    if missing > 0 {
        said.push(without_picture_words(&answer["without_picture"]["first"], missing));
    }
    // The list holds the files that were passed over and the positions that could not take theirs, which have an `id`.
    let positions = passed_over["first"].as_array().map_or(0, |all| all.iter().filter(|one| one.get("id").is_some()).count());
    let files = passed.saturating_sub(u64::try_from(positions).unwrap_or(u64::MAX));
    if files > 0 {
        said.push(tn!(files, "{n} file could not be read.", "{n} files could not be read."));
    }
    said.join(" ")
}

/// "No picture for 5: A, B, C and 2 more.", with `names` the first of the `missing` people.
fn without_picture_words(names: &Value, missing: u64) -> String {
    let first: Vec<&str> = names.as_array().into_iter().flatten().filter_map(Value::as_str).take(NAMES_SAID).collect();
    let more = missing.saturating_sub(u64::try_from(first.len()).unwrap_or(u64::MAX));
    let words = if more == 0 { tl!("No picture for {n}: {names}.") } else { tl!("No picture for {n}: {names} and {m} more.") };
    // The names go in last: a name may hold the text of a mark.
    words.replace("{n}", &missing.to_string()).replace("{m}", &more.to_string()).replace("{names}", &first.join(", "))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/org/photos/tests.rs"]
mod tests;
