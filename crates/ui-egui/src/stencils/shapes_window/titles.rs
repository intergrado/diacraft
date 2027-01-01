//! The stack of stencil titles between More Shapes and the masters (to -7, -22 and -23): Quick
//! Shapes first, a row for each open stencil, in a list of its own that scrolls; the stencil on view bold in a rounded border; a click shows a
//! stencil, a drag reorders, a right click opens the title's menu; and the divider under the list, which a drag moves. A stencil file that is
//! being read has a greyed row that says Reading..., under them.

mod stencil_marks;

use diacraft_i18n::{n_, text, tl};
use egui::{
    CornerRadius, CursorIcon, Rect, Role, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder, WidgetInfo, pos2, scroll_area::ScrollBarVisibility,
    vec2,
};
use serde_json::json;

use super::keys::Part;
use super::menus::TitleChoice;
use super::scrollbar::{self, Shown};
use crate::app::DiacraftApp;
use crate::files::save::Then;
use crate::help::ScreenTips as _;
use crate::stencils::metrics::Metrics;
use crate::stencils::stencil_reads::reading_id;
use crate::stencils::{StencilInfo, stack};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets;

/// The least the gallery keeps when the title list is made taller.
const MIN_GALLERY: f32 = 96.0;
/// The gap at each side of a title row, and the words' gap in it.
const SIDE: f32 = 4.0;
const INSET: f32 = 8.0;
/// What the row of a stencil file that is being read says beside its name.
const READING: &str = n_!("Reading...");

