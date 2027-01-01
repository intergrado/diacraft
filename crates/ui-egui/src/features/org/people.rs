//! Org Chart, Organization Data, Export: the people of the drawing as a workbook or a CSV file, which the wizard of Import reads back
//! (`window.orgChartDo {op: "export", path?}`). The engine's `orgchart.export` writes the file; the window names it, says what it wrote, and
//! in the browser hands it to the person.

use std::path::{Path, PathBuf};

use diacraft_engine::file_access::ScopeHandle;
use diacraft_engine::{Result, org_import};
use diacraft_i18n::{reason, tl, tn};
use egui::Context;
use serde_json::{Value, json};

use super::refused;
use super::task::Task;
use crate::app::DiacraftApp;
use crate::dialogs::ask::{Replacing, is_there};
use crate::dialogs::reports_run::CSV_KIND;
use crate::files::chooser::Chooser;
use crate::files::export::ExportPicker;
use crate::files::file_dialog::FileDialog;
use crate::files::save_kinds::{SaveKind, SaveRequest, stem_of};
use crate::host::file_host::place;

const ID: &str = "window.orgChartDo";

/// The kinds of file, the workbook first, which is the one the dialog selects.
const KINDS: [SaveKind; 2] = [SaveKind { label: "Workbook (.xlsx)", extension: "xlsx" }, CSV_KIND];

/// The name of the file of a drawing that has no file of its own.
const UNNAMED: &str = "people";

impl DiacraftApp {
    /// Gives the window the Save dialog of the Org Chart tab's Export. Without one (and without a host for files), Export is greyed.
    pub fn with_org_people_picker(mut self, picker: ExportPicker) -> DiacraftApp {
        self.ui.org_jobs.people_picker = Some(picker);
        self
    }

    /// `op: "export"`: every page, to the file at `path` with one, else to the file the person names.
    pub(super) fn org_export(&mut self, path: Option<&str>) -> Result<()> {
        if let Some(path) = path {
            let typed = with_type(Path::new(path));
            // The browser has no folders: the file is made in the engine's memory under its name.
            let target = if self.has_file_host() { place(&file_name(&typed)) } else { typed };
            return self.org_write_people(&target);
        }
        if self.in_control_request {
            return Err(refused(ID, "a program's call opens no file dialog: give a `path`"));
        }
        self.org_export_verdict().map_err(|why| refused(ID, &why))?;
        self.commit_pending_text();
        let suggestion = self.suggested_people_name();
        if self.execute("orgchart.info", &json!({}))?["positions"].as_u64() == Some(0) {
            // A drawing with nobody in it writes nothing and needs no name: the command's own words say so.
            let answer = self.execute("orgchart.export", &json!({"path": suggestion}))?;
            self.ui.insert.note = answer["message"].as_str().map(|said| reason(said).into_owned());
            return Ok(());
        }
        // A browser with no dialog of its own to name a file downloads it under the suggested name.
        if self.hosting.host.as_ref().is_some_and(|host| !host.names_saves()) {
            return self.org_write_people(&place(&suggestion));
        }
        self.ui.org_jobs.ask(Task::People { suggestion });
        Ok(())
    }

    /// Whether Export can be used now, and if not why.
    pub(crate) fn org_export_verdict(&self) -> std::result::Result<(), String> {
        self.command_enabled("orgchart.relayout")?;
        if self.hosting.host.is_none() && self.ui.org_jobs.people_picker.is_none() {
            return Err("there is no file dialog in this build".to_owned());
        }
        match self.file_dialog_busy() {
            Some(words) => Err(words),
            None => Ok(()),
        }
    }

    /// The drawing's name with `.xlsx`, else `people.xlsx`, beside the drawing.
    fn suggested_people_name(&self) -> String {
        let drawing = self.session().drawing_path();
        let stem = drawing.and_then(Path::file_name).and_then(|name| name.to_str()).map_or(UNNAMED, stem_of);
        let name = format!("{stem}.xlsx");
        match drawing.and_then(Path::parent) {
            Some(folder) if !folder.as_os_str().is_empty() && !self.has_file_host() => folder.join(&name).to_string_lossy().into_owned(),
            _ => name,
        }
    }

