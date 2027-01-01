//! The row of page tabs of a master's own window: the name of its one page. It has no list of pages, no button that adds one and no commands.

use egui::{Rect, Role, Sense, Ui, WidgetInfo};

use super::row_layout::RowLayout;
use super::{TabsState, paint_tab};
use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};

impl DiacraftApp {
    /// The row of the window in front, laid out as `row`.
    pub(super) fn page_of_master(&mut self, ui: &Ui, t: &Tokens, row: &RowLayout) {
        self.ui.tabs = TabsState::default();
        if let Some((page, place)) = paint_page_of_master(ui, t, row) {
            self.note(format!("page-tab.{page}"), place, true);
        }
    }
}

/// Paints the tab of the page. → the page with its place.
pub(super) fn paint_page_of_master(ui: &Ui, t: &Tokens, row: &RowLayout) -> Option<(u32, Rect)> {
    let (page, name) = row.pages.first()?;
    let place = *row.tab_rects(row.tabs).0.first()?;
    let resp = ui.interact(place, ui.scope_id().with(("page_tab", *page)), Sense::hover());
    resp.widget_info(|| WidgetInfo::selected(Role::Tab, true, true, name));
    let font = theme::font(size::BAR);
    paint_tab::paint_tab(ui, t, place, paint_tab::TabLook { name, active: true, lifted: false, resp: &resp, font: &font });
    Some((*page, place))
}
