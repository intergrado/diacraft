//! The grid of a table of results: a heading for each column, which sorts by it, and a line for each row in the order shown.
//!
//! The first column stays while the others scroll sideways, and only the lines in view are laid out, so that a large table costs as much to draw as a small one.

use std::sync::Arc;

use diacraft_engine::doc::Owner;
use diacraft_engine::simulation::{Column, Measure, SheetColumn};
use diacraft_i18n::{tl, tn};
use egui::{Align2, Color32, EventFilter, Id, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2};

use super::data::{ResultsData, ShownTable};
use super::sort::Sort;
use super::{heading, keys};
use crate::app::DiacraftApp;
use crate::features::comments as comments_ui;
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets;

pub(super) const ROW_H: f32 = 22.0;
const HEADINGS_H: f32 = 24.0;
const CELL_PAD: f32 = 6.0;
/// The room of the arrow beside a heading's words, and the width of the first column.
const ARROW_W: f32 = 14.0;
const NAME_W: f32 = 200.0;

/// A column as the grid lays it out.
struct ShownColumn {
    column: Column,
    words: String,
    width: f32,
    is_number: bool,
}

/// What every line of the grid is drawn from.
struct Grid<'a> {
    data: &'a ResultsData,
    table: &'a ShownTable,
    columns: Vec<ShownColumn>,
    rows: Arc<Vec<usize>>,
}

/// What a press on a line asks of the rows chosen.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Press {
    Only,
    Toggle,
    Run,
    Context,
}

impl DiacraftApp {
    /// The grid of the table in front in `area`.
    pub(super) fn simulation_results_table(&mut self, ui: &mut Ui, t: &Tokens, area: Rect) {
        let rows = self.ui.simulation.results.rows();
        let Some(data) = self.ui.simulation.results.data.clone() else { return };
        let Some(table) = self.ui.simulation.results.front().and_then(|front| data.table(front.name)) else { return };
        let columns = table.columns.iter().zip(&table.sheet.columns).enumerate();
        let columns = columns.map(|(at, (&column, sheet))| shown_column(ui, column, sheet, at == 0)).collect();
        let grid = Grid { data: &data, table, columns, rows };
        self.follow_the_selection(&grid);
        let headings = Rect::from_min_size(area.min, vec2(area.width(), HEADINGS_H.min(area.height())));
        let list = Rect::from_min_max(pos2(area.left(), headings.bottom()), area.max);
        let id = self.results_focus_stop(ui, t, &grid, area);
        let (offset, press) = self.results_lines(ui, t, &grid, list);
        self.results_headings(ui, t, &grid, headings, offset);
        if let Some((line, press)) = press {
            ui.memory_mut(|m| m.request_focus(id));
            self.results_press(&grid, line, press);
            ui.ctx().request_repaint();
        }
    }

    /// The one stop of the keyboard in the panel, which covers the grid and names it. → its id.
    fn results_focus_stop(&mut self, ui: &mut Ui, t: &Tokens, grid: &Grid<'_>, area: Rect) -> Id {
        let id = keys::grid_id();
        let response = ui.interact(area, id, Sense::focusable_noninteractive());
        let count = u64::try_from(grid.rows.len()).unwrap_or(u64::MAX);
        // i18n: What a screen reader says of the table of results of a simulation: the table's name and how many rows it has.
        let label = tn!(count, "{table} table, {n} row", "{table} table, {n} rows").replace("{table}", heading::tab(grid.table.name));
        response.widget_info(|| WidgetInfo::labeled(egui::Role::Grid, true, &label));
        if response.has_focus() {
            let keep = EventFilter { horizontal_arrows: true, vertical_arrows: true, escape: true, ..EventFilter::default() };
            ui.memory_mut(|m| m.set_focus_lock_filter(id, keep));
            ui.painter().rect_stroke(area, 0.0, Stroke::new(2.0, t.accent), StrokeKind::Inside);
        }
        self.ui.simulation.results.grid = Some(id);
        self.note("simulation.results.grid", area, true);
        id
    }

    /// Brings the row of a shape that was just selected on the page into view, once.
    fn follow_the_selection(&mut self, grid: &Grid<'_>) {
        let marked = grid.rows.iter().position(|&row| self.results_row_is_marked(grid.table, row));
        let shape = marked.and_then(|line| grid.table.shapes.get(*grid.rows.get(line)?).copied().flatten());
        if shape != self.ui.simulation.results.followed {
            self.ui.simulation.results.followed = shape;
            self.ui.simulation.results.scroll_to = marked;
        }
    }

