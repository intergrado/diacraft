//! The state of the Symbol dialog while it is open: the tab on view, the face and the subset shown, the character chosen and the code box.

use std::borrow::Cow;

use diacraft_fonts::script::{FontSlot, slot_of};
use diacraft_i18n::n_;

use super::SETS;
use super::code::{Refusal, hex, read_code};
use super::face::{FaceData, FaceReader};
use super::sheets::Sheets;
use super::special::SPECIAL_CHARACTERS;
use super::subset::Subset;

/// The tabs, in order: the tab, the word of its element and of `window.symbols {tab}`, and its caption, a word of the catalogue.
pub(super) const TABS: [(SymbolTab, &str, &str); 2] =
    [(SymbolTab::Symbols, "symbols", n_!("Symbols")), (SymbolTab::Special, "special", n_!("Special Characters"))];

/// The Symbol dialog while it is open.
pub(crate) struct SymbolDialog {
    pub(super) page: u32,
    pub(super) id: u32,
    /// The characters selected in the text box that was open (`(start, end)`; a caret is `start == end`), which the symbol replaces.
    pub(super) caret: Option<(usize, usize)>,
    pub(super) was_editing: bool,
    /// The tab on view.
    pub(super) tab: SymbolTab,
    /// The row chosen on the tab **Special Characters**.
    pub(super) special: Option<usize>,
    /// The symbols used last, newest first, as the settings held them when the dialog opened.
    pub(super) recent: Vec<char>,
    /// Whether the character chosen was taken from the recently used row and the grid does not hold it.
    pub(super) off_grid: bool,
    /// The face of the text where the symbol goes.
    pub(super) own: String,
    /// The face shown.
    pub(super) family: String,
    pub(super) subset: Subset,
    pub(super) selected: Option<char>,
    /// The box **Character code**.
    pub(super) code: String,
    /// Whether the box was typed in since its code was last taken.
    pub(super) code_edited: bool,
    /// Whether the code in the box is to be taken as soon as the face is read.
    pub(super) code_wanted: bool,
    /// Why the last code went nowhere.
    pub(super) note: Option<String>,
    /// Why the last Insert was refused.
    pub(super) error: Option<String>,
    /// The words typed in the box over the list of fonts.
    pub(super) filter: String,
    /// The pass in which a list was last drawn, and the pass in which it opened.
    pub(super) list_seen: u64,
    pub(super) list_opened: u64,
    /// Whether the grid is to scroll the chosen character into view.
    pub(super) reveal: bool,
    /// Whether the grid is to take the keyboard.
    pub(super) take_keyboard: bool,
    pub(super) reader: FaceReader,
    pub(super) sheets: Sheets,
}

/// A tab of the dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SymbolTab {
    /// **Symbols**: the fonts, the grid and the code box.
    Symbols,
    /// **Special Characters**: the list by name.
    Special,
}

impl SymbolDialog {
    /// A dialog for shape `id` of `page`, opened on the face `own` of the text where the symbol goes.
    pub(super) fn new(page: u32, id: u32, caret: Option<(usize, usize)>, was_editing: bool, own: String) -> SymbolDialog {
        SymbolDialog {
            page,
            id,
            caret,
            was_editing,
            tab: SymbolTab::Symbols,
            special: None,
            recent: Vec::new(),
            off_grid: false,
            family: own.clone(),
            own,
            subset: Subset::Set(0),
            selected: None,
            code: String::new(),
            code_edited: false,
            code_wanted: false,
            note: None,
            error: None,
            filter: String::new(),
            list_seen: 0,
            list_opened: 0,
            reveal: false,
            take_keyboard: true,
            reader: FaceReader::new(),
            sheets: Sheets::new(),
        }
    }

    /// Brings `tab` to the front; its grid or list takes the keyboard.
    pub(super) fn show_tab(&mut self, tab: SymbolTab) {
        if tab != self.tab {
            self.tab = tab;
            self.take_keyboard = true;
            self.error = None;
        }
    }

    /// Chooses the row `at` of the special characters.
    pub(super) fn choose_special(&mut self, at: usize) {
        self.special = Some(at);
        self.error = None;
    }

    /// Chooses `c` from the recently used row as a typed code does, where the face has it; where it has not, the grid stays where it is.
    pub(super) fn choose_recent(&mut self, c: char, data: Option<&FaceData>) {
        match data.and_then(|data| block_of(data, c)) {
            Some(block) => {
                self.subset = Subset::Block(block);
                self.choose(c);
                self.reveal = true;
            }
            None => {
                self.choose(c);
                self.off_grid = true;
            }
        }
    }

