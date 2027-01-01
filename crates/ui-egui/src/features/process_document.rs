//! Process › Export › Process Document: a card asks which pages the report holds, what it tells and in which type of file, and `process.document` writes the file.

mod card;
mod choices;
mod pages;
mod run;
mod words;

use diacraft_engine::process_doc::file_endings;
use diacraft_engine::{EngineError, Result, shown};
use diacraft_i18n::{tc, tl};
use serde_json::{Map, Value, json};

use self::card::Card;
use crate::app::DiacraftApp;
use crate::files::save_kinds::SavePicker;
use crate::ribbon::spec::Ctl;

/// The window command that opens the card.
const COMMAND: &str = "window.processDocument";

/// The word of the type of file a card starts with.
const FIRST_TYPE: &str = "html";

/// What the window keeps of writing a process document.
pub(crate) struct ProcessDocument {
    card: Option<Card>,
    /// The Save dialog that is told which kind of file to offer, which the app gives (`files/export.rs`).
    pub(crate) picker: Option<SavePicker>,
    /// The word of the type of file last chosen in this session.
    file_type: &'static str,
    open_when_done: bool,
    /// What the name the person is asked for is to be written with.
    pending: Option<Pending>,
}

/// A report whose name the person is asked for.
struct Pending {
    params: Map<String, Value>,
    /// The ending a name typed without one gets.
    ending: &'static str,
    /// Whether the file is opened once it is written.
    open: bool,
    /// What the window says after the file is written.
    note: Option<&'static str>,
}

/// One type of file the engine writes the report as.
struct FileType {
    /// The word `process.document` takes.
    word: &'static str,
    /// The ending a name of this type gets.
    ending: &'static str,
    /// What the card calls it.
    label: String,
}

impl ProcessDocument {
    /// Drops the report a name was asked for: the next name is another export's.
    pub(crate) fn forget_the_name(&mut self) {
        self.pending = None;
    }

    /// Whether the name asked for is a report's.
    pub(crate) fn waits_for_a_name(&self) -> bool {
        self.pending.is_some()
    }
}

impl DiacraftApp {
    /// Gives the window the native Save dialog of a process document: it is told the name to start with and the one kind that the card chose. Without one, Export's dialog asks.
    pub fn with_process_document_picker(mut self, picker: SavePicker) -> DiacraftApp {
        self.exporting.process.picker = Some(picker);
        self
    }

    /// Opens the card over the drawing, with the choices the drawing keeps and, when `file_type` is given, that type of file chosen.
    pub(crate) fn open_process_document_card(&mut self, file_type: Option<&str>) -> Result<()> {
        if let Some(word) = file_type {
            self.choose_document_type(word)?;
        }
        self.commit_pending_text();
        let answer = self.execute("process.document_options", &json!({}))?;
        let mut card = Card::new(self.ui.generation, &answer);
        if crate::state::drawings::has_no_name(&self.session) {
            card.choices.name_an_unnamed_drawing(crate::files::save_kinds::stem_of(&self.drawing_name()));
        }
        self.exporting.process.card = Some(card);
        Ok(())
    }

    /// Makes `word` the type of file of the next card. The browser version writes no Word document, and a word that names no type is refused.
    fn choose_document_type(&mut self, word: &str) -> Result<()> {
        if word == "docx" && self.has_file_host() {
            return Err(EngineError::Disabled { cmd: COMMAND.to_owned(), reason: no_word_words().to_owned() });
        }
        let Some(kind) = file_types().into_iter().find(|kind| kind.word == word) else {
            let words = file_types().iter().map(|kind| kind.word).collect::<Vec<_>>().join(", ");
            return Err(EngineError::BadParams { cmd: COMMAND.to_owned(), msg: format!("`type` must be one of {words}, not {}", shown(word, 16)) });
        };
        self.exporting.process.file_type = kind.word;
        Ok(())
    }

    /// Why the ribbon's Word tile cannot be pressed where the report cannot be written as Word; `None` for another control and where it can.
    pub(crate) fn word_tile_verdict(&self, ctl: &Ctl) -> Option<std::result::Result<(), String>> {
        (ctl.id == "ExportToWord" && (!diacraft_engine::process_doc::WRITES_WORD || self.has_file_host())).then(|| Err(no_word_words().to_owned()))
    }

    /// Whether the window can open the report of the type chosen once it is written: the app gave it the opener of that type. A Word document has none.
    fn can_open_the_report(&self) -> bool {
        match self.exporting.process.file_type {
            "pdf" => self.exporting.publish.opener.is_some(),
            "docx" => false,
            _ => self.can_open_written_files(),
        }
    }

    /// Takes the card away without writing anything.
    pub(crate) fn close_process_document_card(&mut self) {
        self.exporting.process.card = None;
        self.exporting.process.forget_the_name();
    }

    /// Whether the card is on the screen.
    pub(crate) fn process_document_card_open(&self) -> bool {
        self.exporting.process.card.is_some()
    }

    /// What the card holds, `null` while it is closed.
    pub(crate) fn process_document_card_state(&self) -> Value {
        let Some(card) = &self.exporting.process.card else { return Value::Null };
        let mut state = card.state();
        let open = self.can_open_the_report().then_some(self.exporting.process.open_when_done);
        state.insert("type".to_owned(), Value::from(self.exporting.process.file_type));
        state.insert("openWhenDone".to_owned(), open.map_or(Value::Null, Value::from));
        state.insert("why".to_owned(), self.why_no_document(card).map_or(Value::Null, Value::from));
        Value::Object(state)
    }
}

impl Default for ProcessDocument {
    fn default() -> ProcessDocument {
        ProcessDocument { card: None, picker: None, file_type: FIRST_TYPE, open_when_done: true, pending: None }
    }
}

/// Why the browser version writes no Word document.
fn no_word_words() -> &'static str {
    tl!("The browser version writes a process document as a web page or a PDF. The desktop version writes Word too.")
}

/// The types of file the engine writes the report as, each once with the first ending that names it.
fn file_types() -> Vec<FileType> {
    let mut types: Vec<FileType> = Vec::new();
    for (ending, word) in file_endings() {
        if types.iter().any(|kind| kind.word == word) {
            continue;
        }
        let label = match word {
            "html" => tl!("Web page").to_owned(),
            "pdf" => "PDF".to_owned(),
            // i18n: Word is the name of another program and stays as it is.
            "docx" => tc!("ribbon", "Word").to_owned(),
            other => other.to_uppercase(),
        };
        types.push(FileType { word, ending, label });
    }
    types
}
