//! Export... of the results: a file is asked for, and `simulation.export` writes it beside the window's thread with a run of the drawing that gives the numbers shown.
//!
//! The desktop's Save dialog or the browser's card asks. A workbook holds every table; a CSV or a tab-separated file holds the table in front.

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use diacraft_engine::simulation::Ended;
use diacraft_engine::{EngineError, guard, shown};
use diacraft_i18n::{filled, reason, tl, tn};
use egui::Context;
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::features::simulation::level_choice::number_of;
use crate::files::chooser::{self, Answer, Chooser, POLL};
use crate::files::export::{export_failure_text, run_in_working_copy};
use crate::files::file_dialog::FileDialog;
use crate::files::save_kinds::{SaveKind, SavePicker, SaveRequest, stem_of};
use crate::host::file_host::Purpose;

/// The kinds of file, the workbook first, which is the one the dialog selects.
const KINDS: [SaveKind; 3] = [
    SaveKind { label: "Workbook (.xlsx)", extension: "xlsx" },
    SaveKind { label: "CSV file (.csv)", extension: "csv" },
    SaveKind { label: "Text, tab-separated (.tsv)", extension: "tsv" },
];

/// The most letters of a scenario's name that the suggested name of a file takes.
const NAME_LETTERS: usize = 80;

const COMMAND: &str = "simulation.export";

/// An export of the results that is under way: the dialog that asks for its file, then the work that writes it.
#[derive(Default)]
pub(crate) struct ResultsExport {
    /// The desktop's Save dialog, which the app gives.
    picker: Option<SavePicker>,
    pick: Option<Chooser>,
    job: Option<Job>,
}

/// A file that is being written.
struct Job {
    answer: Receiver<Result<Value, EngineError>>,
    path: PathBuf,
}

impl ResultsExport {
    /// Whether the dialog is on the screen or a file is being written.
    pub(crate) fn is_busy(&self) -> bool {
        self.pick.is_some() || self.job.is_some()
    }
}

impl DiacraftApp {
    /// Gives the window a native Save dialog for the results of a simulation.
    pub fn with_results_picker(mut self, picker: SavePicker) -> DiacraftApp {
        self.ui.simulation.export.picker = Some(picker);
        self
    }

    /// Whether the results can be exported now: there are some, and no export of them is under way.
    pub(super) fn can_export_results(&self) -> bool {
        let is_there = self.ui.simulation.run.as_ref().is_some_and(|run| run.has_ended());
        is_there
            && !self.ui.simulation.export.is_busy()
            && !self.name_card_open()
            && (self.has_file_host() || self.ui.simulation.export.picker.is_some())
    }

    /// Export...: asks first when the drawing has changed since the run, as the file would then hold other numbers.
    pub(super) fn export_simulation_results(&mut self, ctx: &Context) {
        if !self.can_export_results() {
            return;
        }
        if self.ui.simulation.run.as_ref().is_some_and(|run| self.is_old(run)) {
            self.ui.simulation.results.is_asking = true;
            return;
        }
        self.ask_for_results_file(ctx);
    }

    pub(super) fn ask_for_results_file(&mut self, ctx: &Context) {
        self.ui.simulation.results.is_asking = false;
        // One file dialog at a time (`files/file_dialog.rs`).
        if self.refuse_while_a_file_dialog_is_open() {
            return;
        }
        let request = SaveRequest { name: self.suggested_results_name(), kinds: KINDS.to_vec(), directory: None };
        if self.has_file_host() {
            self.ui.simulation.export.pick = self.ask_for_name(ctx, Purpose::SimulationResults, request);
            return;
        }
        let Some(picker) = self.ui.simulation.export.picker.clone() else { return };
        match self.start_chooser(ctx, FileDialog::Export, "diacraft-results-dialog", move || picker(request)) {
            Ok(pick) => self.ui.simulation.export.pick = Some(pick),
            Err(why) => self.set_notice(&why),
        }
    }

