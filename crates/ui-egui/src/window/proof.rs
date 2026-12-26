//! Languages in the window: the Language window, the editing languages of Options and the controls shown by the kind of a language.
//!
//! The window is thin: what a language is and what a drawing holds come from the engine's commands (`language.list`, `language.at`, `language.kinds`,
//! `language.editing`), and every change is one command (`text.format`, `document.language`, `language.editing`).
//!
//! The Spelling window (`spelling_dialog`) walks the drawing word by word, and every button of it is one command of the engine.
//!
//! Spelling in the open text editor: the words marked while it is edited (`marks`), the wavy line under them (`squiggle`) and the rows of the editor's menu for a
//! marked word (`menu`). What is wrong is the engine's to say ([`diacraft_engine::Session::check_editor_text`]).

mod auto_correct;
mod dictionaries_dialog;
mod dictionary_file;
mod editing_languages;
mod fetched_dictionaries;
mod kinds;
mod language_dialog;
mod marks;
mod menu;
mod spelling_dialog;
mod squiggle;
mod states;

use diacraft_engine::proof::DictionaryLoad;

use crate::app::DiacraftApp;

pub(crate) use auto_correct::AutoCorrectDialog;
pub(crate) use dictionaries_dialog::DictionariesDialog;
pub(crate) use dictionary_file::DictionaryChooser;
pub(crate) use editing_languages::{EditingDraft, editing_languages_group};
pub(crate) use fetched_dictionaries::FetchedDictionaries;
pub(crate) use kinds::{Kinds, KindsCache};
pub(crate) use language_dialog::LanguageDialog;
pub(crate) use marks::{EditorMarks, Mark, marks_of};
pub(crate) use spelling_dialog::SpellingDialog;
pub(crate) use squiggle::{shapes as squiggles, word_rects};

/// What the window keeps for languages and proofing between frames.
#[derive(Default)]
pub(crate) struct ProofUi {
    /// The kinds of language in play, as last read.
    pub kinds: KindsCache,
    /// The chooser of a dictionary file.
    pub dictionary: DictionaryChooser,
    /// The Englishes a host fetches that could not be had.
    pub fetched: FetchedDictionaries,
    /// The Language window, while it is open.
    pub language_dialog: Option<LanguageDialog>,
    /// The Spelling window, while it is open.
    pub spelling: Option<SpellingDialog>,
    /// The Custom Dictionaries window, while it is open.
    pub dictionaries: Option<DictionariesDialog>,
    /// The AutoCorrect window, while it is open.
    pub auto_correct: Option<AutoCorrectDialog>,
    /// The dictionaries of the open text editor are read in the frame that needs them, not on a thread of their own.
    pub inline_dictionaries: bool,
}

impl ProofUi {
    /// Gives the state of the drawing that comes to the front, `to`, what is the window's: the chooser of a dictionary, and how the dictionaries are had.
    pub(crate) fn hand_over(&mut self, to: &mut ProofUi) {
        std::mem::swap(&mut to.dictionary, &mut self.dictionary);
        std::mem::swap(&mut to.fetched, &mut self.fetched);
        to.inline_dictionaries = self.inline_dictionaries;
    }
}

impl DiacraftApp {
    /// How the open text editor reads a dictionary that is not ready.
    pub(crate) fn dictionary_load(&self) -> DictionaryLoad {
        if self.ui.proof.inline_dictionaries { DictionaryLoad::Now } else { DictionaryLoad::InBackground }
    }
}

/// Whether the engine has the command `id`: a part of the window that waits for one is drawn once it is there.
fn engine_has(id: &str) -> bool {
    diacraft_engine::command_specs().iter().any(|spec| spec.id == id)
}
