//! The pages of the drawing as the Process Document card offers them, each with its tick, the two buttons that tick many and the number chosen.

use diacraft_i18n::{filled, tc, tl, tn};
use egui::{Button, Id, RichText, Ui, vec2};
use serde_json::{Value, json};

use super::choices::page_id;
use crate::app::DiacraftApp;
use crate::features::resources::tick_list::{Mark, ROW, TickList};
use crate::window::theme::{self, Tokens, size};

/// The most rows of the list on view at a time.
const ROWS: f32 = 5.0;

/// The foreground pages, in the drawing's order.
pub(super) struct PageList {
    rows: Vec<PageRow>,
}

/// One page of the list.
struct PageRow {
    id: u32,
    name: String,
    /// Whether it holds a BPMN element.
    bpmn: bool,
    /// The elements a report tells of it, where the page can be read.
    elements: Option<u64>,
    ticked: bool,
}

impl PageList {
    /// The pages of `answer`, what `process.document_options` said, ticked as a call without choices would take them.
    pub(super) fn read(answer: &Value) -> PageList {
        let chosen = &answer["options"]["pages"];
        let all = chosen.as_str() == Some("all");
        let ids: Vec<u32> = chosen.as_array().map(|ids| ids.iter().filter_map(page_id).collect()).unwrap_or_default();
        let rows = answer["pages"].as_array().map(Vec::as_slice).unwrap_or_default();
        let rows = rows
            .iter()
            .filter_map(|page| {
                let id = page_id(&page["id"])?;
                Some(PageRow {
                    id,
                    name: page["name"].as_str().unwrap_or_default().to_owned(),
                    bpmn: page["bpmn"] == true,
                    elements: page["elements"].as_u64(),
                    ticked: all || ids.contains(&id),
                })
            })
            .collect();
        PageList { rows }
    }

    /// The ids of the pages ticked, in the list's order.
    pub(super) fn ticked(&self) -> Vec<u32> {
        self.rows.iter().filter(|row| row.ticked).map(|row| row.id).collect()
    }

    /// Ticks the pages that hold BPMN shapes, and every page when none does; no other stays ticked.
    fn tick_process_pages(&mut self) {
        let any = self.rows.iter().any(|row| row.bpmn);
        for row in &mut self.rows {
            row.ticked = row.bpmn || !any;
        }
    }

    fn tick_none(&mut self) {
        for row in &mut self.rows {
            row.ticked = false;
        }
    }

    /// Each page as the window state says it.
    pub(super) fn state(&self) -> Value {
        self.rows.iter().map(|row| json!({"id": row.id, "name": row.name, "elements": row.elements, "ticked": row.ticked})).collect()
    }

    /// Draws the heading, the two buttons, the list and the number of pages chosen. → whether Enter was pressed on a row, which saves.
    pub(super) fn show(&mut self, app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens) -> bool {
        ui.label(RichText::new(tl!("Pages")).font(theme::font(size::LABEL)).color(t.text));
        ui.horizontal(|ui| {
            let button = |words: &'static str| Button::new(RichText::new(words).font(theme::font(size::LABEL))).min_size(vec2(84.0, 24.0));
            let process = ui.add(button(tl!("All process pages")));
            app.note("processDocument.allProcessPages", process.rect, true);
            let none = ui.add(button(tc!("dialog.pages", "None")));
            app.note("processDocument.none", none.rect, true);
            if process.clicked() {
                self.tick_process_pages();
            }
            if none.clicked() {
                self.tick_none();
            }
        });
        let shown: Vec<(u32, String, Mark)> = self.rows.iter().map(|row| (row.id, label_of(row), mark_of(row))).collect();
        let list = TickList { id: Id::unique("process_document_pages"), element: "processDocument.page", rows: &shown, height: ROWS * ROW };
        let ticked = list.show(app, ui, t, false);
        if let Some(row) = ticked.clicked.and_then(|at| self.rows.get_mut(at)) {
            row.ticked = !row.ticked;
        }
        self.say_count(app, ui, t);
        ticked.entered
    }

    fn say_count(&self, app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens) {
        let words =
            filled(tl!("Pages chosen: {count} of {total}"), &[("count", &self.ticked().len().to_string()), ("total", &self.rows.len().to_string())]);
        let said = ui.label(RichText::new(&words).font(theme::font(size::LABEL)).color(t.text_dim));
        app.note("processDocument.chosen", said.rect, true);
        crate::window::widgets::live_region(ui.ctx(), "processDocument.chosen", said.rect.min, &words);
    }
}

/// The row as the list says it: the page's name and the number of its elements.
fn label_of(row: &PageRow) -> String {
    match row.elements {
        Some(elements) => filled(&tn!(elements, "{name} ({n} element)", "{name} ({n} elements)"), &[("name", &row.name)]),
        None => row.name.clone(),
    }
}

fn mark_of(row: &PageRow) -> Mark {
    if row.ticked { Mark::On } else { Mark::Off }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/process_document/pages/tests.rs"]
mod tests;
