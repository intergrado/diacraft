//! The Run Report step of the Reports dialog.
//!
//! Laid out as the reference's Run Report box: Select report format (Table on the page, the default, or CSV file), and for a CSV file Save report as
//! with Browse, a Separator (Comma, Semicolon, Tab) and Pages (This page, All pages), then OK and Cancel. OK places the table with `report.run`, or
//! starts a job that writes the file with `report.export` beside the window's thread, which says `Exported <file name>: <n> rows.` when it ends; a
//! report that matches nothing or cannot be written opens the step again with the words ([`ReportRun`]). The choices and the folder last written to are
//! kept for the session ([`Choices`]). A typed name with no folder goes in the folder of the drawing's file or the folder last written to, and a drawing
//! with neither asks for a path; a name with no type gets `.csv`, another type is refused in words, and a name already there is asked about on the card
//! Export and Save use. In the browser the file is made in the engine's memory and handed over as an export is (`FileHost::deliver`): the box
//! holds a file name alone, and Browse is there where the host has a dialog of its own to name a file. `docs/commands/file.md`, "Shape reports", gives
//! the rules.

mod choices;
mod report_run;
mod run_step;

pub use choices::Choices;

pub(crate) use report_run::ReportRun;
pub(crate) use run_step::RunStep;

use std::path::Path;

use diacraft_engine::file_access::ScopeHandle;
use diacraft_i18n::{context_text, filled, nc_, reason, tl};
use egui::{Context, RichText, Ui, vec2};

use crate::app::DiacraftApp;
use crate::dialogs::ask::{Replacing, is_there};
use crate::files::export::{UNDER_WAY, is_own_file, own_file_text};
use crate::files::file_dialog::FileDialog;
use crate::files::save_kinds::{SaveKind, SaveRequest};
use crate::host::file_host::{NameChange, NameNote, written};
use crate::window::theme::{self, Tokens, size};

/// The one kind of file a report is written as.
pub(crate) const CSV_KIND: SaveKind = SaveKind { label: "CSV file (.csv)", extension: "csv" };

/// The separators, as the engine names them and as the list shows them.
const SEPARATORS: [(&str, &str); 3] =
    [("comma", nc_!("dialog.reports", "Comma")), ("semicolon", nc_!("dialog.reports", "Semicolon")), ("tab", nc_!("dialog.reports", "Tab"))];

/// The most characters the box for the file's name takes.
const PATH_CHARS: usize = 1024;

/// What the step's controls asked for in one frame.
#[derive(Default)]
pub(crate) struct StepAsked {
    pub(crate) ok: bool,
    pub(crate) cancel: bool,
    pub(crate) browse: bool,
}

impl DiacraftApp {
    /// The path the box starts with: the report's name with `.csv`, in the folder last written to or in the folder of the drawing's file. In the browser, the name alone.
    pub(crate) fn default_report_path(&self, report_name: &str) -> String {
        let name = default_name(report_name);
        if self.has_file_host() {
            return name;
        }
        let folder = self.ui.report_run.folder.clone().or_else(|| self.session().drawing_path().and_then(Path::parent).map(Path::to_path_buf));
        match folder {
            Some(folder) if !folder.as_os_str().is_empty() => folder.join(&name).to_string_lossy().into_owned(),
            _ => name,
        }
    }

    /// Whether the step has a Save dialog to offer behind Browse: the app's, or the browser host's own.
    pub(crate) fn can_browse_report(&self) -> bool {
        match &self.hosting.host {
            Some(host) => host.names_saves(),
            None => self.exporting.csv_picker.is_some(),
        }
    }

    /// Browse: asks for a file with the dialog, on a thread of its own as every file dialog is.
    pub(crate) fn browse_report_file(&mut self, ctx: &Context) {
        let Some(typed) = self.ui.reports_dialog.as_ref().and_then(|d| d.step.as_ref()).map(|s| s.path.clone()) else { return };
        let name = match file_part(&typed) {
            "" => "report.csv".to_owned(),
            other => other.to_owned(),
        };
        if let Some(busy) = self.file_dialog_busy() {
            self.say_in_step(&busy);
            return;
        }
        let hosted = self.hosting.host.is_some();
        let pick = if let Some(host) = self.hosting.host.clone() {
            if !host.names_saves() {
                return;
            }
            let answer = host.choose_save(ctx, &SaveRequest { name, kinds: vec![CSV_KIND], directory: None });
            Some(self.chooser(FileDialog::ReportFile, answer))
        } else if let Some(picker) = self.exporting.csv_picker.clone() {
            match self.start_chooser(ctx, FileDialog::ReportFile, "diacraft-report-dialog", move || picker(name)) {
                Ok(chooser) => Some(chooser),
                Err(words) => {
                    self.say_in_step(&words);
                    None
                }
            }
        } else {
            None
        };
        if let Some(step) = self.ui.reports_dialog.as_mut().and_then(|d| d.step.as_mut()) {
            step.pick = pick;
            step.host_pick = hosted;
        }
    }

