//! A report's CSV file as the Run Report step asked for it: written by a job beside the window's thread, as Export's is (`files/export.rs`), and told of when it ends. A job
//! that matches nothing or fails opens the step again with what was chosen and the words. The job holds a copy of the drawing, so a drawing that replaces it meanwhile changes nothing of the
//! report, and no step opens over the new one.

use std::borrow::Cow;
use std::path::{Path, PathBuf};

use diacraft_engine::EngineError;
use diacraft_engine::report::is_values_cut_note;
use diacraft_i18n::{filled, reason, tl, tn};
use egui::Context;
use serde_json::{Value, json};

use super::{RunStep, shown_name};
use crate::app::DiacraftApp;
use crate::files::export::{Then, export_failure_text};

/// What the step asked a report's file to be: enough to write it, and to open the step again as it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReportRun {
    /// The report's id.
    pub(crate) chosen: &'static str,
    /// What the box held, as typed or chosen.
    pub(crate) typed: String,
    /// Where the file is written.
    pub(crate) target: String,
    /// `comma`, `semicolon` or `tab`.
    pub(crate) separator: &'static str,
    /// All pages, and not the page `page`.
    pub(crate) all_pages: bool,
    /// The page on view when it was asked.
    pub(crate) page: u32,
    /// The box came from the system's Save dialog with its `.csv`, so it asked about the file already.
    pub(crate) browsed: bool,
    /// The place in the engine's memory a host's own dialog named (the browser).
    pub(crate) hosted: Option<PathBuf>,
    /// The drawing it was asked of (`ui.generation`).
    pub(crate) drawing: u64,
}

impl ReportRun {
    /// The parameters of the `report.export` that writes it.
    fn params(&self) -> Value {
        let mut params = json!({"report": self.chosen, "path": self.target, "separator": self.separator});
        if self.all_pages {
            params["scope"] = json!("all");
        } else {
            params["page"] = json!(self.page);
        }
        params
    }
}

impl DiacraftApp {
    /// Starts the job that writes `run`'s file and closes the step. Words that say why it could not start stay in the step.
    pub(crate) fn start_report_export(&mut self, ctx: &Context, run: ReportRun) {
        let (params, target) = (run.params(), run.target.clone());
        match self.start_export_job(ctx, "report.export", params, &target, Then::Report(run)) {
            Ok(()) => self.close_reports_dialog(),
            Err(why) => {
                let words = filled(tl!("{name} was not exported: {why}."), &[("name", &shown_name(&target)), ("why", &reason(why))]);
                self.say_in_step(&words);
            }
        }
    }

    /// What the window does when the job of `run` has ended: it says how many rows were written and hands the file over (in the browser), or opens the step again with the words of why not.
    pub(crate) fn finish_report_export(&mut self, ctx: &Context, name: &str, run: ReportRun, outcome: Result<Value, EngineError>) {
        match outcome {
            Ok(answer) if answer["rows"].as_u64().is_some_and(|rows| rows > 0) => self.tell_report_written(ctx, name, &run, &answer),
            Ok(answer) => {
                let words =
                    answer["message"].as_str().map_or(Cow::Borrowed(tl!("Nothing matches the report, so no file was written.")), reason).into_owned();
                self.reopen_report_step(&run, words, false);
            }
            Err(e) => self.reopen_report_step(&run, export_failure_text(name, &e), true),
        }
    }

    /// The words of a file written, the choices kept for the session, and in the browser the file handed over.
    fn tell_report_written(&mut self, ctx: &Context, name: &str, run: &ReportRun, answer: &Value) {
        let rows = answer["rows"].as_u64().unwrap_or(0);
        self.ui.report_run.csv = true;
        self.ui.report_run.separator = run.separator;
        self.ui.report_run.all_pages = run.all_pages;
        if let Some(folder) = Path::new(&run.target).parent().filter(|p| !p.as_os_str().is_empty() && !self.has_file_host()) {
            self.ui.report_run.folder = Some(folder.to_path_buf());
        }
        let head = filled(&tn!(rows, "Exported {name}: {n} row.", "Exported {name}: {n} rows."), &[("name", name)]);
        let mut said: Vec<Cow<'_, str>> = Vec::new();
        if answer["cut"].as_bool() == Some(true) {
            said.push(Cow::Borrowed(tl!("The report stopped at a limit.")));
        }
        // The values of Shape Data cut as they were read, in the words of the report's notes.
        said.extend(answer["notes"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|note| is_values_cut_note(note)).map(reason));
        let tail = said.join(" ");
        self.set_notice(&if tail.is_empty() { head.clone() } else { format!("{head} {tail}") });
        // In the browser the engine wrote the file in memory: it is handed to the person now.
        self.hand_over(ctx, Path::new(&run.target), &head, &tail);
    }

    /// Opens the step again as `run` was asked, with `words` in it. When the drawing it was asked of has been replaced, or something else is on the screen, the words are told without it,
    /// a failure (`failed`) in the banner as Export's.
    fn reopen_report_step(&mut self, run: &ReportRun, words: String, failed: bool) {
        if run.drawing != self.ui.generation || self.is_modal_open() || self.presenting() {
            self.release_file(Path::new(&run.target));
            if failed {
                self.opening.banner = Some(words);
            } else {
                self.set_notice(&words);
            }
            return;
        }
        self.commit_pending_text();
        self.reopen_run_step(run.chosen, RunStep::again(run, words));
    }
}
