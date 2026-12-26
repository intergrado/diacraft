//! Add a dictionary from a file: the system's chooser and the params of `language.add_dictionary`.
//!
//! On the desktop a Hunspell `.aff` or `.dic` goes with the file beside it of the other kind; anything else, a zip or a LibreOffice extension, goes whole. In the browser
//! the page chooses one file at a time and puts it in the engine's memory, with no file beside it: an `.aff` or a `.dic` waits for the other, which the next press of the
//! button chooses (a page may open a chooser only for a click), and an archive goes whole. The engine reads the files within its budgets and refuses in words what is
//! no dictionary. The files are read beside the window's thread (`features/data/reads.rs`), which may take long for a large one: the status bar says so, and another is
//! refused until it is in. A dictionary added in the browser lasts as long as the page, and the window says so. A word list to attach as a custom dictionary is chosen with the
//! desktop app's dialog only: the browser has no file to attach.

use std::path::{Path, PathBuf};

use diacraft_engine::doc::lang;
use diacraft_i18n::{n_, tl, tn};
use egui::Context;
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::features::data::file::chooser_closed;
use crate::features::data::reads::DataRead;
use crate::files::chooser::{self, Answer, Chooser};
use crate::files::file_dialog::FileDialog;
use crate::files::file_open::FilePicker;
use crate::host::file_host::Want;

/// The command that adds a dictionary of a language.
const ADD: &str = "language.add_dictionary";
/// What the status bar says while a dictionary's files are read.
const ADDING: &str = n_!("Adding the dictionary...");

/// What the chooser's file is for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Use {
    /// A Hunspell dictionary of a language (`language.add_dictionary`).
    #[default]
    Language,
    /// A word list to attach as a custom dictionary (`dictionary.attach`).
    WordList,
}

/// What the window keeps for the chooser of a dictionary.
#[derive(Default)]
pub(crate) struct DictionaryChooser {
    /// The desktop app's native dialog (`with_dictionary_picker`).
    picker: Option<FilePicker>,
    /// The chooser on its thread, until it answers, and what its file is for.
    pick: Option<(Use, Chooser)>,
    /// The button was pressed: the next frame shows the chooser.
    want: Option<Use>,
    /// Where a host put the first file of a pair, until the other is chosen.
    half: Option<PathBuf>,
    /// A word list was attached since the Custom Dictionaries window last read the lists.
    word_list_added: bool,
    /// A dictionary of a language was added since Options last read the states of the languages.
    language_added: bool,
    /// The dictionary whose files are being read, until it is added.
    adding: Option<Adding>,
}

/// A dictionary whose files are read beside the window's thread: letting go of it, as a window that closes does, cancels the read.
struct Adding {
    read: DataRead,
    params: Value,
    /// The files a host put in memory for it, let go of when it has been added or refused.
    files: Vec<PathBuf>,
}

/// What a file is in a dictionary: by its extension.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// The affix rules of a Hunspell pair.
    Affix,
    /// The words of a Hunspell pair.
    Words,
    /// An archive, or any file the engine is left to judge.
    Whole,
}

impl DiacraftApp {
    /// Gives the window a native chooser for dictionary files. Without one, Add a dictionary from a file says the build has none.
    #[must_use]
    pub fn with_dictionary_picker(mut self, picker: FilePicker) -> DiacraftApp {
        self.ui.proof.dictionary.picker = Some(picker);
        self
    }

    /// Whether the window has a chooser for dictionary files of the desktop app's kind: the one that can attach a word list.
    pub(crate) fn has_dictionary_picker(&self) -> bool {
        self.ui.proof.dictionary.picker.is_some()
    }

    /// Asks for the chooser.
    pub(crate) fn ask_for_dictionary(&mut self) {
        self.ui.proof.dictionary.want = Some(Use::Language);
    }

    /// Asks for the chooser, for a word list to attach as a custom dictionary.
    pub(crate) fn ask_for_word_list(&mut self) {
        self.ui.proof.dictionary.want = Some(Use::WordList);
    }

    /// Whether a dictionary of a language was added since the last call.
    pub(crate) fn take_language_added(&mut self) -> bool {
        std::mem::take(&mut self.ui.proof.dictionary.language_added)
    }

    /// Whether the files of a dictionary are being read.
    pub(crate) fn adding_dictionary(&self) -> bool {
        self.ui.proof.dictionary.adding.is_some()
    }

    /// Whether a word list was attached since the last call.
    pub(crate) fn take_word_list_added(&mut self) -> bool {
        std::mem::take(&mut self.ui.proof.dictionary.word_list_added)
    }