    /// The Save dialog, on its thread or the page's. `None` when the window has none.
    pub(super) fn people_dialog(&mut self, ctx: &Context, suggestion: String) -> Option<Chooser> {
        if let Some(host) = self.hosting.host.clone() {
            let answer = host.choose_save(ctx, &SaveRequest { name: suggestion, kinds: KINDS.to_vec(), directory: None });
            return Some(self.chooser(FileDialog::OrgPeople, answer));
        }
        let picker = self.ui.org_jobs.people_picker.clone()?;
        match self.start_chooser(ctx, FileDialog::OrgPeople, "diacraft-org-people-dialog", move || picker(suggestion)) {
            Ok(chooser) => Some(chooser),
            Err(words) => {
                self.set_notice(&words);
                None
            }
        }
    }

    /// The dialog answered with `path`. The dialog asked about replacing the name it was given: a type the window adds is asked about here.
    pub(super) fn people_named(&mut self, ctx: &Context, path: PathBuf) {
        let typed = path.extension().is_none();
        let path = with_type(&path);
        if typed && !self.has_file_host() && path.to_str().is_some_and(|text| matches!(is_there(text), Ok(true))) {
            self.saving.replacing = Some(Replacing::People { path });
            self.saving.replacing_scope = ScopeHandle::capture();
            ctx.request_repaint();
            return;
        }
        self.org_export_and_say(&path);
    }

    /// Writes the people to `path` for a person, outside a command: what it says, or why it did not, goes in the status bar.
    pub(crate) fn org_export_and_say(&mut self, path: &Path) {
        match self.org_write_people(path) {
            Ok(()) => self.say_picture_note(),
            Err(e) => self.say_failure(&e),
        }
    }

    /// `orgchart.export` of every page to `path`, and what the status bar says of it.
    fn org_write_people(&mut self, path: &Path) -> Result<()> {
        let text = path.to_str().ok_or_else(|| refused(ID, "the name of the file is not text"))?;
        self.commit_pending_text();
        let answer = self.execute("orgchart.export", &json!({"path": text}))?;
        let Some(positions) = answer["positions"].as_u64().filter(|n| *n > 0) else {
            self.ui.insert.note = answer["message"].as_str().map(|said| reason(said).into_owned());
            return Ok(());
        };
        let head = exported_words(&diacraft_engine::shown(&file_name(path), 64), positions);
        let tail = import_refusal(positions, &answer["notes"]);
        self.ui.insert.note = Some(if tail.is_empty() { head.clone() } else { format!("{head} {tail}") });
        if self.has_file_host() {
            self.ui.org_jobs.hand_over(path.to_path_buf(), head, tail);
        }
        Ok(())
    }
}

/// `path` with `.xlsx` when it has no type. Another type is left for the command to refuse.
fn with_type(path: &Path) -> PathBuf {
    if path.extension().is_none() { path.with_extension("xlsx") } else { path.to_path_buf() }
}

fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

fn exported_words(name: &str, positions: u64) -> String {
    tn!(positions, "Exported {name}: {n} person.", "Exported {name}: {n} people.").replace("{name}", name)
}

/// One sentence more when Import would not take the file back: more people than it takes, or what the command's `notes` say it refuses.
fn import_refusal(positions: u64, notes: &Value) -> String {
    let most = u64::try_from(org_import::MAX_EMPLOYEES).unwrap_or(u64::MAX);
    if positions > most {
        return tl!("Import takes at most {n} people.").replace("{n}", &most.to_string());
    }
    let refuses = |note: &&str| note.contains(": an import takes at most ") || note.contains("an import cannot place");
    notes.as_array().into_iter().flatten().filter_map(Value::as_str).find(refuses).map_or_else(String::new, |note| reason(note).into_owned())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/org/people/tests.rs"]
mod tests;
