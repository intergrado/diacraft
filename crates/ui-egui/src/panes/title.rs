//! The title of a pane: the line of its header, a heading for a screen reader, which has the keyboard when the pane was opened from the keyboard.

mod buttons;
mod menu;
mod news;
mod upright;

pub(crate) use news::PaneNews;

use diacraft_i18n::{Lang, context_text};
use egui::{Align2, EventFilter, FontId, Key, Modifiers, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2};

use super::Pane;
use crate::app::DiacraftApp;
use crate::commands::shortcuts::consume_exact;
use crate::help::ScreenTips as _;
use crate::ribbon::controls::elided;
use crate::window::inner_window::Window;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::text_width;

/// The level of a pane's title among the headings of the window, whose own name is the first.
const LEVEL: usize = 2;

/// The keys that stay with a title that has the keyboard: Escape gives the keyboard back to the drawing, and is no Escape of the drawing's, which would clear the selection.
const TITLE_KEYS: EventFilter = EventFilter { tab: false, horizontal_arrows: false, vertical_arrows: false, escape: true };

impl DiacraftApp {
    /// Draws the title of `pane` in `place`, which ends where the buttons of the header begin: its words, cut where the room ends, a heading named by them, and the drag that takes the pane
    /// (`whole` is its rectangle) out of the dock or about the drawing.
    pub(super) fn draw_title(&mut self, ui: &Ui, t: &Tokens, pane: Pane, place: Rect, whole: Rect) {
        let title = self.pane_title(pane);
        let room = (place.width() - 12.0).max(0.0);
        let font = theme::font(size::TAB);
        let mut shown = title.clone();
        while shown.chars().count() > 4 && text_width(ui, &shown, &font) > room {
            shown = shown.chars().take(shown.chars().count().saturating_sub(2)).collect::<String>().trim_end().to_owned();
            if !shown.ends_with('\u{2026}') {
                shown.push('\u{2026}');
            }
            shown = shown.replace("\u{2026}\u{2026}", "\u{2026}");
        }
        ui.painter().text(pos2(place.left() + 10.0, place.center().y), Align2::LEFT_CENTER, &shown, font, t.text);
        let resp = ui.interact(place, ui.scope_id().with(("pane_title", pane.word())), Sense::click_and_drag());
        self.title_heading(ui, t, pane, &resp, &title);
        self.note(format!("pane.{}.title", pane.word()), place, true);
        let resp = tip_when_cut(resp, &shown, &title);
        self.title_gesture(ui, &resp, Window::Pane(pane), whole);
        self.menu_of_title(ui, &resp, pane);
    }

    /// Makes `resp`, the title of `pane`, a heading named by its words, and gives it the keyboard when the pane was opened from the keyboard. While it has the keyboard it wears the
    /// ring of a control that has, and Escape gives the keyboard back to the drawing.
    pub(super) fn title_heading(&mut self, ui: &Ui, t: &Tokens, pane: Pane, resp: &Response, title: &str) {
        resp.widget_info(|| WidgetInfo::labeled(Role::Heading, true, title));
        ui.ctx().accesskit_node_builder(resp.id, |node| node.set_level(LEVEL));
        if self.ui.panes.news.take_keyboard_for(pane) {
            ui.memory_mut(|m| m.request_focus_with_filter(resp.id, TITLE_KEYS));
        }
        if !resp.has_focus() {
            return;
        }
        self.ui.panes.news.titled = Some((pane, resp.id));
        ui.memory_mut(|m| m.set_focus_lock_filter(resp.id, TITLE_KEYS));
        if ui.input_mut(|i| consume_exact(i, Modifiers::NONE, Key::Escape)) {
            resp.surrender_focus();
            return;
        }
        ui.painter().rect_stroke(resp.rect, 3.0, Stroke::new(1.5, t.accent), StrokeKind::Inside);
    }

    /// What the title of a pane says: its name, and for Size & Position the name of the shape selected.
    pub(super) fn pane_title(&mut self, pane: Pane) -> String {
        match pane {
            Pane::SizePosition => self.size_position_title(),
            Pane::ShapeData => self.shape_data_title(),
            Pane::Compare => context_text("ribbon", &self.compare_title()).to_owned(),
            other => other.shown_title().to_owned(),
        }
    }
}

/// `words` as they are drawn in `room` points: whole in English, which draws them as it always has, and in another language cut with an ellipsis where they do not fit.
pub(in crate::panes) fn fitted(ui: &Ui, words: &str, font: &FontId, room: f32) -> String {
    if translated() { elided(ui, words, font, room) } else { words.to_owned() }
}

/// Gives `resp` the whole of `words` as its tip where `shown` cuts them, in another language than English.
pub(in crate::panes) fn tip_when_cut(resp: Response, shown: &str, words: &str) -> Response {
    if translated() && shown != words { resp.screen_tip(words) } else { resp }
}

/// Whether the window is in another language than English.
fn translated() -> bool {
    diacraft_i18n::current() != Lang::EN
}
