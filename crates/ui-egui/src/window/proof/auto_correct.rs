//! The AutoCorrect window (File, Options, Proofing, AutoCorrect Options...): the boxes of the rules, the replacement list of a language and the
//! exceptions of the capital rules.
//!
//! The window holds a copy of the person's settings, read when it opens. OK sends what changed as `autocorrect.*` commands of the engine and Cancel
//! sends nothing: the settings are the person's, so nothing is an undo step and nothing is written into a drawing.

mod exceptions;
mod format_tab;
mod options_tab;
mod pairs;
mod window;

use std::collections::BTreeMap;

use diacraft_i18n::{n_, reason, tl};
use serde_json::{Map, Value, json};

use self::exceptions::{EXCEPTION_TABS, ExceptionList, ExceptionsDraft};
use self::pairs::Pairs;
use crate::app::DiacraftApp;
use crate::commands::refusal::{english_reason, said_words};
use crate::window::theme::Tokens;

/// The boxes of the window: the switch of `autocorrect.options` and its words. The first five are on the AutoCorrect tab, the others on AutoFormat As
/// You Type.
const BOXES: [(&str, &str); 10] = [
    ("two_initial_capitals", n_!("Correct TWo INitial CApitals")),
    ("sentence_capitals", n_!("Capitalize first letter of sentences")),
    ("day_names", n_!("Capitalize names of days")),
    ("caps_lock", n_!("Correct accidental use of cAPS LOCK key")),
    ("replace_text", n_!("Replace text as you type")),
    ("smart_quotes", n_!("\"Straight quotes\" with “smart quotes”")),
    ("fractions", n_!("Fractions (1/2) with fraction character")),
    ("ordinals", n_!("Ordinals (1st) with superscript")),
    ("dashes", n_!("Hyphens (--) with dash")),
    ("arrows_and_faces", n_!("Faces :-) and arrows ==> with special symbols")),
];

/// The count of boxes on the first tab.
const FIRST_TAB_BOXES: usize = 5;

/// The tabs: what `window.autoCorrectOptions` and the window state call each, and its name on screen.
const TABS: [(Tab, &str, &str); 2] =
    [(Tab::AutoCorrect, "autocorrect", n_!("AutoCorrect")), (Tab::AutoFormat, "autoformat", n_!("AutoFormat As You Type"))];

/// The window while it is open.
#[derive(Default)]
pub(crate) struct AutoCorrectDialog {
    tab: Tab,
    /// The switches as they were read and as the person has them, in the order of [`BOXES`].
    start: [bool; 10],
    now: [bool; 10],
    /// The language whose list is shown, by primary subtag.
    language: String,
    /// The languages offered, as `(tag, name)`.
    languages: Vec<(String, String)>,
    /// The lists read so far, by primary subtag.
    lists: BTreeMap<String, Pairs>,
    /// What the boxes Replace and With hold.
    replace: String,
    with: String,
    /// The row of the list to scroll to when it is drawn next.
    reveal: Option<usize>,
    /// First Letter and INitial CAps, read when the Exceptions window is opened first.
    exception_lists: Option<[ExceptionList; 2]>,
    /// The Exceptions window, while it is open over this one.
    exceptions: Option<ExceptionsDraft>,
    error: Option<String>,
}

/// Which tab is in front.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Tab {
    #[default]
    AutoCorrect,
    AutoFormat,
}

/// What a press asks of the application.
enum Action {
    Ok,
    Cancel,
    /// Show the list of the language with this primary subtag.
    Language(String),
    /// Open the Exceptions window over this one.
    Exceptions,
}

impl AutoCorrectDialog {
    /// Keeps the list of an answer of `autocorrect.entries`, unless it was read before, and shows it.
    fn show_list(&mut self, answer: &Value) {
        let language = text_of(answer, "language");
        self.lists.entry(language.clone()).or_insert_with(|| {
            let rows = answer["entries"].as_array().into_iter().flatten().map(|row| (text_of(row, "typed"), text_of(row, "replacement"))).collect();
            Pairs::new(rows, answer["list_error"].as_str().map(str::to_owned))
        });
        self.language = language;
    }

    /// The boxes hold nothing of another language's list.
    fn clear_boxes(&mut self) {
        self.replace.clear();
        self.with.clear();
        self.reveal = None;
    }

    /// Scrolls the list to the row of Replace, or to the place it would take.
    fn reveal_typed(&mut self) {
        if let Some(pairs) = self.lists.get(&self.language) {
            self.reveal = Some(pairs.position(&self.replace).unwrap_or_else(|at| at));
        }
    }

    /// Add, or Replace: the pair of the two boxes goes into the list.
    fn add(&mut self) {
        if let Some(pairs) = self.lists.get_mut(&self.language)
            && let Some(at) = pairs.add(&self.replace, &self.with)
        {
            self.reveal = Some(at);
        }
    }

    /// Takes the pair typed as `typed` out of the list.
    fn delete(&mut self, typed: &str) {
        if let Some(pairs) = self.lists.get_mut(&self.language) {
            pairs.delete(typed);
        }
    }

    /// Puts the pair of row `at` in the two boxes.
    fn pick(&mut self, at: usize) {
        if let Some((typed, replacement)) = self.lists.get(&self.language).and_then(|pairs| pairs.rows().get(at)) {
            self.replace.clone_from(typed);
            self.with.clone_from(replacement);
        }
    }