    fn say_in_step(&mut self, words: &str) {
        if let Some(step) = self.ui.reports_dialog.as_mut().and_then(|d| d.step.as_mut()) {
            step.message = Some(words.to_owned());
        }
    }

    /// OK: a table is placed on the page as Run places it, and a CSV file is written by a job that runs `report.export`.
    pub(crate) fn run_report_step(&mut self, ctx: &Context) {
        let Some(csv) = self.ui.reports_dialog.as_ref().and_then(|d| d.step.as_ref()).map(|s| s.csv) else { return };
        if csv {
            self.export_report_csv(ctx);
        } else {
            self.run_reports_table();
        }
    }

    /// Where a name typed in the box is written: its folder, its type, and in the browser a place in the engine's memory. The words of a refusal, otherwise.
    fn report_target(&self, step_path: &str, hosted: Option<&Path>) -> Result<String, String> {
        let typed = step_path.trim();
        if typed.is_empty() {
            return Err("Type a name for the report's file, or choose one with Browse.".to_owned());
        }
        if self.has_file_host() {
            let name = with_csv_type(file_part(typed))?;
            let place = match hosted {
                Some(place) if place.file_name().and_then(|n| n.to_str()) == Some(name.as_str()) => place.to_path_buf(),
                // The box showed the name the download will have (`name_note.rs`): `place` has nothing left to change, so nothing more is said of it.
                _ => crate::host::file_host::place(&written(&name).0),
            };
            return Ok(place.to_string_lossy().into_owned());
        }
        let named = with_csv_type(typed)?;
        let path = Path::new(&named);
        if path.is_absolute() {
            return Ok(named);
        }
        // A name with no folder goes beside the drawing, or where the last report went.
        let folder = self.ui.report_run.folder.clone().or_else(|| self.session().drawing_path().and_then(Path::parent).map(Path::to_path_buf));
        match folder.filter(|f| !f.as_os_str().is_empty()) {
            Some(folder) => Ok(folder.join(path).to_string_lossy().into_owned()),
            None => Err("This drawing has no folder yet: type the whole path of the file, or choose it with Browse.".to_owned()),
        }
    }

    /// OK with a CSV file: once the name and the export are settled, and a file of that name is asked about, the report for the page on view or for every page is written by a job
    /// (`reports_run/report_run.rs`).
    fn export_report_csv(&mut self, ctx: &Context) {
        let Some(page) = self.current_page() else { return };
        let Some((chosen, step)) = self.ui.reports_dialog.as_ref().and_then(|d| Some((d.chosen, d.step.as_ref()?))) else { return };
        let (typed, separator, all_pages, browsed, hosted) = (step.path.clone(), step.separator, step.all_pages, step.browsed, step.hosted.clone());
        let target = match self.report_target(&typed, hosted.as_deref()) {
            Ok(target) => target,
            Err(words) => {
                self.say_in_step(&words);
                return;
            }
        };
        if let Some(words) = self.why_no_report_now(&target) {
            self.say_in_step(&words);
            return;
        }
        let run = ReportRun { chosen, typed, target, separator, all_pages, page, browsed, hosted, drawing: self.ui.generation };
        // A file that is there is replaced only once the person says so on the card (a file Browse chose with its `.csv` was asked about by the dialog).
        if !run.browsed && !self.has_file_host() {
            match is_there(&run.target) {
                Ok(false) => {}
                Ok(true) => {
                    self.saving.replacing = Some(Replacing::Report(run));
                    self.saving.replacing_scope = ScopeHandle::capture();
                    ctx.request_repaint();
                    return;
                }
                // A program's path outside the folders granted for writing: the words do not say whether a file is there.
                Err(refusal) => {
                    let words =
                        filled(tl!("{name} was not exported: {why}."), &[("name", &shown_name(&run.target)), ("why", &reason(&refusal.to_string()))]);
                    self.say_in_step(&words);
                    return;
                }
            }
        }
        self.start_report_export(ctx, run);
    }

    /// Why no job may write `target` now, in words: an export or its dialog is under way, or the name leads to the drawing's own file, which the job's copy of the drawing does not know.
    fn why_no_report_now(&self, target: &str) -> Option<String> {
        if self.export_dialog_open() {
            return self.file_dialog_busy();
        }
        let name = shown_name(target);
        if self.exporting_now() || self.export_waits() {
            return Some(filled(tl!("{name} was not exported: {why}."), &[("name", &name), ("why", &reason(UNDER_WAY))]));
        }
        let own = [self.session().path(), self.session().drawing_path()];
        own.into_iter().any(|own| is_own_file(Path::new(target), own)).then(|| own_file_text(&name))
    }
}