    /// The lines in view. → how far they are scrolled sideways, and the line that was pressed.
    fn results_lines(&mut self, ui: &mut Ui, t: &Tokens, grid: &Grid<'_>, list: Rect) -> (f32, Option<(usize, Press)>) {
        let mut inner = ui.new_child(UiBuilder::new().scope_id(Id::unique("simulation_results_lines")).max_rect(list));
        inner.set_clip_rect(list.intersect(ui.clip_rect()));
        inner.spacing_mut().item_spacing = Vec2::ZERO;
        let mut scroll = egui::ScrollArea::both().id_salt(("simulation_results_lines", grid.table.name)).auto_shrink([false, false]);
        if let Some(line) = self.ui.simulation.results.scroll_to.take() {
            let (offset, height) = self.ui.simulation.results.scrolled;
            scroll = scroll.vertical_scroll_offset(revealed(line, offset.y, height.max(ROW_H)));
        }
        if let Some(across) = self.ui.simulation.results.across.take() {
            let offset = self.ui.simulation.results.scrolled.0.x;
            scroll = scroll.horizontal_scroll_offset((offset + across).max(0.0));
        }
        let mut pressed = None;
        let output = scroll.show_rows(&mut inner, ROW_H, grid.rows.len(), |ui, range| {
            for line in range {
                if let Some(press) = self.results_line(ui, t, grid, line) {
                    pressed = Some((line, press));
                }
            }
        });
        let offset = output.state.clamped_offset();
        self.ui.simulation.results.scrolled = (offset, output.inner_rect.height());
        (offset.x, pressed)
    }

