//! Insert, Text, Symbol: a character picker.
//!
//! The Symbol menu lists the symbols a drawing's text most often wants, and More Symbols... opens a dialog that shows every character of a font:
//! a list of fonts (it opens on the face of the text where the symbol goes), a list of subsets (six sets of our own, then the Unicode blocks the
//! font has a character in), a grid of characters, the one chosen shown larger beside the box **Character code**, and Insert and Close. A
//! double-click inserts a character. A block holds what the regular face draws; a set is shown whole, and a character the face lacks is drawn by
//! another face, as the page draws it. With a text box open the characters selected in it are replaced and the box opens again after the symbol;
//! with one shape selected and no box, it goes at the end of its text. `text.insert` makes the edit (one undo step, "Insert text"), with `font`
//! when the face chosen is not the text's own. A second tab lists dashes, spaces and signs by name (`special.rs`), and the last sixteen characters
//! put in stand under the code box (`recent.rs`). The window commands are `window.symbols {tab?, font?, subset?, code?, insert?, close?}` (the
//! dialog) and `window.symbol {text, font?}` (a symbol at once, as a menu row).

mod below;
mod card;
mod code;
mod dialog;
mod face;
mod grid;
mod keys;
mod lists;
mod recent;
mod recent_row;
mod sets;
mod sheets;
mod special;
mod subset;

pub use sets::SETS;

use diacraft_engine::Result;
use diacraft_engine::draw::text_write_refusal;
use diacraft_engine::formatting::look_of_range;
use diacraft_engine::measure::{SharedFonts, measure_fonts_now};
pub(crate) use dialog::SymbolDialog;
pub(crate) use recent::{MOST_RECENT_SYMBOLS, tidy_symbols};
use serde_json::{Map, Value, json};

use self::dialog::{SymbolTab, tab_named, tab_word};
use self::subset::Subset;
use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::commands::{bad, flag, optional_text};

/// The name of the command that drives the dialog.
const ID: &str = "window.symbols";

/// The most characters of a code a program gives that are kept, as many as the box takes.
const CODE_CHARS: usize = 16;

/// What a program asks of the dialog.
struct Asked<'a> {
    tab: Option<SymbolTab>,
    font: Option<&'a str>,
    subset: Option<Subset>,
    code: Option<&'a str>,
    insert: bool,
}

impl DiacraftApp {
    /// The dialog's state for the window state and the tests: `null` when it is closed.
    pub(crate) fn symbol_state(&self) -> Value {
        let Some(d) = &self.ui.insert.symbol else { return Value::Null };
        let data = d.reader.data_for(&d.family);
        let blocks = data.as_deref().map(|data| data.blocks().map(|at| Subset::Block(at).name()).collect::<Vec<_>>());
        let set = matches!(d.subset, Subset::Set(_)).then(|| d.subset.name());
        json!({
            "id": d.id,
            "page": d.page,
            "set": set,
            "tab": tab_word(d.tab),
            "selected": d.to_insert(data.as_deref()).map(|(c, _)| c.to_string()),
            "recent": d.recent.iter().copied().map(String::from).collect::<Vec<_>>(),
            "error": d.error,
            "font": d.family,
            "subset": d.subset.name(),
            "blocks": blocks.unwrap_or_default(),
            "code": d.code,
            "note": d.note,
            "loading": data.is_none(),
        })
    }

    /// Whether Symbol can run now, and if not why: a text box is open, or one shape is selected.
    pub(crate) fn symbol_enabled(&self) -> std::result::Result<(), String> {
        self.command_enabled("text.insert")?;
        // An open text box is of a text that is not locked.
        if self.ui.edit.editing_text() {
            return Ok(());
        }
        let Some((page, id)) = self.one_shape_selected() else {
            return Err("select one shape, or open its text, to put a symbol in it".to_owned());
        };
        self.session.document().and_then(|doc| text_write_refusal(doc, page, id)).map_or(Ok(()), Err)
    }

