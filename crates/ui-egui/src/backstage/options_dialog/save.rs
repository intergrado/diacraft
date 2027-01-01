//! The Save page of the Options dialog: AutoRecover's row, "Save AutoRecover information every [n] minutes", and
//! the box "Keep the last version of a drawing I close without saving", which is ours. The two do not depend on each other. Clearing the second asks what becomes of the
//! versions that are kept (`files/recovery/kept_questions.rs`).
//!
//! **A check box and a box of minutes from 1 to 120, ticked and 10 at first.** The spec gives the row as a check box and a number box with the range 0 to 120, 0 meaning no copies;
//! the page here has the check box mean "copies on", so the box holds 1 to 120 and a clear check box is the 0. OK sends one `window.recoveryInterval {minutes}` when the choice
//! changed: the box's number with the check box ticked, 0 with it clear. A clear check box greys the box and does not read it; ticking it again shows the number the box last held, or
//! ten when the copies were off at the start. A box that holds no whole number from 1 to 120 is refused in words under the row, and the dialog stays open on this page. **Ours:** the
//! page's group name, the row's words after the spec's, and the box's refusal; the recovery group holds these two rows alone, and the spec's other Save rows (the file format, the
//! last autosaved version, the file locations) are not built.
//!
//! Under them stands the group of exported pictures (`exported.rs`).
//!
//! **In the browser the page holds AutoRecover's row alone**, two minutes at first, with words that say where the copies are. Clearing its check box takes this page's copies away at once, and asks
//! about those the browser keeps of other visits.

use diacraft_i18n::{filled, n_, tl};
use egui::{RichText, Ui};

use super::exported::exported_group;
use super::{OptionsDialog, OptionsTab, check_row_width, row};
use crate::app::DiacraftApp;
use crate::files::recovery::first_minutes;
use crate::host::prefs_host::MOST_RECOVERY_MINUTES;
use crate::window::i18n::around;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::text_width;

/// The words of the check box, which the box of minutes and the word "minutes" follow in the row.
// i18n: A check box of Options, Save. A box for a number of minutes follows these words, and the word "minutes" follows the box.
const CAPTION: &str = n_!("Save AutoRecover information every {box} minutes");

/// The words of the check box of the last version.
// i18n: A check box of Options, Save.
const KEEP_CAPTION: &str = n_!("Keep the last version of a drawing I close without saving");

/// The longest text the box of minutes takes, in characters.
const MINUTES_CHARS: usize = 8;

/// What OK does with the Save page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Choice {
    /// The choice is what the window has: nothing is sent.
    Same,
    /// The minutes to send, 0 for none.
    Set(u16),
    /// The box holds no number in the range: the words are under it and the dialog stays open.
    Refused,
}

/// What the page shows, and what the window had when the dialog opened.
pub(super) struct RecoveryDraft {
    /// The minutes between copies the window had when the dialog opened, 0 for none.
    start: u16,
    /// What the check box shows.
    on: bool,
    /// What the box of minutes holds, as typed.
    minutes: String,
    /// Why OK was refused: the box holds no whole number from 1 to 120. Said under the row.
    pub(super) error: Option<String>,
    /// Whether the box of the last version was ticked when the dialog opened, and what it shows.
    keep_start: bool,
    keep: bool,
    /// The copies are in the browser's own storage: the box of the last version is not there, and the words are others.
    in_page: bool,
}

impl RecoveryDraft {
    /// The page for a window whose copies come every `start` minutes (0: none), and which keeps the last version of a drawing closed without saving when `keep`. `in_page`: a window in a browser.
    pub(super) fn of(start: u16, keep: bool, in_page: bool) -> RecoveryDraft {
        let shown = if start > 0 { start } else { first_minutes(in_page) };
        RecoveryDraft { start, on: start > 0, minutes: shown.to_string(), error: None, keep_start: keep, keep, in_page }
    }

    /// What OK would do: a clear box is the 0 and its minutes are not read.
    fn choice(&self) -> Result<Choice, String> {
        let minutes = if self.on { parse_minutes(&self.minutes)? } else { 0 };
        Ok(if minutes == self.start { Choice::Same } else { Choice::Set(minutes) })
    }
}

impl DiacraftApp {
    /// What OK does with the Save page. A refusal is kept in the dialog with the words, and the page opens.
    pub(super) fn recovery_choice(&mut self) -> Choice {
        let Some(dialog) = self.ui.options_dialog.as_mut() else { return Choice::Same };
        match dialog.recovery.choice() {
            Ok(choice) => choice,
            Err(words) => {
                dialog.recovery.error = Some(words);
                dialog.tab = OptionsTab::Save;
                Choice::Refused
            }
        }
    }

    /// What OK does with the box of the last version: the value to send when it changed.
    pub(super) fn keep_choice(&self) -> Option<bool> {
        let draft = &self.ui.options_dialog.as_ref()?.recovery;
        (draft.keep != draft.keep_start).then_some(draft.keep)
    }