    /// What Insert puts in from the tab on view, and the face it takes; `None` when nothing is chosen. A special character takes the face of the
    /// text.
    pub(super) fn to_insert(&self, data: Option<&FaceData>) -> Option<(char, Option<&str>)> {
        match self.tab {
            SymbolTab::Symbols => self.selected.map(|c| (c, self.font_for_insert(data))),
            SymbolTab::Special => SPECIAL_CHARACTERS.get(self.special?).map(|&(c, _)| (c, None)),
        }
    }

    /// Chooses `c`; the code box holds its code.
    pub(super) fn choose(&mut self, c: char) {
        self.selected = Some(c);
        self.off_grid = false;
        self.code = hex(u32::from(c));
        self.code_edited = false;
        self.code_wanted = false;
        self.note = None;
        self.error = None;
    }

    /// Shows `subset`, with no character chosen.
    pub(super) fn show(&mut self, subset: Subset) {
        if subset == self.subset {
            return;
        }
        self.subset = subset;
        self.clear_choice();
    }

    /// Shows the face `family`. The subset and the character stay if the face has them: [`SymbolDialog::settle`] sees to it.
    pub(super) fn set_family(&mut self, family: &str) {
        if family != self.family {
            family.clone_into(&mut self.family);
            self.note = None;
            self.error = None;
            self.reveal = true;
        }
    }

    fn clear_choice(&mut self) {
        self.selected = None;
        self.off_grid = false;
        self.code.clear();
        self.code_edited = false;
        self.code_wanted = false;
        self.note = None;
        self.error = None;
    }

    /// The characters of the grid: a set's, whole, or those the face has in a block.
    pub(super) fn cells<'a>(&self, data: &'a FaceData) -> Cow<'a, [char]> {
        match self.subset {
            Subset::Set(at) => Cow::Owned(SETS.get(at).map(|set| set.1.chars().collect()).unwrap_or_default()),
            Subset::Block(at) => Cow::Borrowed(data.block_chars(at)),
        }
    }

    /// Fits the dialog to the face read: a block the face has nothing in gives way to the first set, a character the grid no longer holds is
    /// let go, and a code that waited for the face is taken.
    pub(super) fn settle(&mut self, data: &FaceData) {
        if let Subset::Block(at) = self.subset
            && data.block_chars(at).is_empty()
        {
            self.subset = Subset::Set(0);
        }
        let took_code = self.code_wanted;
        if took_code {
            self.go_to_code(data);
        }
        if !self.off_grid && self.selected.is_some_and(|c| !self.cells(data).contains(&c)) {
            if took_code {
                self.selected = None;
                self.off_grid = false;
            } else {
                self.clear_choice();
            }
        }
    }

    /// Takes the code in the box: its character is chosen in its block, else the grid stays and the box says why.
    pub(super) fn go_to_code(&mut self, data: &FaceData) {
        self.code_edited = false;
        self.code_wanted = false;
        if self.code.trim().is_empty() {
            self.note = None;
            return;
        }
        let found = read_code(&self.code).and_then(|c| match block_of(data, c) {
            Some(block) => Ok((block, c)),
            None if data.maps(c) => Err(Refusal::NothingToShow(c)),
            None => Err(Refusal::NotInFont(c)),
        });
        match found {
            Ok((block, c)) => {
                self.subset = Subset::Block(block);
                self.choose(c);
                self.reveal = true;
            }
            Err(refusal) => self.note = Some(refusal.words(&self.family)),
        }
    }

    /// The face `text.insert` is to give the chosen character: the one shown, when it draws the character and the text would not give it that
    /// face by itself. `shape.formatting` names the face of Latin letters only, so a character of another script is always given it.
    pub(super) fn font_for_insert(&self, data: Option<&FaceData>) -> Option<&str> {
        let c = self.selected?;
        let own = self.family.to_lowercase() == self.own.to_lowercase() && slot_of(c) == FontSlot::Latin;
        (data?.has(c) && !own).then_some(self.family.as_str())
    }
}

/// The tab named `name`, in any case: the word of its element, or its caption.
pub(super) fn tab_named(name: &str) -> Option<SymbolTab> {
    TABS.iter().find(|(_, word, caption)| word.eq_ignore_ascii_case(name) || caption.eq_ignore_ascii_case(name)).map(|&(tab, ..)| tab)
}

/// The word of `tab`, as its element and the window state name it.
pub(super) fn tab_word(tab: SymbolTab) -> &'static str {
    TABS.iter().find(|(known, ..)| *known == tab).map_or("", |&(_, word, _)| word)
}

/// The block of the face whose grid holds `c`.
fn block_of(data: &FaceData, c: char) -> Option<usize> {
    data.blocks().find(|&at| data.block_chars(at).binary_search(&c).is_ok())
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/insert/symbol/dialog/seams.rs"]
mod seams;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/insert/symbol/dialog/tests.rs"]
mod tests;
