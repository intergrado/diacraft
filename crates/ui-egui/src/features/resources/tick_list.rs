//! A list of tick boxes, one per resource: one Tab stop, the arrows move in it and Space ticks.
//!
//! Only the row the cursor is on takes the keyboard, so Tab goes from list to list. A row is named for a screen reader, and a mixed one says so.

use diacraft_i18n::tl;
use egui::accesskit::Role;
use egui::{Align, Id, Key, Modifiers, Rect, Sense, Ui, WidgetInfo, pos2, vec2};

use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{BoxMark, paint_check_box};

/// The height of one row.
pub(crate) const ROW: f32 = 22.0;

/// What a row's box shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mark {
    Off,
    On,
    /// The selected shapes do not share it.
    Mixed,
}

/// One list to draw.
pub(crate) struct TickList<'a> {
    pub(crate) id: Id,
    /// The start of the `ui.elements` name of a row: the row is `<element>.<number>`.
    pub(crate) element: &'a str,
    pub(crate) rows: &'a [(u32, String, Mark)],
    pub(crate) height: f32,
}

/// What a frame of a list did.
pub(crate) struct Ticked {
    /// The place of the row that was ticked or cleared.
    pub(crate) clicked: Option<usize>,
    /// Whether Enter was pressed while a row of the list had the keyboard, and was taken as OK.
    pub(crate) entered: bool,
}

impl TickList<'_> {
    /// Draws the list and moves in it by the arrows. `first` gives it the keyboard.
    pub(crate) fn show(&self, app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, first: bool) -> Ticked {
        let cursor_id = self.id.with("cursor");
        let mut cursor: usize = ui.data(|d| d.get_temp(cursor_id)).unwrap_or(0);
        cursor = cursor.min(self.rows.len().saturating_sub(1));
        let focused_row = self.focused_row(ui);
        if let Some(at) = focused_row {
            cursor = at;
        }
        // Enter is OK and not a click on the row that has the keyboard, which egui would make of it.
        let entered = focused_row.is_some() && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
        let moved = focused_row.is_some() && self.moved(ui, &mut cursor);
        let mut clicked = None;
        let area = crate::card_scroll(self.height).id_salt(self.id).auto_shrink([false, true]).show(ui, |ui| {
            for (at, (number, name, mark)) in self.rows.iter().enumerate() {
                if self.row(app, ui, t, (at, *number, name, *mark), cursor == at, moved) {
                    clicked = Some(at);
                    cursor = at;
                }
            }
        });
        // After the rows: egui forgets a focus asked for a widget that the frame has not drawn yet.
        if first || moved {
            self.focus(ui, cursor);
        }
        app.note(format!("{}.list", self.element), area.inner_rect, true);
        ui.data_mut(|d| d.insert_temp(cursor_id, cursor));
        Ticked { clicked, entered }
    }

    /// The id of the widget of row `at`.
    fn row_id(&self, at: usize) -> Id {
        self.id.with(("row", at))
    }

    fn focus(&self, ui: &Ui, at: usize) {
        if !self.rows.is_empty() {
            ui.memory_mut(|m| m.request_focus(self.row_id(at)));
        }
    }

    /// The row of this list that has the keyboard.
    fn focused_row(&self, ui: &Ui) -> Option<usize> {
        let focused = ui.memory(egui::Memory::focused)?;
        (0..self.rows.len()).find(|at| self.row_id(*at) == focused)
    }

    /// Moves `cursor` by the arrow, Home and End keys pressed. → whether it moved.
    fn moved(&self, ui: &Ui, cursor: &mut usize) -> bool {
        let last = self.rows.len().saturating_sub(1);
        let was = *cursor;
        ui.input_mut(|i| {
            if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                *cursor = cursor.saturating_add(1).min(last);
            }
            if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                *cursor = cursor.saturating_sub(1);
            }
            if i.consume_key(Modifiers::NONE, Key::Home) {
                *cursor = 0;
            }
            if i.consume_key(Modifiers::NONE, Key::End) {
                *cursor = last;
            }
        });
        was != *cursor
    }

    /// One row. → whether it was ticked or cleared.
    fn row(&self, app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, of: (usize, u32, &str, Mark), is_cursor: bool, moved: bool) -> bool {
        let (at, number, name, mark) = of;
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
        let sense = if is_cursor { Sense::click() } else { Sense::CLICK };
        let response = ui.interact(rect, self.row_id(at), sense);
        if is_cursor {
            let filter = egui::EventFilter { vertical_arrows: true, ..egui::EventFilter::default() };
            ui.memory_mut(|m| m.set_focus_lock_filter(response.id, filter));
            if moved {
                response.scroll_to_me(None::<Align>);
            }
        }
        response.widget_info(|| match mark {
            Mark::Mixed => WidgetInfo::labeled(Role::CheckBox, true, format!("{name}, {}", tl!("mixed"))),
            mark => WidgetInfo::selected(Role::CheckBox, true, mark == Mark::On, name),
        });
        if ui.is_rect_visible(rect) {
            paint_row(ui, t, rect, name, mark, response.has_focus(), response.hovered());
        }
        app.note(format!("{}.{number}", self.element), rect, true);
        let clicked = response.clicked();
        if clicked {
            response.request_focus();
        }
        clicked
    }
}

fn paint_row(ui: &Ui, t: &Tokens, rect: Rect, name: &str, mark: Mark, focused: bool, hovered: bool) {
    let painter = ui.painter();
    if focused || hovered {
        painter.rect_filled(rect, 3.0, t.hover);
    }
    let square = Rect::from_center_size(pos2(rect.left() + 10.0, rect.center().y), vec2(13.0, 13.0));
    let ink = t.text;
    let mark = match mark {
        Mark::Off => BoxMark::Clear,
        Mark::On => BoxMark::Tick(ink),
        Mark::Mixed => BoxMark::Dash(egui::Stroke::new(1.6, ink)),
    };
    let edge = if focused { t.accent } else { t.input_border };
    paint_check_box(painter, square, t.input_fill, edge, mark);
    let text = painter.layout_no_wrap(name.to_owned(), theme::font(size::LABEL), t.text);
    let clip = rect.intersect(painter.clip_rect());
    painter.with_clip_rect(clip).galley(pos2(rect.left() + 22.0, rect.center().y - text.size().y / 2.0), text, t.text);
}
