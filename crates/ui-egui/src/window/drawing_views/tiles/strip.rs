//! The strip over a tile, with the window's name and the button that gives the window the whole drawing area, and the frame round the tile.
//!
//! The strip of the window in front is filled with the accent and its frame is as thick as frames are; the other strips are in the colour of the title bar with a thin line round their
//! tiles. The two differ in lightness and in thickness, so that nobody has to tell them by their colour.

use diacraft_i18n::{filled, tl};
use egui::{Align2, Color32, Id, Pos2, Rect, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2};

use super::{FRAME, Parts, STRIP};
use crate::app::DiacraftApp;
use crate::canvas::touch::REACH;
use crate::help::ScreenTips as _;
use crate::state::drawings::WindowName;
use crate::window::drawing_views::{ViewId, cut_name};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{is_double_click, name_button, text_width};

/// The room before the name.
const NAME_PAD: f32 = 8.0;

/// Half the side of the square that the button shows, and how thick its upper line is.
const ICON: f32 = 4.5;
const ICON_TOP: f32 = 2.0;

/// What a person asked of a tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Ask {
    /// The window comes to the front.
    Front,
    /// The window fills the drawing area, and the tiling ends.
    Alone,
}

impl DiacraftApp {
    /// Draws the strip of a tile. A press on one behind has brought its window to the front already (`area.rs`). → what else was asked of it.
    pub(super) fn tile_strip(&mut self, ui: &mut Ui, t: &Tokens, parts: Parts, window: &WindowName, front: bool) -> Option<Ask> {
        let view = window.tab.view;
        let strip = self.clear_of_the_panels(ui, parts.strip);
        let title = format!("{}{}{}", if window.unsaved { "*" } else { "" }, window.name, window.suffix);
        let bar = ui.interact(strip, Id::unique(("tile.strip", view)), Sense::click());
        bar.widget_info(|| WidgetInfo::selected(Role::Button, true, front, &title));
        let side = parts.strip.height().min(parts.strip.width());
        let button = Rect::from_min_max(pos2(parts.strip.right() - side, parts.strip.top()), parts.strip.max);
        let large = ui.interact(button.intersect(strip), maximize_id(view), Sense::click());
        // i18n: The button at the end of the strip over a window that stands beside others: the window then fills the drawing area. {name}: the name of the window.
        let words = filled(tl!("Maximize {name}"), &[("name", &format!("{}{}", window.name, window.suffix))]);
        name_button(&large, true, &words);
        self.note(format!("tile.{view}.strip"), strip, true);
        self.note(format!("tile.{view}.maximize"), button, true);
        let fill = match (front, bar.hovered() || large.hovered()) {
            (true, _) => t.accent,
            (false, true) => t.top_bar_hover,
            (false, false) => t.top_bar_fill,
        };
        let ink = if front { t.accent_text } else { t.text_dim };
        ui.painter().rect_filled(parts.strip, 0.0, fill);
        paint_name(ui, parts.strip.with_max_x(button.left()), window, ink);
        paint_square(ui, button.center(), if large.hovered() && !front { t.text } else { ink });
        if bar.has_focus() || large.has_focus() {
            ui.painter().rect_stroke(if bar.has_focus() { strip } else { button }, 0.0, Stroke::new(1.5, ink), StrokeKind::Inside);
        }
        let bar = bar.screen_tip(window.path.as_deref().unwrap_or(&title));
        let large = large.screen_tip(self.tip_with_key(ui.ctx(), &words, true, "window.maximizeView"));
        if large.clicked() || is_double_click(&bar) {
            Some(Ask::Alone)
        } else {
            // The key of a strip that has the keyboard, and the press of a screen reader.
            (!front && bar.clicked()).then_some(Ask::Front)
        }
    }
}

/// The height of a strip: what a finger can press once one has touched the window.
pub(super) fn strip_height(ui: &Ui) -> f32 {
    if ui.input(|i| i.has_touch_screen()) { REACH * 2.0 } else { STRIP }
}

/// The id of the button that makes the window `view` large.
pub(super) fn maximize_id(view: ViewId) -> Id {
    Id::unique(("tile.maximize", view))
}

/// The frame of the tile `tile`: `thick` for the window in front, and for one that a master being carried would land in.
pub(super) fn paint_frame(ui: &Ui, t: &Tokens, tile: Rect, thick: bool) {
    let line = if thick { Stroke::new(FRAME, t.accent) } else { Stroke::new(1.0, t.separator) };
    ui.painter().rect_stroke(tile, 0.0, line, StrokeKind::Inside);
}

/// The name in `room`, cut before the folder and the number that tell its window from another.
fn paint_name(ui: &Ui, room: Rect, window: &WindowName, ink: Color32) {
    let font = theme::font(size::BAR);
    let starred = format!("{}{}", if window.unsaved { "*" } else { "" }, window.name);
    let shown = cut_name(&starred, &window.suffix, room.width() - NAME_PAD, |text| text_width(ui, text, &font));
    ui.painter().with_clip_rect(room).text(pos2(room.left() + NAME_PAD, room.center().y), Align2::LEFT_CENTER, shown, font, ink);
}

/// The square of the button, with a thick upper side: a window with its strip.
fn paint_square(ui: &Ui, middle: Pos2, ink: Color32) {
    let square = Rect::from_center_size(middle, vec2(ICON * 2.0, ICON * 2.0));
    ui.painter().rect_stroke(square, 0.0, Stroke::new(1.0, ink), StrokeKind::Inside);
    ui.painter().rect_filled(Rect::from_min_size(square.min, vec2(square.width(), ICON_TOP)), 0.0, ink);
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/window/drawing_views/tiles/strip/tests.rs"]
mod tests;