    /// Opens the dialog: a text box that is open ends first (what was typed is kept) and its selection is where the symbol goes.
    pub(crate) fn open_symbols(&mut self) -> Result<()> {
        if self.ui.insert.symbol.is_some() {
            return Ok(());
        }
        let was_editing = self.ui.edit.editing_text();
        let caret = self.edited_text_selection();
        self.commit_pending_text();
        let (page, id) = self.one_shape_selected().ok_or_else(|| bad(ID, "select one shape, or open its text, to put a symbol in it"))?;
        let at = caret.map_or_else(|| self.text_chars(page, id).unwrap_or(0), |(start, _)| start);
        let own = self.face_at(page, id, at);
        let mut dialog = SymbolDialog::new(page, id, caret, was_editing, own);
        dialog.recent = self.symbols_used();
        self.ui.insert.symbol = Some(dialog);
        Ok(())
    }

    /// The face of the text of shape `id` at character `at`, where a symbol goes; the default face where the shape does not say.
    fn face_at(&self, page: u32, id: u32, at: usize) -> String {
        let look = self.session().document().and_then(|doc| look_of_range(doc, page, &[id], at, at).ok());
        let named = look.and_then(|range| range.look.font);
        named.or_else(|| measure_fonts_now().and_then(|db| db.default_family())).unwrap_or_default()
    }

    /// The `window.symbols {tab?, font?, subset?, code?, insert?, close?}` command: opens the dialog, and does on it what the parameters ask, in
    /// that order.
    pub(crate) fn command_symbols(&mut self, p: &Map<String, Value>) -> Result<()> {
        if flag(ID, p, "close")?.unwrap_or(false) {
            self.close_symbols();
            return Ok(());
        }
        let subset = match optional_text(ID, p, "subset")? {
            // i18n: A set is a group of symbols of the Symbol dialog.
            Some(name) => Some(Subset::named(name).ok_or_else(|| bad(ID, format!("`{name}` is not a set or a Unicode block")))?),
            None => None,
        };
        let tab = match optional_text(ID, p, "tab")? {
            Some(name) => Some(tab_named(name).ok_or_else(|| bad(ID, format!("`{name}` is not a tab of the Symbol dialog")))?),
            None => None,
        };
        let asked = Asked {
            tab,
            font: optional_text(ID, p, "font")?,
            subset,
            code: optional_text(ID, p, "code")?,
            insert: flag(ID, p, "insert")?.unwrap_or(false),
        };
        self.open_symbols()?;
        self.drive_symbols(&asked)
    }

    /// Does what a program asks of the open dialog.
    fn drive_symbols(&mut self, asked: &Asked<'_>) -> Result<()> {
        let font = asked.font.map(|name| self.listed_family(name)).transpose()?;
        let Some(dialog) = self.ui.insert.symbol.as_mut() else { return Ok(()) };
        // A font, a subset and a code are of the tab Symbols, which they bring to the front.
        let of_symbols = font.is_some() || asked.subset.is_some() || asked.code.is_some();
        if let Some(tab) = asked.tab.or_else(|| of_symbols.then_some(SymbolTab::Symbols)) {
            dialog.show_tab(tab);
        }
        if let Some(font) = font {
            dialog.set_family(&font);
        }
        let data = dialog.reader.data_for(&dialog.family);
        if let Some(subset) = asked.subset {
            if let (Subset::Block(at), Some(data)) = (subset, &data)
                && data.block_chars(at).is_empty()
            {
                return Err(bad(ID, format!("`{}` has no character in {}", dialog.family, subset.name())));
            }
            dialog.show(subset);
        }
        if let Some(code) = asked.code {
            dialog.code = code.chars().take(CODE_CHARS).collect();
            match &data {
                Some(data) => dialog.go_to_code(data),
                None => dialog.code_wanted = true,
            }
        }
        if asked.insert {
            if dialog.tab == SymbolTab::Symbols && data.is_none() {
                return Err(bad(ID, "the font is still being read"));
            }
            if dialog.to_insert(data.as_deref()).is_none() {
                return Err(bad(ID, "no character is chosen"));
            }
            self.apply_symbol();
            if let Some(why) = self.ui.insert.symbol.as_ref().and_then(|d| d.error.clone()) {
                return Err(bad(ID, why));
            }
        }
        Ok(())
    }