    /// What OK sends, in order: the boxes that changed, the lists, the exceptions.
    fn changes(&self) -> Vec<(&'static str, Value)> {
        let switched: Map<String, Value> = BOXES
            .iter()
            .zip(self.start.iter().zip(&self.now))
            .filter(|(_, (was, is))| was != is)
            .map(|((key, _), (_, is))| ((*key).to_owned(), json!(is)))
            .collect();
        let mut all = Vec::new();
        if !switched.is_empty() {
            all.push(("autocorrect.options", Value::Object(switched)));
        }
        all.extend(self.lists.iter().flat_map(|(language, pairs)| pairs.changes(language)));
        let lists = self.exception_lists.iter().flatten().zip(EXCEPTION_TABS);
        all.extend(lists.flat_map(|(list, (_, _, _, name))| list.changes(name)));
        all
    }
}

impl DiacraftApp {
    /// Opens the window on `tab` (`autocorrect` or `autoformat`); an open window goes to the tab asked for.
    pub(crate) fn open_auto_correct(&mut self, tab: Option<&str>) -> Result<(), String> {
        let tab = tab
            .map(|slug| TABS.iter().find(|(_, s, _)| *s == slug).map(|(tab, ..)| *tab).ok_or("`tab` must be autocorrect or autoformat"))
            .transpose()?;
        if self.ui.proof.auto_correct.is_none() {
            let dialog = self.read_auto_correct()?;
            self.ui.proof.auto_correct = Some(dialog);
        }
        if let (Some(tab), Some(dialog)) = (tab, self.ui.proof.auto_correct.as_mut()) {
            dialog.tab = tab;
        }
        Ok(())
    }

    pub(crate) fn close_auto_correct(&mut self) {
        self.ui.proof.auto_correct = None;
    }

    /// What the window state says of the window, `null` while it is closed.
    pub(crate) fn auto_correct_state(&self) -> Value {
        self.ui.proof.auto_correct.as_ref().map_or(Value::Null, |dialog| {
            let tab = TABS.iter().find(|(tab, ..)| *tab == dialog.tab).map_or("", |(_, slug, _)| *slug);
            let exceptions = dialog.exceptions.as_ref().and_then(|draft| EXCEPTION_TABS.get(draft.tab)).map(|(slug, ..)| *slug);
            json!({"tab": tab, "language": dialog.language, "exceptions": exceptions})
        })
    }

    fn ask_autocorrect(&mut self, id: &str, params: &Value) -> Result<Value, String> {
        self.session.execute(id, params).map_err(|e| english_reason(&e))
    }

    fn read_auto_correct(&mut self) -> Result<AutoCorrectDialog, String> {
        let options = self.ask_autocorrect("autocorrect.options", &json!({}))?;
        let entries = self.ask_autocorrect("autocorrect.entries", &json!({}))?;
        let start = BOXES.map(|(key, _)| options[key] == json!(true));
        let languages = entries["languages"].as_array().into_iter().flatten().map(|l| (text_of(l, "tag"), text_of(l, "name"))).collect();
        let mut dialog = AutoCorrectDialog { start, now: start, languages, ..AutoCorrectDialog::default() };
        dialog.show_list(&entries);
        Ok(dialog)
    }

    fn show_auto_correct_language(&mut self, dialog: &mut AutoCorrectDialog, tag: &str) {
        match self.ask_autocorrect("autocorrect.entries", &json!({"language": tag})) {
            Ok(answer) => {
                dialog.show_list(&answer);
                dialog.clear_boxes();
                dialog.error = None;
            }
            Err(why) => dialog.error = Some(said_words(&why)),
        }
    }

    fn open_exceptions(&mut self, dialog: &mut AutoCorrectDialog) {
        if dialog.exception_lists.is_none() {
            // One answer holds both lists.
            match self.ask_autocorrect("autocorrect.exceptions", &json!({"list": "first_letter"})) {
                Ok(answer) => dialog.exception_lists = Some(exceptions::lists_of(&answer)),
                Err(why) => dialog.error = Some(said_words(&why)),
            }
        }
        dialog.exceptions = dialog.exception_lists.clone().map(|lists| ExceptionsDraft { tab: 0, word: String::new(), lists });
    }

    /// Sends what changed. → why a change could not be saved, where one could not.
    fn apply_auto_correct(&mut self, dialog: &AutoCorrectDialog) -> Result<Option<String>, String> {
        let mut unsaved = None;
        for (id, params) in dialog.changes() {
            let answer = self.execute(id, &params).map_err(|e| english_reason(&e))?;
            unsaved = answer["save_error"].as_str().map(str::to_owned).or(unsaved);
        }
        Ok(unsaved)
    }

    /// One frame of the window: its cards and what a press on them chose.
    pub(crate) fn auto_correct_dialog(&mut self, ctx: &egui::Context, t: Tokens) {
        let Some(mut dialog) = self.ui.proof.auto_correct.take() else { return };
        let action = window::show(self, ctx, t, &mut dialog);
        if action.is_some() {
            ctx.request_repaint();
        }
        match action {
            Some(Action::Cancel) => return,
            Some(Action::Ok) => match self.apply_auto_correct(&dialog) {
                Ok(unsaved) => {
                    if let Some(why) = unsaved {
                        self.set_notice(&tl!("The change was made for now and could not be saved: {why}").replace("{why}", &reason(&why)));
                    }
                    return;
                }
                Err(why) => dialog.error = Some(said_words(&why)),
            },
            Some(Action::Language(tag)) => self.show_auto_correct_language(&mut dialog, &tag),
            Some(Action::Exceptions) => self.open_exceptions(&mut dialog),
            None => {}
        }
        self.ui.proof.auto_correct = Some(dialog);
    }
}

fn text_of(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or_default().to_owned()
}