    /// One line: a cell for each column, the first of them held in view. → what a press on it asks.
    fn results_line(&mut self, ui: &mut Ui, t: &Tokens, grid: &Grid<'_>, line: usize) -> Option<Press> {
        let row = *grid.rows.get(line)?;
        let width: f32 = grid.columns.iter().map(|column| column.width).sum();
        let (rect, response) = ui.allocate_exact_size(vec2(width.max(ui.available_width()), ROW_H), Sense::CLICK);
        let seen = rect.intersect(ui.clip_rect());
        let is_chosen = u32::try_from(row).is_ok_and(|row| self.ui.simulation.results.selection.rows.contains(&row));
        let is_marked = self.results_row_is_marked(grid.table, row);
        let fill = if is_chosen || is_marked {
            t.accent_soft
        } else if response.hovered() {
            t.hover
        } else {
            t.panel_fill
        };
        ui.painter().rect_filled(rect, 0.0, fill);
        let is_gone = self.results_row_is_gone(grid.table, row);
        self.results_cells(ui, t, grid, (row, is_gone), (rect, seen.left(), fill));
        ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, t.separator));
        if is_marked {
            ui.painter().vline(seen.left() + 1.0, rect.y_range(), Stroke::new(2.0, t.accent));
        }
        if self.ui.simulation.results.selection.focus.is_some_and(|focus| usize::try_from(focus) == Ok(row)) {
            ui.painter().rect_stroke(seen, 0.0, Stroke::new(1.0, t.accent), StrokeKind::Inside);
        }
        let name = grid.data.label(grid.table, row, 0, is_gone);
        response.widget_info(|| WidgetInfo::labeled(egui::Role::Row, true, &name));
        ui.ctx().accesskit_node_builder(response.id, |node| node.set_selected(is_chosen || is_marked));
        self.note(format!("simulation.results.row.{row}"), seen, true);
        self.results_row_menu(t, &response);
        press_of(ui, &response)
    }

    /// The cells of the row `of`, the first painted last over the ones that scroll under it. `place` is the line, the left edge of the view and the line's fill.
    fn results_cells(&mut self, ui: &mut Ui, t: &Tokens, grid: &Grid<'_>, of: (usize, bool), place: (Rect, f32, Color32)) {
        let ((row, is_gone), (rect, left, fill)) = (of, place);
        let first = grid.columns.first().map_or(0.0, |column| column.width);
        let mut x = rect.left() + first;
        let mut cells = Vec::with_capacity(grid.columns.len());
        for (at, column) in grid.columns.iter().enumerate().skip(1) {
            cells.push((at, Rect::from_min_size(pos2(x, rect.top()), vec2(column.width, rect.height()))));
            x += column.width;
        }
        cells.push((0, Rect::from_min_size(pos2(left, rect.top()), vec2(first, rect.height()))));
        for (at, cell) in cells {
            let Some(column) = grid.columns.get(at) else { continue };
            if at == 0 {
                ui.painter().rect_filled(cell, 0.0, fill);
                ui.painter().vline(cell.right() - 0.5, cell.y_range(), Stroke::new(1.0, t.separator));
            }
            let ink = if is_gone { t.text_dim } else { t.text };
            let mut words = grid.data.text(grid.table, row, at);
            if at == 0 && is_gone {
                // i18n: After the name of a row of the results of a simulation whose shape was deleted since the run.
                words = tl!("{name} (no longer in the drawing)").replace("{name}", &words);
            }
            paint_words(ui, cell, &words, column.is_number, ink);
            let response = ui.interact(cell, ui.scope_id().with(("simulation_results_cell", row, at)), Sense::hover());
            let label = grid.data.label(grid.table, row, at, is_gone);
            response.widget_info(|| WidgetInfo::labeled(egui::Role::GridCell, true, &label));
            if let Some(tip) = grid.data.tip(grid.table, row, at) {
                response.screen_tip(tip);
            }
        }
    }

    /// The names of the columns, scrolled `offset` points to the left, the first of them held in view. A press on one sorts by it: up, then down, then not.
    fn results_headings(&mut self, ui: &mut Ui, t: &Tokens, grid: &Grid<'_>, headings: Rect, offset: f32) {
        let painter = ui.painter_at(headings);
        painter.rect_filled(headings, 0.0, t.panel_header_fill);
        let sort = self.ui.simulation.results.sort_of(grid.table.name);
        let first = grid.columns.first().map_or(0.0, |column| column.width);
        let mut x = headings.left() - offset + first;
        let mut cells = Vec::with_capacity(grid.columns.len());
        for column in grid.columns.iter().skip(1) {
            cells.push((column, Rect::from_min_size(pos2(x, headings.top()), vec2(column.width, headings.height()))));
            x += column.width;
        }
        let name = grid.columns.first().map(|column| (column, Rect::from_min_size(headings.min, vec2(first, headings.height()))));
        cells.extend(name);
        for (column, cell) in cells {
            painter.rect_filled(cell, 0.0, t.panel_header_fill);
            painter.vline(cell.right() - 0.5, headings.y_range(), Stroke::new(1.0, t.separator));
            let sorted = sort.filter(|sort| sort.column == column.column);
            self.results_heading(ui, t, grid, column, (cell, headings), sorted);
        }
        painter.hline(headings.x_range(), headings.bottom() - 0.5, Stroke::new(1.0, t.separator));
    }

    /// One heading in `cell`, seen within `headings`, with the arrow and the words of the way it is sorted.
    fn results_heading(&mut self, ui: &mut Ui, t: &Tokens, grid: &Grid<'_>, column: &ShownColumn, place: (Rect, Rect), sorted: Option<Sort>) {
        let (cell, headings) = place;
        let id = ui.scope_id().with(("simulation_results_heading", column.column.words()));
        let response = ui.interact(cell.intersect(headings), id, Sense::click());
        let words = match sorted {
            // i18n: What a screen reader says of the heading of a column that the rows are sorted by. {column} is the heading.
            Some(sort) if sort.is_descending => tl!("{column}, sorted descending").replace("{column}", &column.words),
            // i18n: What a screen reader says of the heading of a column that the rows are sorted by. {column} is the heading.
            Some(_) => tl!("{column}, sorted ascending").replace("{column}", &column.words),
            None => column.words.clone(),
        };
        response.widget_info(|| WidgetInfo::labeled(egui::Role::ColumnHeader, true, &words));
        let painter = ui.painter_at(headings);
        if response.hovered() {
            painter.rect_filled(cell, 0.0, t.hover);
        }
        let font = theme::font(size::LABEL);
        painter.text(pos2(cell.left() + CELL_PAD, cell.center().y), Align2::LEFT_CENTER, &column.words, font, t.text_dim);
        if let Some(sort) = sorted {
            paint_arrow(&painter, pos2(cell.right() - CELL_PAD - 4.0, cell.center().y), sort.is_descending, t.text);
        }
        self.note(format!("simulation.results.heading.{}", column.column.words()), cell, true);
        if response.clicked() {
            let table = grid.table.name;
            let results = &mut self.ui.simulation.results;
            results.sort(table, Sort::pressed(results.sort_of(table), column.column));
            ui.ctx().request_repaint();
        }
    }

    /// The menu of a right click on a line.
    fn results_row_menu(&mut self, t: &Tokens, response: &Response) {
        let mut copied = false;
        egui::Popup::context_menu(response).show(|ui| {
            // i18n: The entry of the menu of a row of the results of a simulation that puts the rows chosen on the clipboard.
            let words = tl!("Copy");
            if comments_ui::text_button(ui, t, words, true).clicked() {
                copied = true;
                ui.close();
            }
        });
        if copied {
            self.copy_simulation_results(&response.ctx);
        }
    }

    /// Selects as a press on the line `line` asks; a plain click also shows the shape of its row.
    fn results_press(&mut self, grid: &Grid<'_>, line: usize, press: Press) {
        let Some(&row) = grid.rows.get(line) else { return };
        let Ok(id) = u32::try_from(row) else { return };
        let lines: Vec<u32> = grid.rows.iter().filter_map(|&row| u32::try_from(row).ok()).collect();
        let selection = &mut self.ui.simulation.results.selection;
        match press {
            Press::Only => selection.only(id),
            Press::Toggle => selection.toggle(id),
            Press::Run => selection.run_to(&lines, id, false),
            Press::Context => selection.context(id),
        }
        self.ui.simulation.results.keys = true;
        if press == Press::Only {
            self.show_results_row(grid.table, row);
        }
    }

    /// Shows the page of the shape of the row `row` and selects it, or says that the shape is gone.
    pub(super) fn show_results_row(&mut self, table: &ShownTable, row: usize) {
        let Some((page, id)) = table.shapes.get(row).copied().flatten() else { return };
        if self.results_row_is_gone(table, row) {
            // i18n: A row of the results of a simulation was chosen whose shape was deleted since the run.
            self.set_notice(tl!("This shape is no longer in the drawing."));
            return;
        }
        self.show_the_shape(page, id);
        self.ui.simulation.results.followed = Some((page, id));
    }

    /// Whether the shape of the row `row` is selected on the page on view.
    pub(super) fn results_row_is_marked(&self, table: &ShownTable, row: usize) -> bool {
        let Some((page, id)) = table.shapes.get(row).copied().flatten() else { return false };
        self.ui.edit.selection_page() == Some(page) && self.ui.edit.selection().contains(&id)
    }

    /// Whether the shape of the row `row` was deleted since the run.
    pub(super) fn results_row_is_gone(&self, table: &ShownTable, row: usize) -> bool {
        let Some((page, id)) = table.shapes.get(row).copied().flatten() else { return false };
        let is_as_run = self.ui.simulation.run.as_ref().is_some_and(|run| run.revision == self.session.revision());
        !is_as_run && self.session.document().is_some_and(|doc| doc.find_shape(Owner::Page(page), id).is_none())
    }
}

