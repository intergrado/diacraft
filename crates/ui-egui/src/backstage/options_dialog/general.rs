//! The General page of the Options dialog: the group User Interface options, with the ScreenTip style, the box of the search box and the Color theme, and the group with the
//! person's name and initials (`personal.rs`).

use diacraft_i18n::tl;
use egui::{RichText, Ui};

use super::personal::personal_rows;
use super::{OptionsDialog, check_row, row};
use crate::help::ScreenTipStyle;
use crate::window::theme::{self, ThemeChoice, Tokens, size};

/// The box Show Mini Toolbar on selection: what it showed when the dialog opened and what it shows now.
pub(super) struct MiniDraft {
    start: bool,
    pub(super) on: bool,
}

impl MiniDraft {
    pub(super) fn of(on: bool) -> MiniDraft {
        MiniDraft { start: on, on }
    }

    /// What OK sends: the box as it is, if it changed.
    pub(super) fn change(&self) -> Option<bool> {
        (self.on != self.start).then_some(self.on)
    }
}

/// The page of General.
pub(super) fn general_page(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.label(RichText::new(tl!("General")).font(theme::font(size::TAB)).color(t.text));
    ui.add_space(4.0);
    ui.label(RichText::new(tl!("User Interface options")).font(theme::font(size::LABEL)).color(t.text_dim));
    ui.spacing_mut().item_spacing.y = 2.0;
    ui.add_space(4.0);
    ui.label(RichText::new(tl!("ScreenTip style")).font(theme::font(size::LABEL)).color(t.text));
    for choice in ScreenTipStyle::ALL {
        let radio = ui.radio_value(
            &mut dialog.style,
            choice,
            RichText::new(diacraft_i18n::text(choice.label())).font(theme::font(size::LABEL)).color(t.text),
        );
        seen.push((format!("options.screentip.{}", choice.word()), radio.rect, true));
    }
    ui.add_space(6.0);
    if check_row(ui, t, row(tl!("Collapse the Search box by default"), dialog.collapse, true, "options.collapseSearch".to_owned(), ""), seen) {
        dialog.collapse = !dialog.collapse;
    }
    ui.add_space(6.0);
    if check_row(ui, t, row(tl!("Show Mini Toolbar on selection"), dialog.mini.on, true, "options.miniOnSelection".to_owned(), ""), seen) {
        dialog.mini.on = !dialog.mini.on;
    }
    ui.add_space(6.0);
    ui.label(RichText::new(tl!("Color theme")).font(theme::font(size::LABEL)).color(t.text));
    for choice in ThemeChoice::ALL {
        let radio = ui.radio_value(
            &mut dialog.theme,
            choice,
            RichText::new(diacraft_i18n::text(choice.label())).font(theme::font(size::LABEL)).color(t.text),
        );
        seen.push((format!("options.theme.{}", choice.word()), radio.rect, true));
    }
    ui.add_space(8.0);
    personal_rows(ui, t, dialog, seen);
    ui.add_space(8.0);
    let words = tl!(
        "The ScreenTip style says what the tips of the ribbon, the Quick Access Toolbar, menus and the File view show: the description of a command and a link to its help, the name alone, or no tip. With Collapse the Search box by default on, the title bar shows a magnifier in place of the search box. The choices on this page are kept with your settings. The rest of this page is not built yet."
    );
    let said = ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
    seen.push(("options.note".to_owned(), said.rect, true));
}
