//! The Options dialog of Publish as PDF, over the card: the pages and what goes into the file. OK takes the choices to the card, Cancel
//! leaves the card as it was.

use diacraft_i18n::{context_text, tc, text, tl};
use egui::{Context, Id, RichText};

use super::choices::{PublishChoices, PublishRange};
use super::{PublishCard, words};
use crate::app::DiacraftApp;
use crate::files::card_buttons::ok_cancel;
use crate::files::pages_choice::{Seen, number_box, range_of, say_why_off, words as card_words};
use crate::window::theme::{self, Tokens, size};

/// What the dialog shows of the drawing.
#[derive(Clone, Copy)]
struct Offered {
    /// Whether shapes were selected when Export was pressed.
    selection: bool,
    /// How many pages From and To can name.
    pages: usize,
}

impl DiacraftApp {
    /// Draws the Options dialog over `card`, which holds the choices being made.
    pub(super) fn publish_options_dialog(&mut self, ctx: &Context, t: Tokens, card: &mut PublishCard) {
        let screen = crate::dialog_room(ctx);
        let width = (screen.width() - 60.0).clamp(260.0, 420.0);
        let typing = ctx.text_edit_focused();
        let offered = Offered { selection: card.selection.is_some(), pages: self.printable_page_count() };
        let Some(mut choices) = card.editing.take() else { return };
        let (mut ok, mut cancel) = (false, false);
        let mut seen: Seen = Vec::new();
        let modal = crate::modal(ctx, Id::unique("publish_options")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new(text(words::OPTIONS_TITLE)).font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            let room = (screen.height() - 170.0).max(120.0);
            egui::ScrollArea::vertical().max_height(room).show(ui, |ui| {
                if body(ui, &mut choices, offered, &t, &mut seen) {
                    card.error = None;
                }
            });
            ui.add_space(8.0);
            if let Some(error) = &card.error {
                let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("publishopts.error".to_owned(), said.rect, true));
                ui.add_space(4.0);
            }
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "publish_options", None);
                (ok, cancel) = ok_cancel(ui, "publishopts", &mut seen);
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        cancel |= crate::window::widgets::take_escape(ctx, self.ui.menu_was_open);
        ok |= !typing && crate::window::widgets::take_default_enter(ctx, self.ui.menu_was_open);
        if cancel {
            card.error = None;
        } else if ok {
            self.accept_publish_options(card, choices, offered.pages);
        } else {
            card.editing = Some(choices);
        }
    }

    /// OK of the Options dialog: a range that is not one is said in words and the dialog stays.
    fn accept_publish_options(&mut self, card: &mut PublishCard, choices: PublishChoices, pages: usize) {
        if choices.range == PublishRange::Pages
            && let Err(why) = range_of(&choices.from, &choices.to, pages)
        {
            card.error = Some(why);
            card.editing = Some(choices);
            return;
        }
        card.error = None;
        card.choices = choices;
    }
}

/// The groups of the dialog; `true` when the person chose or typed.
fn body(ui: &mut egui::Ui, choices: &mut PublishChoices, offered: Offered, t: &Tokens, seen: &mut Seen) -> bool {
    let mut changed = range_group(ui, choices, offered, t, seen);
    heading(ui, context_text("dialog.publish", words::GROUP_PUBLISH), t);
    changed |= tick(ui, &mut choices.black, (words::COLOR_AS_BLACK, "black"), true, t, seen);
    changed |= tick(ui, &mut choices.background, (words::INCLUDE_BACKGROUND, "background"), true, t, seen);
    heading(ui, text(words::NON_PRINTING), t);
    // An archive file states its properties: the tick stays, grayed.
    changed |= tick(ui, &mut choices.properties, (words::PROPERTIES, "properties"), !choices.archive, t, seen);
    changed |= tick(ui, &mut choices.tags, (words::TAGS, "tags"), true, t, seen);
    heading(ui, text(words::PDF_OPTIONS), t);
    changed |= tick(ui, &mut choices.archive, (words::ARCHIVE, "archive"), true, t, seen);
    changed
}

fn heading(ui: &mut egui::Ui, words: &str, t: &Tokens) {
    ui.add_space(6.0);
    ui.label(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim));
    ui.add_space(2.0);
}

/// One tick, by its words and the last part of its name; `true` when it was pressed.
fn tick(ui: &mut egui::Ui, on: &mut bool, names: (&'static str, &str), enabled: bool, t: &Tokens, seen: &mut Seen) -> bool {
    let (caption, key) = names;
    let drawn = ui.add_enabled(enabled, egui::Checkbox::new(on, card_words(t, text(caption))));
    seen.push((format!("publishopts.{key}"), drawn.rect, enabled));
    drawn.changed()
}

/// Page range: the four radio buttons and Page(s) with From and To.
fn range_group(ui: &mut egui::Ui, choices: &mut PublishChoices, offered: Offered, t: &Tokens, seen: &mut Seen) -> bool {
    let mut changed = false;
    heading(ui, text(words::PAGE_RANGE), t);
    let nothing = (!offered.selection).then(|| text(words::NOTHING_SELECTED));
    for (range, key, caption, off) in [
        (PublishRange::All, "all", tl!("All"), None),
        (PublishRange::Current, "current", tl!("Current page"), None),
        (PublishRange::View, "view", text(words::CURRENT_VIEW), None),
        (PublishRange::Selection, "selection", text(words::SELECTION), nothing),
    ] {
        let radio = ui.add_enabled(off.is_none(), egui::RadioButton::new(choices.range == range, card_words(t, caption)));
        seen.push((format!("publishopts.{key}"), radio.rect, off.is_none()));
        if let Some(why) = off {
            say_why_off(ui, &radio, why, t);
        }
        if radio.clicked() {
            choices.range = range;
            changed = true;
        }
    }
    changed |= pages_row(ui, choices, offered.pages, t, seen);
    changed
}

fn pages_row(ui: &mut egui::Ui, choices: &mut PublishChoices, pages: usize, t: &Tokens, seen: &mut Seen) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        let on = pages > 0;
        let radio = ui.add_enabled(on, egui::RadioButton::new(choices.range == PublishRange::Pages, card_words(t, text(words::PAGES))));
        seen.push(("publishopts.range".to_owned(), radio.rect, on));
        if radio.clicked() {
            choices.range = PublishRange::Pages;
            changed = true;
        }
        let chosen = on && choices.range == PublishRange::Pages;
        for (number, key, caption) in [(&mut choices.from, "from", tc!("pages.range", "From")), (&mut choices.to, "to", tc!("pages.range", "To"))] {
            ui.label(card_words(t, caption));
            changed |= number_box(ui, number, (&format!("publishopts.{key}"), caption), chosen, seen);
        }
    });
    changed
}
