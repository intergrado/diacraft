//! The two color buttons of the icon editor, each with the window's palette and a last row Transparent, and the words a color has.

use diacraft_engine::formatting::Rgb;
use diacraft_engine::theme::STANDARD_COLOURS;
use diacraft_i18n::{context_text, filled, tl};
use egui::{CornerRadius, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::picture::{Colour, written};
use super::{IconEditor, Press, Side};
use crate::app::DiacraftApp;
use crate::ribbon::controls::Cx;
use crate::ribbon::palette::{Chosen, WIDTH as PALETTE_WIDTH, chooser};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::menu_scroll::{self, Keys};
use crate::window::widgets::{self, paint_button_bg};

/// The size of a color button.
const BUTTON: egui::Vec2 = vec2(56.0, 24.0);

impl DiacraftApp {
    /// The caption and the button of one of the two colors: a press opens the palette.
    pub(super) fn icon_colour_button(
        &mut self,
        ui: &mut Ui,
        t: Tokens,
        editor: &mut IconEditor,
        side: Side,
        press: &mut Press,
        seen: &mut Vec<(String, Rect, bool)>,
    ) {
        let caption = if side == Side::Left { tl!("Left button") } else { tl!("Right button") };
        ui.label(RichText::new(caption).font(theme::font(size::LABEL)).color(t.text));
        let colour = editor.colour(side);
        let (rect, response) = ui.allocate_exact_size(BUTTON, Sense::click());
        let name = filled(tl!("{button} color: {color}"), &[("button", caption), ("color", &colour_words(colour))]);
        widgets::name_button(&response, true, &name);
        paint_button_bg(ui, rect, &response, true, false, &t, 3);
        let swatch = Rect::from_min_max(rect.min + vec2(4.0, 4.0), pos2(rect.right() - 16.0, rect.bottom() - 4.0));
        swatch_of(ui, swatch, colour, t);
        crate::window::icons::chevron(ui.painter(), pos2(rect.right() - 8.0, rect.center().y), 2.5, t.text);
        let key = format!("icon_editor.{}", side.word());
        seen.push((key.clone(), rect, true));
        egui::Popup::menu(&response).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            ui.set_width(PALETTE_WIDTH);
            let room = (ui.ctx().content_rect().height() - 24.0).max(112.0);
            menu_scroll::bounded(ui, "icon_colour", Keys::Own, room, |ui| {
                self.icon_palette(ui, t, &key, colour, editor, side, press);
            });
        });
    }

    /// The palette of a color button: the window's, More Colors..., and Transparent last.
    #[expect(clippy::too_many_arguments, reason = "the menu of one button needs the editor, its side and what was pressed")]
    fn icon_palette(&mut self, ui: &mut Ui, t: Tokens, key: &str, colour: Colour, editor: &mut IconEditor, side: Side, press: &mut Press) {
        let cx = Cx { t, tab: "dialog" };
        let current = colour.map(|c| Rgb(c[0], c[1], c[2]));
        match chooser(self, ui, cx, key, current) {
            Some(Chosen::Colour(rgb)) => {
                editor.set_colour(side, Some([rgb.0, rgb.1, rgb.2, u8::MAX]));
                ui.close();
            }
            Some(Chosen::More) => {
                press.more = Some(side);
                ui.close();
            }
            None => {}
        }
        let words = RichText::new(tl!("Transparent")).font(theme::font(size::LABEL));
        let row = ui.add(egui::Button::new(words).min_size(vec2(PALETTE_WIDTH, 24.0)).selected(colour.is_none()));
        self.note(format!("{key}.transparent"), row.rect, true);
        if row.clicked() {
            editor.set_colour(side, None);
            ui.close();
        }
    }
}

/// What a color is called: Transparent, Black, White, a standard color's name, or its number.
pub(super) fn colour_words(colour: Colour) -> String {
    match colour {
        None => tl!("Transparent").to_owned(),
        Some([red, green, blue, u8::MAX]) => named(Rgb(red, green, blue)),
        Some(other) => written(other),
    }
}

/// The name of an opaque color, else its number.
fn named(rgb: Rgb) -> String {
    if rgb == Rgb(0, 0, 0) {
        tl!("Black").to_owned()
    } else if rgb == Rgb(u8::MAX, u8::MAX, u8::MAX) {
        tl!("White").to_owned()
    } else {
        STANDARD_COLOURS.iter().find(|(_, c)| *c == rgb).map_or_else(|| rgb.hex(), |(name, _)| context_text("color.name", name).to_owned())
    }
}

/// The swatch of a button: the color over a chequer, or the chequer alone for Transparent.
fn swatch_of(ui: &Ui, rect: Rect, colour: Colour, t: Tokens) {
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(2), theme::document_colour(u8::MAX, u8::MAX, u8::MAX));
    if colour.is_none_or(|c| c[3] < u8::MAX) {
        let half = vec2(rect.width() / 2.0, rect.height() / 2.0);
        painter.rect_filled(Rect::from_min_size(rect.min, half), 0, t.grid_major);
        painter.rect_filled(Rect::from_min_size(rect.min + half, half), 0, t.grid_major);
    }
    if let Some([red, green, blue, alpha]) = colour {
        painter.rect_filled(rect, CornerRadius::same(2), theme::document_colour_alpha(red, green, blue, alpha));
    }
    painter.rect_stroke(rect, CornerRadius::same(2), Stroke::new(1.0, t.input_border), StrokeKind::Inside);
}
