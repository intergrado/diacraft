//! The window's context menu of the drawing area: which table a right click shows, and what the click adds to it.

use egui::Ui;

use super::{Cx, menu_row, menu_width};
use crate::app::DiacraftApp;
use crate::ribbon::spec::{self, Ctl};
use crate::ribbon::{link_rows, shape_actions};
use crate::window::widgets::menu_scroll;

/// The ids of the connector menu's routing rows, which the shape menu ends with when the selection holds a connector and another shape.
/// They are the connector menu's own rows, so they keep their commands and Reset Connector its enabling.
const CONNECTOR_ROWS: [&str; 4] =
    ["ConnectorRightAngleConnector", "ConnectorStraightConnector", "ConnectorCurvedConnector", "ConnectorResetConnector"];

/// The rows that the window of a master does not have: those about a page of the drawing, and those that make a comment, which a master does not hold.
const NOT_OF_A_MASTER: [&str; 5] =
    ["CanvasAddComment", "CanvasCopyPageExcalidraw", "CanvasCopyPageMermaid", "CanvasProcessProperties", "ConnectorAddComment"];

impl DiacraftApp {
    /// The window's context menu of the drawing area: the rows a right click offers (`spec::CANVAS_MENU`), the short menu of a click on no shape
    /// (`spec::EMPTY_CANVAS_MENU`, with one row more on a BPMN page), and when the shapes selected are connectors the connector's own (`spec::CONNECTOR_MENU`).
    /// A selection that holds a connector and another shape keeps the shape menu, which ends with the connector's routing rows.
    pub(crate) fn canvas_menu_rows(&mut self, ui: &mut Ui) {
        let cx = Cx { t: crate::window::theme::Tokens::get(ui.ctx()), tab: "canvas" };
        // The menu of an open text has its own rows and nothing of a shape (`edit/typing/text_menu.rs`).
        let words = self.text_menu_shown();
        let (rows, connector_rows) = if words {
            (spec::TEXT_MENU, false)
        } else if self.ui.edit.context_hit().is_none() {
            (self.empty_place_menu(), false)
        } else if self.selection_is_connectors() {
            (spec::CONNECTOR_MENU, false)
        } else if self.selection_has_lane() {
            (spec::LANE_MENU, false)
        } else if self.selection_is_swimlane_part() {
            (spec::PHASE_MENU, false)
        } else {
            // A connector selected beside another shape adds the connector menu's routing rows to the shape menu's end.
            (spec::CANVAS_MENU, self.selection_kinds() == (true, true) && !self.other_lines_selected())
        };
        // In developer mode, and with the Developer tab on, the first row is Show ShapeSheet: the shape's sheet, else the page's.
        let mut all: Vec<Ctl> = Vec::with_capacity(rows.len() + CONNECTOR_ROWS.len() + 1);
        if (self.developer_mode() || self.developer_tab()) && !words {
            all.push(spec::CANVAS_SHOW_SHEET);
        }
        all.extend(rows.iter().filter(|c| !(CONNECTOR_ROWS.contains(&c.id) && self.other_lines_selected())).copied());
        self.keep_selection_rows(&mut all);
        if self.ui.drawing_views.shows_a_master() {
            all.retain(|row| !NOT_OF_A_MASTER.contains(&row.id));
        }
        if connector_rows {
            all.extend(spec::CONNECTOR_MENU.iter().filter(|c| CONNECTOR_ROWS.contains(&c.id)).copied());
        }
        // The shape under the click puts its own items above the usual rows, and those at the bottom of its menu below them (`shape_actions.rs`).
        let own = self.current_page().zip(self.ui.edit.context_hit()).filter(|_| !words);
        // Paste Special... is on the menu of an empty part of the page (its own short menu) and of a picture, after Paste, and not on a plain shape's (
        // as the reference has them).
        if own.is_some_and(|(page, id)| self.shape_is_picture(page, id))
            && !all.iter().any(|ctl| ctl.id == spec::CANVAS_PASTE_SPECIAL.id)
            && let Some(at) = all.iter().position(|ctl| ctl.id == "CanvasPaste")
        {
            all.insert(at + 1, spec::CANVAS_PASTE_SPECIAL);
        }
        let (of, actions) = shape_actions::under_click(self, words);
        // A shape with links, right-clicked alone, and a page with links of its own list them by name in place of Hyperlink..., and Edit Hyperlinks... follows them (`link_rows.rs`).
        let links = if words { None } else { link_rows::of_menu(self, own) };
        if links.is_some() {
            for item in all.iter_mut() {
                match item.id {
                    "CanvasHyperlink" => *item = spec::CANVAS_EDIT_HYPERLINKS,
                    "ConnectorHyperlink" => *item = spec::CONNECTOR_EDIT_HYPERLINKS,
                    _ => {}
                }
            }
        }
        // A menu taller than the window scrolls inside it.
        let width = menu_width(ui, &all, false).max(shape_actions::width(ui, &actions)).max(link_rows::width(ui, links.as_ref()));
        let cap = self.mini_menu_cap(ui.ctx().content_rect(), egui::Frame::popup(ui.style()).total_margin().sum().y);
        menu_scroll::tall_menu_capped(ui, &cx.t, width, cap, |ui| {
            if words {
                self.text_menu_word_rows(ui);
            }
            if let Some(of) = of {
                shape_actions::rows(self, ui, cx, of, &actions, false);
            }
            for item in &all {
                if matches!(item.id, "CanvasHyperlink" | "ConnectorHyperlink")
                    && let Some((page, id, links)) = &links
                {
                    link_rows::rows(self, ui, cx, *page, *id, links);
                }
                menu_row(self, ui, cx, item);
            }
            if let Some(of) = of {
                shape_actions::rows(self, ui, cx, of, &actions, true);
            }
        });
    }
}
