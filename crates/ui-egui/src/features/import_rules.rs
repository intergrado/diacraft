//! Import Rules From a drawing: **From a Drawing...**, whose chooser takes a file, and the other open drawings, whose sets are taken as they stand.
//!
//! The desktop shows the system's dialog on a thread of its own, and the browser asks its page. The file is read by `process.import_rules {from: <path>}`, so the
//! drawing that is chosen is not opened in the window and is not put on the Recent list. An open drawing is named `drawing:<id>` with the id under `drawings` of the window's state: the
//! window takes its sets itself, as one undo step in the drawing in front, and leaves that drawing as it is. What was imported, or why nothing was, is said in a notice.

use std::path::Path;
use std::sync::Arc;

use diacraft_engine::EngineError;
use diacraft_i18n::{filled, tl, tn};
use egui::Context;
use serde_json::{Value, json};

use crate::FilePicker;
use crate::app::DiacraftApp;
use crate::features::data::file::chooser_closed;
use crate::files::chooser::{self, Answer, Chooser};
use crate::files::file_dialog::FileDialog;
use crate::host::file_host::Want;
use crate::state::drawings::{DrawingId, RulesStamps};

/// The most characters of a chosen file's name that a notice shows.
const NAME_SHOWN: usize = 80;

/// What the window keeps of Import Rules From: the chooser the program gave it, the one that is up, what a command asked for and the open drawings that offer sets.
#[derive(Default)]
pub(crate) struct RulesImport {
    /// The desktop's dialog that chooses the drawing (`with_rules_picker`); none in a browser, whose page chooses.
    picker: Option<FilePicker>,
    chooser: Option<Chooser>,
    /// `window.importRules` ran: the next frame shows the chooser.
    wanted: bool,
    /// The open drawings that offer rule sets, as last listed.
    offered: Option<Offered>,
}

/// The open drawings that hold a rule set to offer, with what they were listed of.
struct Offered {
    read_of: RulesStamps,
    drawings: Arc<[DrawingId]>,
}

impl RulesImport {
    /// Whether the chooser was asked for and is not yet shown.
    pub(crate) fn wanted(&self) -> bool {
        self.wanted
    }
}

impl DiacraftApp {
    /// Gives the window the native chooser of a drawing to import rules from.
    pub fn with_rules_picker(mut self, picker: FilePicker) -> DiacraftApp {
        self.ui.rules_import.picker = Some(picker);
        self
    }

    /// `window.importRules`: asks for the chooser of a drawing, which the next frame shows. It is refused in words while another file dialog is up.
    pub(crate) fn import_rules_command(&mut self) -> diacraft_engine::Result<()> {
        if let Some(words) = self.file_dialog_busy() {
            return Err(EngineError::Failed { cmd: "window.importRules".to_owned(), msg: words });
        }
        self.ui.rules_import.wanted = true;
        Ok(())
    }

    /// The other open drawings that Import Rules From offers, in the order of the row of tabs: listed once for each change of the drawings.
    pub(crate) fn offered_drawings(&mut self) -> Arc<[DrawingId]> {
        let read_of = self.rules_stamps();
        if let Some(offered) = &self.ui.rules_import.offered
            && offered.read_of == read_of
        {
            return Arc::clone(&offered.drawings);
        }
        crate::work::count(|w| w.drawing_rules_read += 1);
        let drawings: Arc<[DrawingId]> = self.drawings_offering_rules().into();
        self.ui.rules_import.offered = Some(Offered { read_of, drawings: Arc::clone(&drawings) });
        drawings
    }

    /// `process.import_rules {from: "drawing:<id>"}`: takes the rule sets of that open drawing into the drawing in the window's fields, as one undo step. `None` for every other command and
    /// source, which the engine runs, and while no drawing is open, which the engine refuses in words.
    pub(crate) fn import_rules_from_drawing(&mut self, id: &str, params: &Value) -> Option<diacraft_engine::Result<Value>> {
        let given = params.as_object().filter(|given| id == "process.import_rules" && given.len() == 1)?;
        let number = given.get("from")?.as_str()?.strip_prefix("drawing:")?;
        self.session.document()?;
        Some(self.rule_sets_of_drawing(number).and_then(|sets| self.session.import_rule_sets(sets)))
    }

    /// Shows the chooser a command asked for, and imports the rule sets of the drawing it answers. Runs before every frame (`advance_file_dialogs`).
    pub(crate) fn advance_rules_import(&mut self, ctx: &Context) {
        if std::mem::take(&mut self.ui.rules_import.wanted) {
            self.show_rules_chooser(ctx);
        }
        match chooser::answered(&mut self.ui.rules_import.chooser, ctx) {
            Some(Answer::Chosen(path)) => {
                self.import_rules_of(&path);
                self.release_file(&path);
                ctx.request_repaint();
            }
            Some(Answer::Failed) => self.set_notice(chooser_closed()),
            Some(Answer::Nothing) | None => {}
        }
    }

    /// The chooser of the drawing: the desktop's dialog on a thread, or the page's, whose file is in the engine's memory.
    fn show_rules_chooser(&mut self, ctx: &Context) {
        if self.ui.rules_import.chooser.is_some() || self.refuse_while_a_file_dialog_is_open() {
            return;
        }
        if self.has_file_host() {
            self.ui.rules_import.chooser = self.host_chooser(ctx, FileDialog::RulesDrawing, Want::Drawing);
            return;
        }
        let Some(picker) = self.ui.rules_import.picker.clone() else {
            self.set_notice(tl!("From a Drawing needs a file dialog, which this build does not have: use the command with a path."));
            return;
        };
        match self.start_chooser(ctx, FileDialog::RulesDrawing, "diacraft-rules-dialog", move || picker()) {
            Ok(chooser) => self.ui.rules_import.chooser = Some(chooser),
            Err(words) => self.set_notice(&words),
        }
    }

    /// Imports every rule set of the drawing at `path` into the drawing in front, as one undo step.
    fn import_rules_of(&mut self, path: &Path) {
        let name = path.file_name().map_or_else(String::new, |name| diacraft_engine::shown(&name.to_string_lossy(), NAME_SHOWN));
        let Some(from) = path.to_str() else {
            self.set_notice(tl!("The name of the chosen drawing is not text DiaCraft can use, so no rules were imported."));
            return;
        };
        match self.execute("process.import_rules", &json!({ "from": from })) {
            Ok(answer) => self.set_notice(&imported_words(&answer, &name)),
            Err(e) => self.say_failure(&e),
        }
    }
}

/// "Imported 2 rule sets from Plan.vsdx.", from what `process.import_rules` answered.
pub(crate) fn imported_words(answer: &Value, name: &str) -> String {
    let count = answer.get("imported").and_then(Value::as_array).map_or(0, Vec::len);
    let sets = tn!(u64::try_from(count).unwrap_or(u64::MAX), "{n} rule set", "{n} rule sets");
    filled(tl!("Imported {sets} from {name}."), &[("sets", &sets), ("name", name)])
}