/// Draws the step's controls, noting each as an element for the window state.
pub(crate) fn draw_step(
    ui: &mut Ui,
    t: &Tokens,
    step: &mut RunStep,
    can_browse: bool,
    hosted: bool,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) -> StepAsked {
    let mut asked = StepAsked::default();
    let label = |text: &str| RichText::new(text.to_owned()).font(theme::font(size::LABEL)).color(t.text);
    ui.label(RichText::new(tl!("Run Report")).font(theme::font(size::TAB + 1.0)).color(t.text));
    ui.add_space(6.0);
    ui.label(RichText::new(tl!("Select report format")).font(theme::font(size::LABEL)).color(t.text_dim));
    for (csv, name, words) in [(false, "table", tl!("Table on the page")), (true, "csv", tl!("CSV file"))] {
        let r = ui.radio(step.csv == csv, label(words));
        seen.push((format!("runreport.format.{name}"), r.rect, true));
        if r.clicked() {
            step.csv = csv;
            step.message = None;
        }
    }
    if step.csv {
        ui.add_space(6.0);
        ui.label(RichText::new(tl!("Save report as")).font(theme::font(size::LABEL)).color(t.text_dim));
        ui.horizontal(|ui| {
            let room = (ui.available_width() - if can_browse { 96.0 } else { 0.0 }).max(80.0);
            let edit = ui.add(egui::TextEdit::singleline(&mut step.path).desired_width(room).char_limit(PATH_CHARS).font(theme::font(size::LABEL)));
            edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "runreport.path"));
            seen.push(("runreport.path".to_owned(), edit.rect, true));
            if edit.changed() {
                step.edited();
            }
            if can_browse {
                let b = ui.add_enabled(step.pick.is_none(), egui::Button::new(label(tl!("Browse..."))).min_size(vec2(84.0, 22.0)));
                seen.push(("runreport.browse".to_owned(), b.rect, step.pick.is_none()));
                if b.clicked() {
                    asked.browse = true;
                }
            }
        });
        if hosted && let Some(note) = hosted_note(&step.path) {
            seen.push(("runreport.written".to_owned(), note.show(ui, t), true));
        }
        ui.add_space(6.0);
        ui.label(RichText::new(tl!("Separator")).font(theme::font(size::LABEL)).color(t.text_dim));
        ui.horizontal(|ui| {
            for (word, words) in SEPARATORS {
                let r = ui.radio(step.separator == word, label(context_text("dialog.reports", words)));
                seen.push((format!("runreport.separator.{word}"), r.rect, true));
                if r.clicked() {
                    step.separator = word;
                }
            }
        });
        ui.add_space(6.0);
        ui.label(RichText::new(tl!("Pages")).font(theme::font(size::LABEL)).color(t.text_dim));
        ui.horizontal(|ui| {
            for (all, name, words) in [(false, "this", tl!("This page")), (true, "all", tl!("All pages"))] {
                let r = ui.radio(step.all_pages == all, label(words));
                seen.push((format!("runreport.pages.{name}"), r.rect, true));
                if r.clicked() {
                    step.all_pages = all;
                }
            }
        });
    }
    ui.add_space(4.0);
    if let Some(message) = &step.message {
        let said = ui.add(egui::Label::new(RichText::new(reason(message)).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("runreport.message".to_owned(), said.rect, true));
        ui.add_space(4.0);
    }
    ui.horizontal(|ui| {
        // The step is the Reports dialog's tab `run` (`help/context.rs`): its help button and F1 open the topic's CSV section.
        crate::window::widgets::dialog_help(ui, "reports", Some("run"));
        for (words, key, primary) in [(tl!("OK"), "runreport.ok", true), (tl!("Cancel"), "runreport.cancel", false)] {
            let b = ui.add(egui::Button::new(label(words)).min_size(vec2(84.0, 26.0)));
            seen.push((key.to_owned(), b.rect, true));
            if b.clicked() {
                if primary { asked.ok = true } else { asked.cancel = true }
            }
        }
    });
    asked
}

/// What the browser's file of a report is named, where that is not what stands in the box: a folder is taken off, and a name is cut and cleaned as any file's.
fn hosted_note(typed: &str) -> Option<NameNote> {
    let typed = typed.trim();
    let part = file_part(typed);
    let name = with_csv_type(part).ok()?;
    NameNote::of(&name).or_else(|| (part != typed).then(|| NameNote::changed(name, NameChange { cut: false, replaced: true })))
}

/// The name a report's file is first called: the report's own name with `.csv`.
fn default_name(name: &str) -> String {
    format!("{name}.csv")
}

/// The file name part of `typed`, the whole of it when it holds no separator.
fn file_part(typed: &str) -> &str {
    Path::new(typed.trim()).file_name().and_then(|n| n.to_str()).unwrap_or(typed.trim())
}

/// The name of the file at `target`, as the window tells it.
fn shown_name(target: &str) -> String {
    diacraft_engine::shown(file_part(target), 64)
}

/// `name` with `.csv` added when it has no type, as the words of a refusal when it has another.
fn with_csv_type(name: &str) -> Result<String, String> {
    let name = name.trim_end_matches('.');
    match Path::new(name).extension().and_then(|e| e.to_str()) {
        None => Ok(format!("{name}.csv")),
        Some(extension) if extension.eq_ignore_ascii_case("csv") => Ok(name.to_owned()),
        Some(extension) => {
            Err(format!("A report is written as CSV, and \".{}\" is not that type. Name the file with .csv.", diacraft_engine::shown(extension, 16)))
        }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/dialogs/reports_run/tests.rs"]
mod tests;