    /// The drawing's name and the scenario's, as the name of a workbook.
    fn suggested_results_name(&self) -> String {
        let drawing = stem_of(&self.file_title()).to_owned();
        let scenario = self.ui.simulation.run.as_ref().and_then(|run| run.scenario.as_deref()).unwrap_or_default();
        let letters = scenario.chars().take(NAME_LETTERS);
        let scenario: String = letters.map(|c| if c.is_control() || "/\\:*?\"<>|".contains(c) { '-' } else { c }).collect();
        // i18n: The end of the suggested name of a file of the results of a simulation that has no scenario.
        let scenario = if scenario.trim().is_empty() { tl!("results").to_owned() } else { scenario.trim().to_owned() };
        format!("{drawing} - {scenario}.xlsx")
    }

    /// Takes the answer of the dialog and the end of the writing. Runs before every frame.
    pub(crate) fn advance_results_export(&mut self, ctx: &Context) {
        match chooser::answered(&mut self.ui.simulation.export.pick, ctx) {
            Some(Answer::Chosen(path)) => self.write_simulation_results(ctx, path),
            // i18n: The dialog that asks for the name of a file to export closed without saying what was chosen.
            Some(Answer::Failed) => self.set_notice(tl!("The file dialog closed without an answer, so nothing was exported.")),
            Some(Answer::Nothing) | None => {}
        }
        let Some(job) = &self.ui.simulation.export.job else { return };
        let outcome = match job.answer.try_recv() {
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(POLL);
                return;
            }
            Ok(outcome) => outcome,
            Err(TryRecvError::Disconnected) => Err(EngineError::Internal { cmd: COMMAND.to_owned(), msg: "the export gave no answer".to_owned() }),
        };
        if let Some(job) = self.ui.simulation.export.job.take() {
            self.finish_results_export(ctx, &job.path, outcome);
        }
    }

    /// Writes the results to `path`, which the dialog or the card gave.
    pub(crate) fn write_simulation_results(&mut self, ctx: &Context, path: PathBuf) {
        let Some(path) = self.results_path(path) else { return };
        let Some(params) = self.results_params(&path) else { return };
        let Some(document) = self.session.document().cloned() else { return };
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let spawned = self.run_in_background("diacraft-results-export", move || {
            let outcome = guard::catch_panic(|| run_in_working_copy(document, COMMAND, &params))
                .unwrap_or_else(|msg| Err(EngineError::Internal { cmd: COMMAND.to_owned(), msg }));
            // The window may have been closed meanwhile; there is nobody to tell.
            let _ = tx.send(outcome);
            wake.request_repaint();
        });
        if spawned.is_err() {
            self.release_file(&path);
            // i18n: The export of the results of a simulation could not be started.
            self.set_notice(tl!("The results were not exported: this build cannot work in the background."));
            return;
        }
        self.set_notice(&filled(tl!("Exporting {name}..."), &[("name", &name_of(&path))]));
        self.ui.simulation.export.job = Some(Job { answer: rx, path });
    }

    /// The path to write: the one chosen, with `.xlsx` when it has no extension. None when it is refused, which is then said.
    fn results_path(&mut self, path: PathBuf) -> Option<PathBuf> {
        let extension = path.extension().map(|end| end.to_string_lossy().to_ascii_lowercase());
        match extension.as_deref() {
            Some("xlsx" | "csv" | "tsv") => Some(path),
            None => {
                let mut name = path.into_os_string();
                name.push(".xlsx");
                let path = PathBuf::from(name);
                // The dialog asked before it replaced a file of the name it was given, not of this one.
                if matches!(path.try_exists(), Ok(true)) && !self.has_file_host() {
                    // i18n: An export was not done, as the file that it would write is there already.
                    let words = tl!("{name} is there already, so nothing was exported. Choose it in the dialog to replace it.");
                    self.opening.banner = Some(filled(words, &[("name", &name_of(&path))]));
                    return None;
                }
                Some(path)
            }
            Some(_) => {
                // i18n: An export of the results of a simulation was asked for with a file name of another kind.
                let words = tl!("{name} was not exported: the name of a file of results ends in .xlsx, .csv or .tsv.");
                self.opening.banner = Some(filled(words, &[("name", &name_of(&path))]));
                self.release_file(&path);
                None
            }
        }
    }

    /// The call of `simulation.export` that runs what the window ran: its page, level and scenario, and the events of a run that was stopped.
    fn results_params(&mut self, path: &Path) -> Option<Value> {
        let run = self.ui.simulation.run.as_ref()?;
        let Some(text) = path.to_str() else {
            self.opening.banner = Some(tl!("That file name is not text DiaCraft can use, so nothing was exported.").to_owned());
            return None;
        };
        let mut params = json!({"path": text, "page": run.page, "level": number_of(run.level)});
        let is_delimited = !text.to_ascii_lowercase().ends_with(".xlsx");
        let table = self.ui.simulation.results.front().map(|table| table.name.words().to_lowercase());
        let stopped_after = run.results.as_ref().filter(|results| results.ended == Some(Ended::Stopped)).map(|_| run.run.progress().events);
        let entries = [
            ("scenario", run.scenario_id.clone().map(Value::from)),
            ("table", table.filter(|_| is_delimited).map(Value::from)),
            ("events", stopped_after.map(Value::from)),
        ];
        if let Some(params) = params.as_object_mut() {
            params.extend(entries.into_iter().filter_map(|(name, value)| Some((name.to_owned(), value?))));
        }
        Some(params)
    }

    fn finish_results_export(&mut self, ctx: &Context, path: &Path, outcome: Result<Value, EngineError>) {
        let name = name_of(path);
        match outcome {
            Ok(answer) => {
                let head = written_words(&name, &answer);
                let notes: Vec<_> = answer["notes"].as_array().into_iter().flatten().filter_map(file_note).map(reason).collect();
                if self.has_file_host() {
                    self.hand_over(ctx, path, &head, &notes.join(" "));
                } else {
                    self.set_drawing_notice(&[Cow::Borrowed(head.as_str())].into_iter().chain(notes).collect::<Vec<_>>().join(" "));
                }
            }
            Err(error) => {
                self.release_file(path);
                self.opening.banner = Some(export_failure_text(&name, &error));
                // i18n: The status bar after an export of the results of a simulation that failed; a message says why.
                self.set_notice(&filled(tl!("{name} was not exported."), &[("name", &name)]));
            }
        }
    }
}