fn shown_column(ui: &Ui, column: Column, sheet: &SheetColumn, is_first: bool) -> ShownColumn {
    let words = heading::heading(column, &sheet.heading);
    let least = match sheet.measure {
        _ if is_first => NAME_W,
        Measure::Words => 130.0,
        Measure::Count | Measure::Share => 90.0,
        Measure::Time | Measure::Money => 110.0,
    };
    let width = widgets::text_width(ui, &words, &theme::font(size::LABEL)) + CELL_PAD * 2.0 + ARROW_W;
    let is_number = matches!(sheet.measure, Measure::Count | Measure::Time | Measure::Money | Measure::Share);
    ShownColumn { column, words, width: width.max(least), is_number }
}

/// The text of a cell, a number at the right and words at the left, cut where the cell ends.
fn paint_words(ui: &Ui, cell: Rect, words: &str, is_number: bool, ink: Color32) {
    let painter = ui.painter_at(cell.intersect(ui.clip_rect()));
    let (at, align) = if is_number {
        (pos2(cell.right() - CELL_PAD, cell.center().y), Align2::RIGHT_CENTER)
    } else {
        (pos2(cell.left() + CELL_PAD, cell.center().y), Align2::LEFT_CENTER)
    };
    painter.text(at, align, words, theme::font(size::LABEL), ink);
}

/// A small triangle at `centre`: up for ascending, down for descending.
fn paint_arrow(painter: &egui::Painter, centre: egui::Pos2, is_descending: bool, ink: Color32) {
    let way = if is_descending { 1.0 } else { -1.0 };
    let points = [vec2(-4.0, -2.0 * way), vec2(4.0, -2.0 * way), vec2(0.0, 3.0 * way)];
    painter.add(Shape::convex_polygon(points.iter().map(|&step| centre + step).collect(), ink, Stroke::NONE));
}

/// What a click on a line asks: with Ctrl or Command the row joins or leaves, with Shift a run of rows is chosen, else the row alone.
fn press_of(ui: &Ui, response: &Response) -> Option<Press> {
    if response.secondary_clicked() {
        return Some(Press::Context);
    }
    if !response.clicked() {
        return None;
    }
    let modifiers = ui.input(|i| i.modifiers);
    Some(if modifiers.shift {
        Press::Run
    } else if modifiers.command {
        Press::Toggle
    } else {
        Press::Only
    })
}

/// How far the lines, `height` points of them in view, are scrolled so that line `line` is in view: `offset`, where it is in view already.
pub(super) fn revealed(line: usize, offset: f32, height: f32) -> f32 {
    let top = line as f32 * ROW_H;
    if top < offset {
        top
    } else if top + ROW_H > offset + height {
        (top + ROW_H - height).max(0.0)
    } else {
        offset
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/features/simulation/results/table/tests.rs"]
mod tests;