    /// `name` as the list of fonts spells it; a font that is not in the list is refused. Before the list is read, the faces themselves are
    /// asked, and where neither is there yet the name is taken as given.
    fn listed_family(&self, name: &str) -> Result<String> {
        let refused = || bad(ID, format!("`{name}` is not in the list of fonts"));
        if let Some(all) = self.ui.format.fonts.families() {
            let wanted = name.to_lowercase();
            return all.iter().find(|family| family.to_lowercase() == wanted).cloned().ok_or_else(refused);
        }
        let known = self.ui.format.shared.as_ref().and_then(SharedFonts::try_get).is_none_or(|db| db.has_family(name));
        known.then(|| name.to_owned()).ok_or_else(refused)
    }

    pub(crate) fn close_symbols(&mut self) {
        self.ui.insert.symbol = None;
    }

    /// Puts `text` in the text of the one shape selected, in the face `font` when one is named: in place of the characters selected in the box that was open (`caret`), else at the end. One edit;
    /// the box opens again after it when one was open. → the engine's answer.
    fn put_symbol(&mut self, page: u32, id: u32, caret: Option<(usize, usize)>, was_editing: bool, text: &str, font: Option<&str>) -> Result<Value> {
        // A point has no `to`: nothing is replaced. With no caret there is no `at` either, and the text goes at the end.
        let at = caret.map(|(start, _)| start);
        let to = caret.and_then(|(start, end)| (start < end).then_some(end));
        let answer = self.execute("text.insert", &json!({"id": id, "page": page, "text": text, "at": at, "to": to, "font": font}))?;
        self.note_symbol_used(text);
        if was_editing {
            let after = caret.map_or_else(|| self.text_chars(page, id).unwrap_or(0), |(start, _)| start + text.chars().count());
            self.reopen_text(page, id, Some((after, after)));
        }
        Ok(answer)
    }

    /// The dialog's Insert: the character chosen on the tab on view goes in, and the dialog closes; a refusal is said in the dialog.
    fn apply_symbol(&mut self) {
        let Some(d) = &self.ui.insert.symbol else { return };
        let data = d.reader.data_for(&d.family);
        let waiting = d.tab == SymbolTab::Symbols && data.is_none();
        let chosen = if waiting { None } else { d.to_insert(data.as_deref()).map(|(c, font)| (c, font.map(str::to_owned))) };
        let (page, id, caret, was_editing) = (d.page, d.id, d.caret, d.was_editing);
        if waiting {
            if let Some(open) = self.ui.insert.symbol.as_mut() {
                open.error = Some(refusal_words(&bad(ID, "the font is still being read")));
            }
            return;
        }
        let Some((c, font)) = chosen else { return };
        match self.put_symbol(page, id, caret, was_editing, &c.to_string(), font.as_deref()) {
            Ok(_) => self.close_symbols(),
            Err(e) => {
                if let Some(open) = self.ui.insert.symbol.as_mut() {
                    open.error = Some(refusal_words(&e));
                }
            }
        }
    }

    /// The `window.symbol {text, font?}` command: `text` goes in at once, with no dialog, as a row of the Symbol menu does.
    pub(crate) fn command_symbol(&mut self, text: &str, font: Option<&str>) -> Result<Value> {
        const ID: &str = "window.symbol";
        if text.is_empty() {
            return Err(bad(ID, "`text` must hold the characters to put in"));
        }
        let was_editing = self.ui.edit.editing_text();
        let caret = self.edited_text_selection();
        self.commit_pending_text();
        let (page, id) = self.one_shape_selected().ok_or_else(|| bad(ID, "select one shape, or open its text, to put a symbol in it"))?;
        self.put_symbol(page, id, caret, was_editing, text, font)
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/insert/symbol/tests.rs"]
mod tests;