fn name_of(path: &Path) -> String {
    path.file_name().map_or_else(String::new, |name| shown(&name.to_string_lossy(), 64))
}

/// What the status bar says was written: the tables of a workbook, or the one table and its rows.
fn written_words(name: &str, answer: &Value) -> String {
    let tables = answer["tables"].as_array().map(Vec::as_slice).unwrap_or_default();
    if let ([table], Some("csv" | "tsv")) = (tables, answer["format"].as_str()) {
        let rows = table["rows"].as_u64().unwrap_or(0);
        // i18n: The status bar after the export of one table of the results of a simulation. {name} is the file, {table} the table's name, {n} its rows.
        let form = tn!(rows, "Exported {name}: the table {table}, {n} row.", "Exported {name}: the table {table}, {n} rows.");
        return filled(&form, &[("name", name), ("table", table["name"].as_str().unwrap_or_default())]);
    }
    let count = u64::try_from(tables.len()).unwrap_or(u64::MAX);
    // i18n: The status bar after the export of the results of a simulation as a workbook. {name} is the file, {n} how many tables it holds.
    tn!(count, "Exported {name}: {n} table.", "Exported {name}: {n} tables.").replace("{name}", name)
}

/// The words of a note about the file that was made, such as that a text got a quote before it.
fn file_note(note: &Value) -> Option<&str> {
    let kind = note["kind"].as_str()?;
    matches!(kind, "guarded_text" | "cut_text").then(|| note["words"].as_str()).flatten()
}
