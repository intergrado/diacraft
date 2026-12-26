//! The card of the AutoCorrect window: its title and tabs, the page of the tab in front and the row of buttons under it, with the Exceptions window
//! over it; and the pieces both windows draw.

use diacraft_i18n::tl;
use egui::{Context, Id, RichText, Ui, vec2};

use super::exceptions::{self, Choice};
use super::{Action, AutoCorrectDialog, TABS, Tab, format_tab, options_tab};
use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};

pub(super) const ROW_H: f32 = 22.0;
pub(super) type Seen = Vec<(String, egui::Rect, bool)>;

pub(super) fn show(app: &mut DiacraftApp, ctx: &Context, t: Tokens, dialog: &mut AutoCorrectDialog) -> Option<Action> {
    let screen = crate::dialog_room(ctx);
    let width = (screen.width() - 60.0).clamp(320.0, 500.0);
    let covered = dialog.exceptions.is_some();
    // Read before the boxes draw, so that Enter in one of them is not OK.
    let entered = !covered && crate::window::widgets::take_default_enter(ctx, app.ui.menu_was_open);
    let mut action = None;
    let mut seen = Seen::new();
    let modal = crate::modal(ctx, Id::unique("auto_correct")).backdrop_color(t.scrim).frame(DiacraftApp::card_frame(&t)).show(ctx, |ui| {
        ui.set_width(width);
        title(ui, &t, tl!("AutoCorrect"));
        tab_row(ui, &t, dialog, &mut seen);
        let page = crate::card_scroll((screen.height() - 200.0).max(120.0)).id_salt("auto_correct_page");
        page.auto_shrink([false, true]).show(ui, |ui| {
            ui.set_width(width);
            match dialog.tab {
                Tab::AutoCorrect => options_tab::show(ui, &t, dialog, screen.height(), &mut seen, &mut action),
                Tab::AutoFormat => format_tab::show(ui, &t, dialog, &mut seen),
            }
        });
        if let Some(error) = &dialog.error {
            let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            seen.push(("autocorrect.error".to_owned(), said.rect, true));
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            crate::window::widgets::dialog_help(ui, "auto_correct", TABS.iter().find(|(tab, ..)| *tab == dialog.tab).map(|(.., name)| *name));
            if button(ui, "autocorrect.ok", tl!("OK"), true, &mut seen).clicked() {
                action = Some(Action::Ok);
            }
            if button(ui, "autocorrect.cancel", tl!("Cancel"), true, &mut seen).clicked() {
                action = Some(Action::Cancel);
            }
        });
    });
    crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
    for (name, rect, enabled) in seen {
        app.note(name, rect, enabled);
    }
    if covered {
        show_exceptions(app, ctx, t, dialog);
    } else if entered {
        action = Some(Action::Ok);
    } else if crate::window::widgets::take_escape(ctx, app.ui.menu_was_open) {
        action = Some(Action::Cancel);
    }
    action
}

/// The Exceptions window, over this one.
fn show_exceptions(app: &mut DiacraftApp, ctx: &Context, t: Tokens, dialog: &mut AutoCorrectDialog) {
    let Some(mut draft) = dialog.exceptions.take() else { return };
    match exceptions::show(app, ctx, t, &mut draft) {
        Some(Choice::Keep) => dialog.exception_lists = Some(draft.lists),
        Some(Choice::Drop) => {}
        None => dialog.exceptions = Some(draft),
    }
    if dialog.exceptions.is_none() {
        ctx.request_repaint();
    }
}

fn tab_row(ui: &mut Ui, t: &Tokens, dialog: &mut AutoCorrectDialog, seen: &mut Seen) {
    ui.horizontal_wrapped(|ui| {
        for (tab, slug, name) in TABS {
            let response = ui.add(egui::Button::selectable(dialog.tab == tab, words(diacraft_i18n::text(name), t)));
            seen.push((format!("autocorrect.tab.{slug}"), response.rect, true));
            if response.clicked() {
                dialog.tab = tab;
            }
        }
    });
    ui.add_space(6.0);
}

pub(super) fn words(text: &str, t: &Tokens) -> RichText {
    RichText::new(text).font(theme::font(size::LABEL)).color(t.text)
}

pub(super) fn title(ui: &mut Ui, t: &Tokens, text: &str) {
    ui.label(RichText::new(text).font(theme::font(size::TAB + 1.0)).color(t.text));
    ui.add_space(6.0);
}

pub(super) fn button(ui: &mut Ui, name: &str, label: &str, enabled: bool, seen: &mut Seen) -> egui::Response {
    let response = ui.add_enabled(enabled, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(72.0, 24.0)));
    seen.push((name.to_owned(), response.rect, enabled));
    response
}

/// The box round the rows of a list.
pub(super) fn list_frame(t: &Tokens) -> egui::Frame {
    egui::Frame::new().fill(t.input_fill).stroke(egui::Stroke::new(1.0, t.input_border)).inner_margin(egui::Margin::same(2))
}

/// The height of `rows` rows.
pub(super) fn rows_down(rows: usize) -> f32 {
    f32::from(u16::try_from(rows).unwrap_or(u16::MAX)) * ROW_H
}