    /// Sends what OK chose of the Save page: one `window.recoveryInterval` and one `window.keepLastVersion`, each when it changed. The box of the last version that was
    /// cleared asks what becomes of the versions that are kept.
    pub(super) fn send_recovery_choice(&mut self, choice: Choice, keep: Option<bool>) {
        if let Some(on) = keep {
            match self.execute("window.keepLastVersion", &serde_json::json!({"on": on})) {
                Ok(_) if !on => self.ask_about_the_kept_versions(),
                Ok(_) => {}
                Err(error) => self.say_failure(&error),
            }
        }
        if let Choice::Set(minutes) = choice {
            match self.execute("window.recoveryInterval", &serde_json::json!({"minutes": minutes})) {
                Ok(_) if minutes == 0 => self.ask_about_the_page_copies(),
                Ok(_) => {}
                Err(error) => self.say_failure(&error),
            }
        }
    }
}

/// The number the box holds: a whole number of digits from 1 to 120, else the words that say what the box takes.
fn parse_minutes(text: &str) -> Result<u16, String> {
    minutes_of(text).ok_or_else(|| filled(tl!("Type a whole number from 1 to {most}."), &[("most", &MOST_RECOVERY_MINUTES.to_string())]))
}

/// The minutes `text` gives: digits from 1 to 120 with blanks around them, else none.
fn minutes_of(text: &str) -> Option<u16> {
    let typed = text.trim();
    if typed.is_empty() || !typed.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    typed.parse::<u16>().ok().filter(|minutes| (1..=MOST_RECOVERY_MINUTES).contains(minutes))
}

/// The page of Save: the group Recovery copies, with AutoRecover's row and, on the desktop, the box of the last version, then the group of exported pictures (`exported.rs`).
pub(super) fn save_page(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.label(RichText::new(tl!("Save")).font(theme::font(size::TAB)).color(t.text));
    ui.add_space(4.0);
    ui.label(RichText::new(tl!("Recovery copies")).font(theme::font(size::LABEL)).color(t.text_dim));
    ui.spacing_mut().item_spacing.y = 2.0;
    recovery_row(ui, t, &mut dialog.recovery, seen);
    if let Some(error) = &dialog.recovery.error {
        let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("options.recoveryMinutes.error".to_owned(), said.rect, true));
    }
    if !dialog.recovery.in_page {
        keep_row(ui, t, &mut dialog.recovery, seen);
    }
    ui.add_space(8.0);
    let words = if dialog.recovery.in_page { browser_words() } else { desktop_words() };
    let said = ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
    seen.push(("options.note".to_owned(), said.rect, true));
    exported_group(ui, t, dialog, seen);
}

/// What the page says under its boxes on the desktop.
fn desktop_words() -> &'static str {
    tl!(
        "With the first box ticked, DiaCraft writes a copy of a drawing with unsaved changes every number of minutes you give, from 1 to 120, in a folder of its own: never into the drawing's file, and a drawing you have not changed gets none. After an unexpected close, the next start lists the copies, and File, Recover Drawings lists them again. Save and Save As remove the drawing's copy. Closing a drawing without saving removes it too, unless the second box is ticked: then DiaCraft keeps the drawing as it was for 7 days, in that list, under Closed without saving. Both boxes are kept with your settings. The rest of this page is not built yet."
    )
}

/// What the page says under its box in the browser.
fn browser_words() -> &'static str {
    tl!(
        "With the box ticked, DiaCraft copies a drawing with unsaved changes every number of minutes you give, from 1 to 120, and when you leave the page. If the page ends before you save, the next visit lists the copies, and File, Recover lists them again. The copies are in this browser's own storage on your computer. They go when you save or discard the drawing, and after 30 days. A private window keeps them until you close it."
    )
}

/// The row "Save AutoRecover information every [n] minutes": the check box, the box of minutes (greyed while the check box is clear) and the word minutes.
fn recovery_row(ui: &mut Ui, t: &Tokens, draft: &mut RecoveryDraft, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let (caption, rest) = around(diacraft_i18n::text(CAPTION), &["box"]);
        let width = 26.0 + text_width(ui, &caption, &theme::font(size::LABEL));
        if check_row_width(ui, t, row(&caption, draft.on, true, "options.recovery".to_owned(), ""), width, seen) {
            draft.on = !draft.on;
            draft.error = None;
        }
        let on = draft.on;
        let edit = ui.add_enabled(
            on,
            egui::TextEdit::singleline(&mut draft.minutes).desired_width(40.0).char_limit(MINUTES_CHARS).font(theme::font(size::LABEL)),
        );
        edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, on, tl!("Minutes between AutoRecover copies")));
        seen.push(("options.recoveryMinutes".to_owned(), edit.rect, on));
        if edit.changed() {
            draft.error = None;
        }
        for (_, after) in rest {
            ui.label(RichText::new(after).font(theme::font(size::LABEL)).color(if on { t.text } else { t.text_disabled }));
        }
    });
}

/// The box "Keep the last version of a drawing I close without saving".
fn keep_row(ui: &mut Ui, t: &Tokens, draft: &mut RecoveryDraft, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let caption = diacraft_i18n::text(KEEP_CAPTION);
    let width = 26.0 + text_width(ui, caption, &theme::font(size::LABEL));
    if check_row_width(ui, t, row(caption, draft.keep, true, "options.keepLastVersion".to_owned(), ""), width, seen) {
        draft.keep = !draft.keep;
    }
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/backstage/options_dialog/save/kani_proofs.rs"]
mod kani_proofs;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/backstage/options_dialog/save/seams.rs"]
mod seams;
