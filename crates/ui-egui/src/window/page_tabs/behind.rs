//! The row of page tabs of a window that is not in front (`drawing_views/tiles.rs`), painted as the window left it.

use egui::{Rect, Sense, Ui, UiBuilder, vec2};

use super::page_of_master::paint_page_of_master;
use super::row_layout::RowLayout;
use super::{paint_add, paint_all, paint_background_line, paint_tab, tab_scroller};
use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};

/// What a part of the row senses while its window is behind: the press, and no stop of the Tab key.
const PRESS: Sense = Sense::CLICK.union(Sense::DRAG);

impl DiacraftApp {
    /// Paints the row in the whole of `ui`, for the window in the window's fields. Each part takes the pointer under the id that it has in front, so that a press on it is that window's once it
    /// has come to the front, in the same frame. Nothing is done here. → each tab in view with its place.
    pub(crate) fn page_tabs_behind(&mut self, ui: &mut Ui, t: &Tokens) -> Vec<(u32, Rect)> {
        let Some(current) = self.page_on_view() else { return Vec::new() };
        let tabs_part = self.lower_bar_in_row_behind(ui, t);
        if self.group_on_view(current).is_some() {
            return Vec::new();
        }
        let row = RowLayout::of(ui, self.document_on_view(), tabs_part);
        if self.ui.drawing_views.document_held().is_master() {
            return paint_page_of_master(ui, t, &row).into_iter().collect();
        }
        let all = ui.interact(row.all, ui.scope_id().with("all_pages"), PRESS);
        paint_all(ui, t, row.all, &all);
        let add = ui.interact(row.add, ui.scope_id().with("add_page"), PRESS);
        paint_add(ui, t, row.add, &add, true);
        let mut child = ui.new_child(UiBuilder::new().max_rect(row.tabs));
        child.set_clip_rect(row.tabs);
        let font = theme::font(size::BAR);
        let mut in_view = Vec::new();
        tab_scroller().show(&mut child, |ui| {
            let (strip, _) = ui.allocate_exact_size(vec2(row.strip_width().max(row.tabs.width()), row.tabs.height()), Sense::hover());
            let (rects, line) = row.tab_rects(strip);
            paint_background_line(ui, t, line, rects.first());
            for ((id, name), r) in row.pages.iter().zip(rects) {
                let resp = ui.interact(r, ui.scope_id().with(("page_tab", *id)), PRESS);
                paint_tab::paint_tab(ui, t, r, paint_tab::TabLook { name, active: *id == current, lifted: false, resp: &resp, font: &font });
                let shown = r.intersect(ui.clip_rect());
                if shown.is_positive() {
                    in_view.push((*id, shown));
                }
            }
        });
        in_view
    }
}