impl DiacraftApp {
    /// The title list. `whole`: it takes all the height that is left, as nothing stands under it.
    pub(super) fn title_list(&mut self, ui: &mut Ui, t: &Tokens, m: &Metrics, stencils: &[StencilInfo], whole: bool) {
        let wanted = self.ui.stencils.pane.titles_height.unwrap_or(m.titles);
        let height = if whole { ui.available_height().max(m.title_pitch) } else { list_height(wanted, m.title_pitch, ui.available_height()) };
        let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        self.ui.stencils.pane.titles_shown = height;
        self.note("shapes.titles", area, true);
        let current = self.current_stencil();
        let movable = stack::movable(stencils);
        let mut child = ui.new_child(UiBuilder::new().max_rect(area));
        child.set_clip_rect(area.intersect(ui.clip_rect()));
        // Where each stencil that moves stands, for a row let go.
        let mut places: Vec<(String, f32)> = Vec::new();
        let mut dropped: Option<(String, f32)> = None;
        let mut scroll = ScrollArea::vertical()
            .id_salt("shapes_titles")
            .auto_shrink([false, false])
            .min_scrolled_height(0.0)
            .max_height(height)
            .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden);
        if let Some(offset) = self.ui.stencils.pane.titles_jump.take() {
            scroll = scroll.vertical_scroll_offset(offset);
        }
        // Where the rows begin: how far the list is scrolled.
        let mut rows_top = area.top();
        self.ui.stencils.drops.titles.clear();
        let shown = scroll.show(&mut child, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            rows_top = ui.cursor().top();
            for stencil in stack::rows(stencils) {
                let place = movable.iter().position(|id| *id == stencil.id).map(|at| (at, movable.len()));
                let on = current.as_deref() == Some(stencil.id.as_str());
                let (rect, released) = self.title_row(ui, t, m, stencil, on, place);
                self.note_title_row(ui, stencil, rect);
                if place.is_some() {
                    places.push((stencil.id.clone(), rect.center().y));
                }
                dropped = released.map(|at| (stencil.id.clone(), at)).or(dropped.take());
            }
            self.reading_rows(ui, t, m);
        });
        self.insertion_mark(ui, t, area, &places, m.title_pitch);
        let bar = Shown { area, content: shown.content_size.y, offset: area.top() - rows_top, step: m.title_pitch };
        if let Some((rect, asked)) = scrollbar::scroll_bar(ui, t, bar, "shapes.titles.scrollbar") {
            self.note("shapes.titles.scrollbar", rect, true);
            if asked.is_some() {
                self.ui.stencils.pane.titles_jump = asked;
                ui.ctx().request_repaint();
            }
        }
        if let Some((id, at)) = dropped {
            let others: Vec<f32> = places.iter().filter(|(other, _)| *other != id).map(|(_, y)| *y).collect();
            if area.y_range().expand(m.title_pitch).contains(at)
                && let Err(e) = self.execute("shapes.moveStencil", &json!({ "id": id, "to": drop_place(&others, at) }))
            {
                self.say_failure(&e);
            }
        }
    }

    /// One title row. → where it stands, and the height at which it was let go when it was dragged.
    fn title_row(
        &mut self,
        ui: &mut Ui,
        t: &Tokens,
        m: &Metrics,
        stencil: &StencilInfo,
        on: bool,
        place: Option<(usize, usize)>,
    ) -> (egui::Rect, Option<f32>) {
        let (slot, _) = ui.allocate_exact_size(vec2(ui.available_width(), m.title_pitch), Sense::hover());
        let r = row_rect(slot);
        let resp = ui.interact(r, ui.scope_id().with(("title", &stencil.id)), Sense::click_and_drag());
        resp.widget_info(|| WidgetInfo::selected(Role::Button, true, on, stencil_marks::row_name(stencil)));
        let painter = ui.painter();
        if !on && (resp.hovered() || resp.dragged()) {
            painter.rect_filled(r, super::menus::ROUND, t.hover);
        }
        if on {
            painter.rect_stroke(r, super::menus::ROUND, Stroke::new(1.0, t.text_dim), StrokeKind::Inside);
        }
        if resp.has_focus() {
            painter.rect_stroke(r.shrink(2.0), CornerRadius::same(4), Stroke::new(1.5, t.accent), StrokeKind::Inside);
        }
        let font = if on { theme::font_strong(size::LABEL) } else { theme::font(size::LABEL) };
        let mut words = r.shrink2(vec2(INSET, 0.0));
        if let Some(mark) = stencil_marks::paint(ui.painter(), t, r, stencil) {
            words = words.with_max_x(mark.left() - SIDE);
            self.note(format!("shapes.mark.{}", stencil.name), mark, true);
        }
        let cut = super::single_line(ui, words, stencil.shown_name(), font, t.text);
        self.note(format!("shapes.stencil.{}", stencil.name), r, true);
        self.pane_focusable(ui, &resp, Part::Title(stencil.id.clone()));
        // The row of the stencil on view comes into view once, when it becomes the one on view or the keyboard goes to it.
        if self.ui.stencils.pane.reveal_title.as_deref() == Some(stencil.id.as_str()) {
            self.ui.stencils.pane.reveal_title = None;
            ui.scroll_to_rect_animation(slot, None, egui::style::ScrollAnimation::none());
        }
        if resp.clicked() {
            resp.request_focus();
            if !on && let Err(e) = self.execute("window.stencil", &json!({ "stencil": stencil.id })) {
                self.say_failure(&e);
            }
        }
        if resp.drag_started() && place.is_some() {
            self.ui.stencils.pane.title_drag = Some(stencil.id.clone());
        }
        let released = (resp.drag_stopped() && self.ui.stencils.pane.title_drag.as_deref() == Some(stencil.id.as_str()))
            .then(|| ui.input(|i| i.pointer.latest_pos()).map(|p| p.y))
            .flatten();
        if resp.drag_stopped() {
            self.ui.stencils.pane.title_drag = None;
        }
        let mut chosen = None;
        self.shapes_context_menu(&resp).show(|ui| chosen = self.title_menu(ui, t, stencil, place));
        if let Some(choice) = chosen {
            egui::Popup::close_all(ui.ctx());
            self.do_title_choice(ui.ctx(), stencil, choice);
        }
        if cut {
            resp.screen_tip(stencil.shown_name());
        }
        (r, released)
    }

    /// A row for each stencil file that is being read or waits to be.
    fn reading_rows(&mut self, ui: &mut Ui, t: &Tokens, m: &Metrics) {
        for (row, name) in self.ui.stencils.reads.rows() {
            self.reading_row(ui, t, m, row, &name);
        }
    }

    /// The row of the file `name` that is not open yet: its name and **Reading...**, greyed. It shows no stencil; Close on its menu stops waiting for it.
    fn reading_row(&mut self, ui: &mut Ui, t: &Tokens, m: &Metrics, row: u32, name: &str) {
        let (slot, _) = ui.allocate_exact_size(vec2(ui.available_width(), m.title_pitch), Sense::hover());
        let r = row_rect(slot);
        let id = reading_id(row);
        let resp = ui.interact(r, ui.scope_id().with(("reading", row)), Sense::click());
        let label = tl!("{name}, Reading...").replace("{name}", name);
        widgets::name_button(&resp, true, &label);
        if resp.hovered() {
            ui.painter().rect_filled(r, super::menus::ROUND, t.hover);
        }
        if resp.has_focus() {
            ui.painter().rect_stroke(r.shrink(2.0), CornerRadius::same(4), Stroke::new(1.5, t.accent), StrokeKind::Inside);
        }
        let font = theme::font(size::LABEL);
        let reading = text(READING);
        let words = ui.painter().layout_no_wrap(reading.to_owned(), font.clone(), t.text_disabled);
        // The words stand at the row's right end. They are cut only where the row is narrower than they are.
        let room = r.width() - 2.0 * INSET;
        let words_cut = words.size().x > room;
        let at = pos2(r.right() - INSET - words.size().x.min(room), r.center().y - words.size().y / 2.0);
        let name_room = r.shrink2(vec2(INSET, 0.0)).with_max_x((at.x - SIDE).max(r.left() + INSET));
        let cut = super::single_line(ui, name_room, name, font.clone(), t.text_disabled);
        if words_cut {
            super::single_line(ui, r.shrink2(vec2(INSET, 0.0)), reading, font, t.text_disabled);
        } else {
            ui.painter().with_clip_rect(r.intersect(ui.clip_rect())).galley(at, words, t.text_disabled);
        }
        self.note(format!("shapes.reading.{name}"), r, true);
        self.pane_focusable(ui, &resp, Part::Title(id.clone()));
        if self.ui.stencils.pane.reveal_title.as_deref() == Some(id.as_str()) {
            self.ui.stencils.pane.reveal_title = None;
            ui.scroll_to_rect_animation(slot, None, egui::style::ScrollAnimation::none());
        }
        if resp.clicked() {
            resp.request_focus();
        }
        let mut close = false;
        self.shapes_context_menu(&resp).show(|ui| close = self.reading_menu(ui, t));
        if close {
            egui::Popup::close_all(ui.ctx());
            self.ui.stencils.reads.close(row);
            ui.ctx().request_repaint();
        }
        if words_cut {
            resp.screen_tip(label);
        } else if cut {
            resp.screen_tip(name);
        }
    }

    /// A line where the row being dragged would stand.
    fn insertion_mark(&self, ui: &Ui, t: &Tokens, area: egui::Rect, places: &[(String, f32)], pitch: f32) {
        let (Some(id), Some(at)) = (self.ui.stencils.pane.title_drag.as_deref(), ui.input(|i| i.pointer.latest_pos())) else { return };
        let others: Vec<f32> = places.iter().filter(|(other, _)| other != id).map(|(_, y)| *y).collect();
        let place = drop_place(&others, at.y);
        let y = others.get(place).map(|y| y - pitch / 2.0).or_else(|| others.last().map(|y| y + pitch / 2.0));
        if let Some(y) = y.filter(|y| area.y_range().contains(*y)) {
            ui.painter().hline(area.left() + SIDE..=area.right() - SIDE, y, Stroke::new(2.0, t.accent));
        }
    }

    /// What a title's menu chose, for the stencil of its row.
    fn do_title_choice(&mut self, ctx: &egui::Context, stencil: &StencilInfo, choice: TitleChoice) {
        let result = match choice {
            TitleChoice::Edit(on) => return self.choose_editing(ctx, &stencil.id, on),
            TitleChoice::Save => return self.choose_save(ctx, &stencil.id),
            TitleChoice::SaveAs => return self.choose_save_as(ctx, stencil),
            // A stencil open for editing is asked about first when it has changes.
            TitleChoice::Close if stencil.editable => return self.ask_then(ctx, Then::CloseStencil(stencil.id.clone())),
            TitleChoice::Move(by) => self.execute("shapes.moveStencil", &json!({ "id": stencil.id, "by": by })),
            TitleChoice::Reset => self.execute("stencil.reset", &json!({ "stencil": stencil.id })),
            TitleChoice::Float => self.execute("window.paneFloat", &json!({ "pane": "shapes", "floating": true })),
            TitleChoice::Close => self.execute("shapes.closeStencil", &json!({ "id": stencil.id })),
        };
        if let Err(e) = result {
            self.say_failure(&e);
        }
    }

    /// The divider between the titles and the masters: a thin line, which a drag moves down to show more titles.
    pub(super) fn titles_divider(&mut self, ui: &mut Ui, t: &Tokens, m: &Metrics) {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 7.0), Sense::hover());
        // It takes the click too: beside rows that do, a part that takes only drags is passed over.
        let resp = ui.interact(r, ui.scope_id().with("titles_divider"), Sense::click_and_drag());
        widgets::name_button(&resp, true, tl!("Resize the stencil titles"));
        let ink = if resp.hovered() || resp.dragged() { t.accent } else { t.separator };
        ui.painter().hline(r.left()..=r.right(), r.center().y, Stroke::new(1.0, ink));
        self.note("shapes.divider", r, true);
        if resp.hovered() || resp.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
        }
        if resp.drag_started() {
            let press = ui.input(|i| i.pointer.press_origin()).map_or(r.center().y, |p| p.y);
            self.ui.stencils.pane.divider_grab = Some((self.ui.stencils.pane.titles_shown, press));
        }
        if let (true, Some((height, press)), Some(at)) = (resp.dragged(), self.ui.stencils.pane.divider_grab, resp.interact_pointer_pos()) {
            self.ui.stencils.pane.titles_height = Some((height + at.y - press).max(m.title_pitch));
        }
        if resp.drag_stopped() {
            self.ui.stencils.pane.divider_grab = None;
        }
    }
}

/// Where a title row stands in the slot it is given: the sides kept clear, and the room of the scroll bar.
fn row_rect(slot: Rect) -> Rect {
    slot.shrink2(vec2(SIDE, 0.0)).with_max_x(slot.right() - scrollbar::WIDTH - 1.0)
}

/// The height of the title list: `wanted`, at least one row, and no more than leaves the gallery [`MIN_GALLERY`] of the `room` there is.
fn list_height(wanted: f32, pitch: f32, room: f32) -> f32 {
    let wanted = if wanted.is_finite() { wanted } else { pitch };
    wanted.clamp(pitch, (room - MIN_GALLERY).max(pitch))
}

/// The place among `others` (the middles of the other rows, from the top) that a row let go at the height `at` takes.
fn drop_place(others: &[f32], at: f32) -> usize {
    others.iter().filter(|middle| **middle < at).count()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/stencils/shapes_window/titles/tests.rs"]
mod tests;
