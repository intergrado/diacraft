//! The group "Personalize your copy of DiaCraft" of General: the boxes Name and Initials, empty at first. OK gives
//! the session the author they say by `comment.author`, and the person's settings keep what was typed. With no name, comments are by the engine's first author again. Empty
//! initials are made from the name by the engine, and the empty box shows them in grey. The limits are the engine's: a refusal keeps the dialog open on General with the
//! engine's words under the boxes, and nothing changes. **Ours:** the group's words, the note and the grey initials.

use diacraft_i18n::tl;
use egui::{Label, RichText, TextEdit, Ui};

use super::{OptionsDialog, OptionsTab};
use crate::app::DiacraftApp;
use crate::commands::refusal::{refusal_reason, said_words};
use crate::host::prefs_host::{author_of, author_params};
use crate::window::theme::{self, Tokens, size};

/// The longest text each box takes, in characters: well over what `comment.author` takes, so that its refusal is what a person sees.
const NAME_CHARS: usize = 1024;
const INITIALS_CHARS: usize = 64;

/// The width of the two boxes, in points.
const BOX_W: f32 = 240.0;

/// What the two boxes hold, and what the person had when the dialog opened.
pub(super) struct PersonalDraft {
    start: (String, String),
    name: String,
    initials: String,
    /// The name the grey initials were made from, and those initials.
    hint: (String, String),
    /// Why OK was refused. Said under the boxes.
    error: Option<String>,
}

impl PersonalDraft {
    /// The boxes of a person who has `kept`: their name and initials.
    pub(super) fn of(kept: (String, String)) -> PersonalDraft {
        let (name, initials) = kept.clone();
        PersonalDraft { start: kept, name, initials, hint: (String::new(), String::new()), error: None }
    }

    /// The name and initials to keep, without the blanks around them, if a box was changed.
    fn changed(&self) -> Option<(String, String)> {
        (self.name != self.start.0 || self.initials != self.start.1).then(|| (self.name.trim().to_owned(), self.initials.trim().to_owned()))
    }

    /// The initials the engine makes from the name in the box: none for an empty name or one it refuses.
    fn hint(&mut self) -> String {
        if self.hint.0 != self.name {
            let name = Some(self.name.trim()).filter(|name| !name.is_empty());
            let made = name.and_then(|name| author_of(Some(name), None).ok());
            self.hint = (self.name.clone(), made.map(|(_, initials)| initials).unwrap_or_default());
        }
        self.hint.1.clone()
    }
}

impl DiacraftApp {
    /// What OK does with the two boxes: the session gets the author and the settings keep what was typed. False when `comment.author` takes what was typed not: its words
    /// are under the boxes, the dialog stays open on General and nothing changed.
    pub(super) fn apply_personal(&mut self) -> bool {
        let Some((name, initials)) = self.ui.options_dialog.as_ref().and_then(|dialog| dialog.personal.changed()) else { return true };
        match self.take_author(&name, &initials) {
            Ok(()) => {
                self.set_person_author(name, initials);
                true
            }
            Err(why) => {
                if let Some(dialog) = self.ui.options_dialog.as_mut() {
                    dialog.personal.error = Some(said_words(&why));
                    dialog.tab = OptionsTab::General;
                }
                false
            }
        }
    }

    /// Gives the session the author the two boxes say. With no name that is the engine's first author, and initials that were typed are only checked.
    fn take_author(&mut self, name: &str, initials: &str) -> Result<(), String> {
        let initials = Some(initials).filter(|initials| !initials.is_empty());
        let params = if name.is_empty() {
            author_of(None, initials)?;
            let (name, initials) = author_of(None, None)?;
            author_params(Some(&name), Some(&initials))
        } else {
            author_params(Some(name), initials)
        };
        self.execute("comment.author", &params).map(|_| ()).map_err(|error| refusal_reason(&error))
    }
}

/// The group on General: its name, the two boxes, the note and what was refused.
pub(super) fn personal_rows(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let draft = &mut dialog.personal;
    ui.label(RichText::new(tl!("Personalize your copy of DiaCraft")).font(theme::font(size::LABEL)).color(t.text));
    let hint = draft.hint();
    let name = TextEdit::singleline(&mut draft.name).char_limit(NAME_CHARS);
    let mut changed = captioned_box(ui, t, tl!("Name"), name, "options.userName", seen);
    let initials = TextEdit::singleline(&mut draft.initials).char_limit(INITIALS_CHARS).hint_text(hint);
    changed |= captioned_box(ui, t, tl!("Initials"), initials, "options.userInitials", seen);
    if changed {
        draft.error = None;
    }
    // i18n: The note under the boxes Name and Initials of Options, General.
    let note = tl!("Your name is written into the comments you add.");
    let said = ui.add(Label::new(RichText::new(note).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
    seen.push(("options.note.userName".to_owned(), said.rect, true));
    if let Some(error) = &draft.error {
        let said = ui.add(Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("options.userName.error".to_owned(), said.rect, true));
    }
}

/// One box under its caption, noted as `key`. True when what it holds was changed.
fn captioned_box(ui: &mut Ui, t: &Tokens, caption: &str, edit: TextEdit<'_>, key: &str, seen: &mut Vec<(String, egui::Rect, bool)>) -> bool {
    ui.label(RichText::new(caption).font(theme::font(size::LABEL)).color(t.text));
    let said = ui.add(edit.desired_width(BOX_W).font(theme::font(size::LABEL)));
    said.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, caption));
    seen.push((key.to_owned(), said.rect, true));
    said.changed()
}
