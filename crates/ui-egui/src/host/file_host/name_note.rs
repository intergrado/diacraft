//! What is said of a file name that is not written as it was given: under the box of a name, before the save, and in the notice of a save.

use std::path::Path;

use diacraft_i18n::{filled, tl};
use egui::{Rect, RichText, Ui};

use super::file_place::{NAME_BYTES, NameChange, change_of, written};
use crate::files::save_kinds::stem_of;
use crate::window::theme::{self, Tokens, size};

/// The most characters of a name that is said: a name a place keeps is [`NAME_BYTES`] bytes, and no escape of a character it holds is longer than four times its bytes.
const SHOWN_CHARS: usize = 4 * NAME_BYTES;

/// A name as it will be written, and why it is not the one given.
pub(crate) struct NameNote {
    why: &'static str,
    name: String,
}

impl NameNote {
    /// The note for the name `typed`; `None` when it is written as it is.
    pub(crate) fn of(typed: &str) -> Option<NameNote> {
        let (name, change) = written(typed);
        (change != NameChange::default()).then(|| NameNote::changed(name, change))
    }

    /// The note that `name` is written for another one, `change` saying why.
    pub(crate) fn changed(name: String, change: NameChange) -> NameNote {
        let why = match (change.cut, change.replaced) {
            (true, false) => tl!("This name is too long for a file name. The file will be named:"),
            (false, true) => tl!("A file name cannot hold some of these characters. The file will be named:"),
            _ => tl!("This name is too long and has characters that a file name cannot hold. The file will be named:"),
        };
        NameNote { why, name }
    }

    /// The note for `name`, offered in the box as it is, when `change` was made to the file name of the drawing that it comes from.
    pub(crate) fn carried(name: String, change: NameChange) -> Option<NameNote> {
        let why = if change.cut {
            tl!("The name of the drawing's file was too long, so it was shortened. The file will be named:")
        } else if change.replaced {
            tl!("The name of the drawing's file held characters that a file name cannot hold. The file will be named:")
        } else {
            return None;
        };
        Some(NameNote { why, name })
    }

    /// The words and the name under them. → where they stand.
    pub(crate) fn show(&self, ui: &mut Ui, t: &Tokens) -> Rect {
        ui.add_space(4.0);
        let why = ui.add(egui::Label::new(RichText::new(self.why).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        let name = diacraft_engine::shown(&self.name, SHOWN_CHARS);
        let name = ui.add(egui::Label::new(RichText::new(name).font(theme::font(size::LABEL)).color(t.text)).wrap());
        why.rect.union(name.rect)
    }
}

/// What was changed of the file name of the drawing at `drawing`, when `suggested`, the name a card starts with, has that file's stem.
pub(super) fn carried_change(drawing: Option<&Path>, suggested: &str) -> NameChange {
    let Some(path) = drawing else { return NameChange::default() };
    let own = path.file_name().map(|name| name.to_string_lossy());
    if own.is_some_and(|own| stem_of(&own) == stem_of(suggested)) { change_of(path) } else { NameChange::default() }
}

/// The sentence that follows how a file was handed over when it was downloaded under a name that [`super::place`] changed; `None` for one downloaded under the name given.
pub(super) fn said_of_download(path: &Path) -> Option<String> {
    let change = change_of(path);
    let form = match (change.cut, change.replaced) {
        (false, false) => return None,
        (true, false) => tl!("The name was too long, so it was shortened to {name}."),
        (false, true) => tl!("A file name cannot hold some characters of the name, so the file is {name}."),
        (true, true) => tl!("The name was too long and held characters that a file name cannot hold, so the file is {name}."),
    };
    let name = diacraft_engine::shown(&path.file_name()?.to_string_lossy(), SHOWN_CHARS);
    Some(filled(form, &[("name", &name)]))
}