    /// Starts the chooser that was asked for, takes its answer when it has come and adds the dictionary, once its files have been read. Runs before every frame.
    pub(crate) fn advance_dictionary(&mut self, ctx: &Context) {
        self.take_dictionary_read(ctx);
        if let Some(wanted) = self.ui.proof.dictionary.want.take() {
            self.show_dictionary_chooser(ctx, wanted);
        }
        let Some((wanted, chooser)) = self.ui.proof.dictionary.pick.as_mut() else { return };
        let wanted = *wanted;
        let Some(answer) = chooser.take() else {
            ctx.request_repaint_after(chooser::POLL);
            return;
        };
        self.ui.proof.dictionary.pick = None;
        match answer {
            Answer::Chosen(chosen) => self.add_chosen(wanted, chosen),
            Answer::Nothing => {}
            Answer::Failed => self.set_notice(chooser_closed()),
        }
        ctx.request_repaint();
    }

    /// Lets go of the first file of a pair whose other file was never chosen.
    pub(crate) fn forget_half_dictionary(&mut self) {
        if let Some(half) = self.ui.proof.dictionary.half.take() {
            self.release_file(&half);
        }
    }

    /// A file was chosen, for the use that asked for it.
    fn add_chosen(&mut self, wanted: Use, chosen: PathBuf) {
        match wanted {
            Use::WordList => self.attach_word_list(&chosen),
            Use::Language => self.dictionary_chosen(chosen),
        }
    }

    /// Attaches the word list at `path` as a custom dictionary.
    fn attach_word_list(&mut self, path: &Path) {
        let Some(file) = path.to_str() else {
            self.set_notice(tl!("That file's name is not text, so the dictionary was not added."));
            return;
        };
        match self.execute("dictionary.attach", &json!({"file": file})) {
            Ok(_) => self.ui.proof.dictionary.word_list_added = true,
            Err(e) => self.say_failure(&e),
        }
    }

    /// A dictionary file was chosen. A window with no host for files adds what the file stands for; in the browser an `.aff` or a `.dic` waits for the other.
    fn dictionary_chosen(&mut self, path: PathBuf) {
        if !self.has_file_host() {
            match add_params(&path) {
                Some(params) => self.add_dictionary(&params, &[]),
                None => self.set_notice(tl!("That file's name is not text, so the dictionary was not added.")),
            }
            return;
        }
        let kind = kind_of(&path);
        match (kind, self.ui.proof.dictionary.half.take()) {
            (Kind::Whole, half) => {
                if let Some(half) = half {
                    self.release_file(&half);
                }
                match add_params(&path) {
                    Some(params) => self.add_dictionary(&params, &[path]),
                    None => self.release_file(&path),
                }
            }
            (_, Some(half)) => match pair_params(&half, &path) {
                Some(params) => self.add_dictionary(&params, &[half, path]),
                None => {
                    self.release_file(&half);
                    self.wait_for_the_other(path, kind);
                }
            },
            (_, None) => self.wait_for_the_other(path, kind),
        }
    }

    fn wait_for_the_other(&mut self, path: PathBuf, kind: Kind) {
        let other = if kind == Kind::Affix { ".dic" } else { ".aff" };
        let words = tl!("A dictionary needs its {kind} file too. Press Add a dictionary from a file again and choose it.").replace("{kind}", other);
        self.set_notice(&words);
        self.ui.proof.dictionary.half = Some(path);
    }

    /// Reads the files of the dictionary `params` name beside the window's thread and says so until it is added; `files` are what a host put in memory for it.
    fn add_dictionary(&mut self, params: &Value, files: &[PathBuf]) {
        match self.read_for_command(ADD, params) {
            Ok(Some(read)) => {
                self.ui.proof.dictionary.adding = Some(Adding { read, params: params.clone(), files: files.to_vec() });
                self.set_work_notice(crate::window::notice::Work::Dictionary, diacraft_i18n::text(ADDING));
            }
            Ok(None) => {
                let done = self.execute(ADD, params);
                self.dictionary_done(done, files);
            }
            Err(e) => self.dictionary_done(Err(e), files),
        }
    }

    /// Adds what was read for the dictionary asked for, once it has been read: only the installing is done on the window's thread.
    fn take_dictionary_read(&mut self, ctx: &Context) {
        let Some(read) = self.ui.proof.dictionary.adding.as_ref().and_then(|adding| adding.read.take()) else { return };
        let Some(adding) = self.ui.proof.dictionary.adding.take() else { return };
        let done = read.and_then(|read| self.execute_read(ADD, &adding.params, read));
        self.dictionary_done(done, &adding.files);
        ctx.request_repaint();
    }

