//! The window commands of help, search and proofing: the help pages, the language of a drawing and the spelling check.

use diacraft_engine::{EngineError, Result};
use serde_json::{Map, Value};

use super::{UiCommand, bad, flag, optional_text};
use crate::app::DiacraftApp;

/// Language, spelling and proofing.
pub(super) const PROOFING_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.language",
        label: "Set Proofing Language",
        menu: &["Review", "Language"],
        shortcut: None,
        params: "close: true to close the Language window without changing anything, and without it the window opens (Review, Language, and a click on the status bar's \
                 language). It opens on the characters selected in the open text box, else on the shapes selected, else on the drawing. Its OK sends `format.text` with \
                 the language and Do not check spelling that were changed, or `document.language` for the drawing, one undo step. A program sends those commands itself",
    },
    UiCommand { id: "window.spelling", label: "Spelling", menu: &["Review", "Proofing"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.spellingAct",
        label: "Spelling Window Button",
        menu: &["Review", "Proofing"],
        shortcut: None,
        params: "action: text, ignore, ignore_all, add, change, change_all, delete, delete_all or cancel: the button pressed. It is refused in words when it \
                 cannot be done at the word shown; to: text, optional, what Change and Change All put in place of the word (default the text of Change to)",
    },
    UiCommand { id: "window.proofingOptions", label: "Proofing Options", menu: &["File", "Options", "Proofing"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.customDictionaries",
        label: "Custom Dictionaries",
        menu: &["File", "Options", "Proofing"],
        shortcut: None,
        params: "close: true to close the Custom Dictionaries window, and without it the window opens (File, Options, Proofing, Custom Dictionaries), refused while Suggest from main \
                 dictionary only is on. Its buttons send dictionary.new, dictionary.attach, dictionary.add_word, dictionary.remove_word, dictionary.clear, dictionary.set_default, \
                 dictionary.set_language and dictionary.detach",
    },
    UiCommand {
        id: "window.autoCorrectOptions",
        label: "AutoCorrect Options",
        menu: &["File", "Options", "Proofing"],
        shortcut: None,
        params: "tab: text, optional, autocorrect or autoformat, the tab in front (default autocorrect, and an open window keeps its tab); close: true to close the window \
                 without sending anything, and without it the window opens (File, Options, Proofing, AutoCorrect Options...). Its OK sends autocorrect.options, \
                 autocorrect.set_entry, autocorrect.remove_entry and autocorrect.exceptions",
    },
    UiCommand { id: "window.languagePreferences", label: "Language Preferences", menu: &["Review", "Language"], shortcut: None, params: "none" },
];

/// Help and Search.
pub(super) const HELP_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.help",
        label: "Help",
        menu: &["Help"],
        shortcut: Some("F1"),
        params: "topic: text, optional, the id of the topic to open. An unknown id opens the help home with a line saying so, and without it, with nothing else, the help home opens; \
                 anchor: text, optional, a heading of the topic; search: text, optional. Words to search the topics for; back: true to go back one place of the pane's history; \
                 forward: true to go forward one; close: true to close the Help pane. It opens the Help pane at the right of the drawing area, and answers what the pane shows",
    },
    UiCommand {
        id: "window.contextHelp",
        label: "Help on This",
        menu: &["Help"],
        shortcut: None,
        params: "place: text, optional, a place of the help map to open the help of (ribbon:Control, group:Group, tab:Tab, dialog:id, dialog:id/tab, pane:word, backstage:Page, \
                 window:area or cmd:command). Without it, the place F1 would take: the dialog on view, else the control, else the pane or area with the keyboard or the pointer, \
                 else the help home. It opens the Help pane, a dialog staying open, and answers what the pane shows with the place it took as `context`",
    },
    UiCommand {
        id: "window.masterHelp",
        label: "Help on a Master",
        menu: &["Help"],
        shortcut: None,
        params: "master: text, what shape.drop takes as the master; stencil: text, optional, the id of its stencil as shape.drop takes it. It opens the Help pane on the topic of stencils and \
                 masters, the Help of a master's menu in the Shapes window. For a master that names a help file of its own the pane says that DiaCraft does not open it, and the \
                 answer gives the name as `masterHelp`",
    },
    UiCommand {
        id: "window.search",
        label: "Search",
        menu: &["Help"],
        shortcut: Some("Alt+Q"),
        params: "query: text, optional, the words to put in the title bar's Search box, at most 255 characters. A longer text is cut, and without it the box keeps what it holds; run: whole number, \
                 optional, the row of the list to run, counted from 0, as Enter on it would. A row that asks a person for a file is not run; close: true to close the list and empty the box, and \
                 without it the list is opened. The answer lists the rows as the box shows them, each with its kind (command, menu, help or drawing), label, place, id, enabled, reason and key",
    },
];

impl DiacraftApp {
    /// Whether the help or proofing command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn help_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        Some(match id {
            // The language of a drawing, and of what is selected in it.
            "window.language"
            // The check walks the drawing.
            | "window.spelling" => self.drawing_verdict(),
            // The buttons of the Spelling window act on the word it shows.
            "window.spellingAct" => {
                if self.spelling_dialog_open() { Ok(()) } else { Err("the Spelling window is not open".to_owned()) }
            }
            // Help works with no drawing open and with nothing selected.
            "window.help" | "window.contextHelp" | "window.masterHelp" => Ok(()),
            "window.search" => self.search_verdict(),
            _ => return None,
        })
    }

    /// Runs the help or proofing command `id`; `None` for an id of another area.
    pub(super) fn help_area_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.help" => return self.help_command(p).map(Some),
            "window.contextHelp" => return self.context_help_command(p).map(Some),
            "window.masterHelp" => return self.master_help_command(p).map(Some),
            "window.search" => return self.search_command(p).map(Some),
            "window.language" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_language_dialog();
                } else {
                    self.open_language_dialog().map_err(|words| bad(id, words))?;
                }
            }
            "window.languagePreferences" => self.open_options_dialog(crate::backstage::options_dialog::OptionsTab::Language),
            "window.spelling" => self.spelling_command()?,
            "window.spellingAct" => self.spelling_act_command(p)?,
            "window.proofingOptions" => self.open_options_dialog(crate::backstage::options_dialog::OptionsTab::Proofing),
            "window.autoCorrectOptions" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_auto_correct();
                } else {
                    self.open_auto_correct(optional_text(id, p, "tab")?).map_err(|words| bad(id, words))?;
                }
            }
            "window.customDictionaries" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_custom_dictionaries();
                } else {
                    self.custom_dictionaries_command().map_err(|msg| EngineError::Failed { cmd: id.to_owned(), msg })?;
                }
            }
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }
}
