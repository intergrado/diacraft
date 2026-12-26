//! The Quick Access Toolbar page of Options: what the page holds of the toolbar until OK.
//!
//! OK sends one `window.quickAccess` with the list, the place and whether the toolbar is shown, when one of them was changed. Cancel and Escape send nothing.

mod keys;
mod list;
mod offered;
mod page;
mod source;

pub(super) use page::quick_access_page;

use diacraft_help::fold::{Casing, QueryWord, fold};
use diacraft_i18n::tl;
use serde_json::{Value, json};

use offered::Offered;
use source::Source;

use crate::window::title_bar::{MOST_BUTTONS, QuickAccessPrefs};

/// What the page holds of the toolbar until OK, made from the settings when the dialog opens.
pub(super) struct QuickAccessDraft {
    /// The toolbar as the window had it when the dialog opened, without the ids it does not know.
    start: QuickAccessPrefs,
    /// The ids of the toolbar as the page has it now, in order.
    list: Vec<String>,
    below: bool,
    hidden: bool,
    source: Source,
    /// The words of the box over the left list.
    words: String,
    /// The rows at the left: the commands of `source` that `words` leave.
    commands: Vec<Offered>,
    /// The rows at the right, one for each id of `list`.
    entries: Vec<Offered>,
    /// The command chosen at the left, by its id, and the button chosen at the right, by its place.
    left: Option<&'static str>,
    right: Option<usize>,
    /// The list that scrolls its chosen row into view in the next frame.
    reveal: Reveal,
    /// How the language of the window folds letters.
    casing: Casing,
    /// Whether the page runs in a browser, where the toolbar is kept.
    in_browser: bool,
}

/// Which list scrolls its chosen row into view in the next frame.
#[derive(Clone, Copy, Default)]
struct Reveal {
    left: bool,
    right: bool,
}

impl QuickAccessDraft {
    /// The page as the toolbar `prefs` is.
    pub(super) fn of(prefs: &QuickAccessPrefs, casing: Casing, in_browser: bool) -> QuickAccessDraft {
        let entries: Vec<Offered> = prefs.buttons.iter().filter_map(|id| Offered::find(id)).collect();
        let list: Vec<String> = entries.iter().map(|row| row.entry.id.to_owned()).collect();
        let start = QuickAccessPrefs { buttons: list.clone(), below: prefs.below, hidden: prefs.hidden };
        let source = Source::Popular;
        let commands = source.commands();
        let reveal = Reveal::default();
        QuickAccessDraft {
            start,
            list,
            below: prefs.below,
            hidden: prefs.hidden,
            source,
            words: String::new(),
            commands,
            entries,
            left: None,
            right: None,
            reveal,
            casing,
            in_browser,
        }
    }

    /// The window command OK sends: none when nothing was changed.
    pub(super) fn changes(&self) -> Vec<(&'static str, Value)> {
        if (&self.list, self.below, self.hidden) == (&self.start.buttons, self.start.below, self.start.hidden) {
            return Vec::new();
        }
        vec![("window.quickAccess", json!({"set": self.list, "below": self.below, "hidden": self.hidden}))]
    }

    fn choose_source(&mut self, source: Source) {
        self.source = source;
        self.narrow();
    }

    /// Makes the left list again: the commands of the source whose name, in the window's language or in English, holds every word of the box.
    fn narrow(&mut self) {
        let words = QueryWord::of(&self.words, self.casing);
        let casing = self.casing;
        let mut commands = self.source.commands();
        commands.retain(|row| {
            let name = fold(row.name, casing);
            let english = fold(row.entry.ctl.label, Casing::Standard);
            words.iter().all(|word| word.foldings().any(|word| name.contains(word) || english.contains(word)))
        });
        self.commands = commands;
    }

    /// The place of the command chosen at the left, while the list shows it.
    fn chosen_command(&self) -> Option<usize> {
        let id = self.left?;
        self.commands.iter().position(|row| row.entry.id == id)
    }

    /// Why Add is greyed, or `None` when the command chosen can be added.
    fn add_refusal(&self) -> Option<String> {
        let Some(row) = self.chosen_command().and_then(|at| self.commands.get(at)) else {
            // i18n: Why the button Add of Options, Quick Access Toolbar is greyed: no command is chosen in the list.
            return Some(tl!("Choose a command first.").to_owned());
        };
        if self.list.iter().any(|id| id == row.entry.id) {
            // i18n: Why the button Add of Options, Quick Access Toolbar is greyed: the command chosen is on the toolbar.
            return Some(tl!("It is already on the Quick Access Toolbar.").to_owned());
        }
        (self.list.len() >= MOST_BUTTONS).then(|| {
            // i18n: Why the button Add of Options, Quick Access Toolbar is greyed: the toolbar is full. {n} is the most buttons it holds.
            tl!("The Quick Access Toolbar holds {n} buttons and is full.").replace("{n}", &MOST_BUTTONS.to_string())
        })
    }

    /// Puts the command chosen after the button chosen, else at the end. The new button is chosen at the right, and the left goes on to the next command.
    fn add(&mut self) {
        if self.add_refusal().is_some() {
            return;
        }
        let Some(at) = self.chosen_command() else { return };
        let Some(row) = self.commands.get(at).cloned() else { return };
        let to = self.right.map_or(self.list.len(), |chosen| chosen.saturating_add(1).min(self.list.len()));
        self.list.insert(to, row.entry.id.to_owned());
        self.entries.insert(to.min(self.entries.len()), row);
        self.right = Some(to);
        if let Some(next) = self.commands.get(at.saturating_add(1)) {
            self.left = Some(next.entry.id);
        }
        self.reveal = Reveal { left: true, right: true };
    }

    /// Takes off the button chosen, and chooses the one that takes its place.
    fn remove(&mut self) {
        let Some(at) = self.right.filter(|at| *at < self.list.len() && *at < self.entries.len()) else { return };
        self.list.remove(at);
        self.entries.remove(at);
        self.right = self.list.len().checked_sub(1).map(|last| at.min(last));
        self.reveal.right = true;
    }

    /// Where the button chosen can move to: one place toward the end when `down`, else toward the start.
    fn step_to(&self, down: bool) -> Option<usize> {
        let at = self.right?;
        let to = if down { at.checked_add(1) } else { at.checked_sub(1) };
        to.filter(|to| *to < self.list.len() && *to < self.entries.len() && at < self.list.len())
    }

    /// Moves the button chosen one place, and keeps it chosen.
    fn step(&mut self, down: bool) {
        let (Some(at), Some(to)) = (self.right, self.step_to(down)) else { return };
        self.list.swap(at, to);
        self.entries.swap(at, to);
        self.right = Some(to);
        self.reveal.right = true;
    }

    /// Save, Undo and Redo again, above the ribbon and shown.
    fn reset(&mut self) {
        let fresh = QuickAccessPrefs::default();
        self.entries = fresh.buttons.iter().filter_map(|id| Offered::find(id)).collect();
        self.list = self.entries.iter().map(|row| row.entry.id.to_owned()).collect();
        self.below = fresh.below;
        self.hidden = fresh.hidden;
        self.right = None;
    }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/backstage/options_dialog/quick_access/seams.rs"]
mod seams;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/backstage/options_dialog/quick_access/tests.rs"]
mod tests;