    /// Says what came of adding a dictionary and lets go of the `files` a host put in memory for it.
    fn dictionary_done(&mut self, done: diacraft_engine::Result<Value>, files: &[PathBuf]) {
        match done {
            Ok(done) => {
                self.ui.proof.dictionary.language_added = true;
                if let Some(words) = kept_words(&done) {
                    self.set_notice(&words);
                }
            }
            Err(e) => self.say_failure(&e),
        }
        for file in files {
            self.release_file(file);
        }
    }

    fn show_dictionary_chooser(&mut self, ctx: &Context, wanted: Use) {
        if self.ui.proof.dictionary.pick.is_some() || self.refuse_while_a_file_dialog_is_open() {
            return;
        }
        if wanted == Use::Language && self.adding_dictionary() {
            self.set_work_notice(
                crate::window::notice::Work::Dictionary,
                tl!("Adding the dictionary... Another one cannot be added until it is in."),
            );
            return;
        }
        if self.has_file_host() {
            if wanted == Use::Language {
                let chooser = self.host_chooser(ctx, FileDialog::Dictionary, Want::Dictionary);
                self.ui.proof.dictionary.pick = chooser.map(|chooser| (wanted, chooser.of_any_drawing()));
            } else {
                self.set_notice(tl!("Adding a file needs a file dialog, which this build does not have."));
            }
            return;
        }
        let Some(picker) = self.ui.proof.dictionary.picker.clone() else {
            self.set_notice(tl!("Adding a dictionary needs a file dialog, which this build does not have."));
            return;
        };
        match self.start_chooser(ctx, FileDialog::Dictionary, "diacraft-dictionary-dialog", move || picker()) {
            Ok(chooser) => self.ui.proof.dictionary.pick = Some((wanted, chooser.of_any_drawing())),
            Err(words) => self.set_notice(&words),
        }
    }
}

fn kind_of(path: &Path) -> Kind {
    match path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).as_deref() {
        Some("aff") => Kind::Affix,
        Some("dic") => Kind::Words,
        _ => Kind::Whole,
    }
}

/// The params of `language.add_dictionary` for the file at `path`: the pair for an `.aff` or a `.dic`, else the file. `None` for a name that is no text.
fn add_params(path: &Path) -> Option<Value> {
    let text = path.to_str()?;
    let pair = |kind: &str| path.with_extension(kind).to_str().map(str::to_owned);
    Some(match kind_of(path) {
        Kind::Affix => json!({"aff": text, "dic": pair("dic")?}),
        Kind::Words => json!({"aff": pair("aff")?, "dic": text}),
        Kind::Whole => json!({"file": text}),
    })
}

/// The params for two files a host chose one at a time: `None` unless one is an `.aff` and the other a `.dic`.
fn pair_params(first: &Path, second: &Path) -> Option<Value> {
    let (one, other) = (first.to_str()?, second.to_str()?);
    match (kind_of(first), kind_of(second)) {
        (Kind::Affix, Kind::Words) => Some(json!({"aff": one, "dic": other})),
        (Kind::Words, Kind::Affix) => Some(json!({"aff": other, "dic": one})),
        _ => None,
    }
}

/// What the window says of a dictionary that lasts as long as the page, from the answer of `language.add_dictionary`. `None` for one kept in a folder.
fn kept_words(done: &Value) -> Option<String> {
    if done.get("kept").and_then(Value::as_str) != Some("visit") {
        return None;
    }
    let names: Vec<String> = done
        .get("added")?
        .as_array()?
        .iter()
        .filter_map(|added| lang::parse(added.get("language")?.as_str()?).ok())
        .map(|tag| lang::english_name(&tag))
        .collect();
    let what = match names.as_slice() {
        [one] => tl!("Added the dictionary for {language}.").replace("{language}", one),
        [] => tl!("Added the dictionary.").to_owned(),
        // i18n: What a file added: {n} dictionaries, two or more of them.
        many => tn!(u64::try_from(many.len()).unwrap_or(u64::MAX), "Added {n} dictionary.", "Added {n} dictionaries."),
    };
    // i18n: {added}: a sentence like "Added the dictionary.". A dictionary added in the browser lasts as long as the page.
    Some(tl!("{added} It is kept until this page is closed.").replace("{added}", &what))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/proof/dictionary_file/tests.rs"]
mod tests;
