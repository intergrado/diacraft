//! The card of the Symbol dialog: the tabs, the body of the tab on view, and the buttons under both.

use diacraft_i18n::{text, tl};
use egui::{Context, Id, Key, Modifiers, Rect, RichText, Ui, vec2};

use super::below::chosen_and_code;
use super::dialog::{SymbolDialog, SymbolTab, TABS};
use super::face::FaceData;
use super::grid::{CELL, symbol_grid};
use super::keys::{GRID_ID, LIST_ID};
use super::lists::pick_lists;
use super::recent_row::{RECENT_ROOM, recent_row};
use super::special::special_list;
use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};

/// The most width and height of the card's content, in points: the card is at most 560 by 540.
const WIDTH: f32 = 528.0;
const HEIGHT: f32 = 540.0;
/// The height of the card without the rows of the grid and the recently used row.
const AROUND_THE_GRID: f32 = 270.0;
/// The height that the body of the tab **Symbols** has besides its grid and its recently used row: the list of the other tab is as much higher.
const BESIDE_THE_GRID: f32 = 100.0;
/// The fewest and the most rows of the grid in view.
const ROWS: std::ops::RangeInclusive<u16> = 2..=7;

/// What a press in the Symbol dialog chose, taken after the card is drawn.
#[derive(Default)]
struct Pressed {
    insert: bool,
    close: bool,
}

impl DiacraftApp {
    pub(crate) fn symbol_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.insert.symbol.take() else { return };
        self.read_symbol_face(ctx, &mut dialog);
        let data = dialog.reader.data();
        if let Some(data) = &data {
            dialog.settle(data);
        }
        let families = self.ui.format.fonts.families();
        let screen = crate::dialog_room(ctx);
        let width = (screen.width() - 60.0).clamp(280.0, WIDTH);
        let more = if dialog.recent.is_empty() { 0.0 } else { RECENT_ROOM };
        let rows = grid_rows(screen.height(), more);
        let mut pressed = Pressed::default();
        let mut seen: Vec<(String, Rect, bool)> = Vec::new();
        // Asked before the card is drawn: a box that ends its typing on Enter gives the keyboard up as it is drawn, and a button that Enter
        // presses may give it to the grid.
        let typing = ctx.text_edit_focused();
        let at_the_body = ctx.memory(|m| m.focused().is_none_or(|id| id == Id::unique(GRID_ID) || id == Id::unique(LIST_ID)));
        let modal = crate::modal(ctx, Id::unique("symbol_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new(tl!("Symbol")).font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(8.0);
            tab_buttons(ui, &t, &mut dialog, &mut seen);
            ui.add_space(8.0);
            let shown = data.as_deref();
            match dialog.tab {
                SymbolTab::Symbols => {
                    pick_lists(ui, &t, width, &mut dialog, families.as_deref().map(Vec::as_slice), shown, &mut seen);
                    ui.add_space(8.0);
                    pressed.insert |= symbol_grid(ui, &t, width, rows, &mut dialog, shown, &mut seen);
                    ui.add_space(8.0);
                    chosen_and_code(ui, &t, &mut dialog, shown, &mut seen);
                    pressed.insert |= recent_row(ui, &t, &mut dialog, shown, &mut seen);
                }
                SymbolTab::Special => {
                    let height = f32::from(rows) * CELL + BESIDE_THE_GRID + more;
                    pressed.insert |= special_list(ui, &t, height, &mut dialog, &mut seen);
                }
            }
            error_and_buttons(ui, &t, &dialog, shown, &mut seen, &mut pressed);
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        symbol_keys(ctx, (typing, at_the_body, self.ui.menu_was_open), &mut pressed);
        self.symbol_finish(dialog, pressed);
    }

    /// Keeps the list of fonts and the face shown read.
    fn read_symbol_face(&mut self, ctx: &Context, dialog: &mut SymbolDialog) {
        self.ui.format.fonts.start(ctx);
        self.ui.format.fonts.poll(ctx);
        dialog.reader.ask(ctx, &dialog.family, self.ui.format.shared.as_ref(), &dialog.recent);
        dialog.reader.poll(ctx);
    }

    /// Stores the dialog and applies what was pressed: Close closes it, Insert puts the character in.
    fn symbol_finish(&mut self, dialog: SymbolDialog, pressed: Pressed) {
        self.ui.insert.symbol = Some(dialog);
        if pressed.close {
            self.close_symbols();
        } else if pressed.insert {
            self.apply_symbol();
        }
    }
}

/// The rows of the grid in a window that has `height` points for dialogs, when the card holds `more` points besides.
fn grid_rows(height: f32, more: f32) -> u16 {
    let room = (height - 60.0).min(HEIGHT) - AROUND_THE_GRID - more;
    ROWS.rev().find(|&rows| f32::from(rows) * CELL <= room).unwrap_or(*ROWS.start())
}

/// The two tabs over the body of the dialog.
fn tab_buttons(ui: &mut Ui, t: &Tokens, dialog: &mut SymbolDialog, seen: &mut Vec<(String, Rect, bool)>) {
    ui.horizontal_wrapped(|ui| {
        for (tab, word, caption) in TABS {
            let words = RichText::new(text(caption)).font(theme::font(size::LABEL)).color(t.text);
            let button = ui.add(egui::Button::selectable(dialog.tab == tab, words));
            seen.push((format!("symbol.tab.{word}"), button.rect, true));
            if button.clicked() {
                dialog.show_tab(tab);
            }
        }
    });
}

/// The error line and the Insert and Close buttons.
fn error_and_buttons(
    ui: &mut Ui,
    t: &Tokens,
    dialog: &SymbolDialog,
    data: Option<&FaceData>,
    seen: &mut Vec<(String, Rect, bool)>,
    pressed: &mut Pressed,
) {
    if let Some(error) = &dialog.error {
        ui.add_space(4.0);
        ui.label(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.notice_text));
    }
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        let page = TABS.iter().find(|(tab, ..)| *tab == dialog.tab).map(|&(.., caption)| caption);
        crate::window::widgets::dialog_help(ui, "symbol", page);
        let ready = match dialog.tab {
            SymbolTab::Symbols => data.is_some() && dialog.selected.is_some(),
            SymbolTab::Special => dialog.special.is_some(),
        };
        for (label, key, is_insert) in [(tl!("Insert"), "symbol.insert", true), (tl!("Close"), "symbol.close", false)] {
            let enabled = !is_insert || ready;
            let b = ui.add_enabled(enabled, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
            seen.push((key.to_owned(), b.rect, enabled));
            if b.clicked() {
                if is_insert { pressed.insert = true } else { pressed.close = true }
            }
        }
    });
}

/// Escape is Close while no list is open. Enter is Insert, but not the Enter that ends the typing in a box, picks from a list or presses a
/// button that has the keyboard. `had` is whether a box was typed in, whether the grid, the list or nothing had the keyboard, and whether a list
/// was open, all before the card was drawn.
fn symbol_keys(ctx: &Context, had: (bool, bool, bool), pressed: &mut Pressed) {
    let (typing, at_the_body, list_was_open) = had;
    if crate::window::widgets::take_escape(ctx, list_was_open) {
        pressed.close = true;
    }
    if !typing && !list_was_open && !egui::Popup::is_any_open(ctx) && at_the_body {
        pressed.insert |= ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
    }
}
