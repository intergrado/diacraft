//! The results of a run below the drawing: what the window keeps of them while the view is on.
//!
//! The table's rows, their order and their words are made of the engine's own tables (`data.rs`, `cells.rs`, `order.rs`), so that the window, Copy and a file say the
//! same. Drawn by `summary.rs` and `table.rs`; the keyboard is `keys.rs`, Copy `copy.rs`, Export... `export.rs` and the command `command.rs`.

mod cells;
mod command;
mod content;
mod copy;
mod data;
mod export;
mod heading;
mod keys;
mod order;
mod sort;
mod summary;
mod table;

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_engine::simulation::TableName;
use egui::{Id, Rect, Vec2};

use self::data::{ResultsData, ShownTable};
use self::sort::Sort;
use crate::panes::external_data::grid::selection::Selection;

pub(super) use export::ResultsExport;

/// What the window keeps of the results below the drawing while the view is on.
#[derive(Default)]
pub(super) struct ResultsView {
    pub is_shown: bool,
    /// The table chosen; none is the elements.
    table: Option<TableName>,
    /// How each table is sorted. A table without an entry stands in the order of the process.
    sorts: BTreeMap<TableName, Sort>,
    /// The tables of the results that were shown last.
    data: Option<Arc<ResultsData>>,
    /// The rows of the table in front in the order shown, made once for its data and its sort.
    order: Option<(TableName, Arc<Vec<usize>>)>,
    /// The rows chosen in the table in front.
    selection: Selection,
    /// The shape on the page that the rows were last marked for.
    followed: Option<(u32, u32)>,
    /// The row to bring into view when the table is drawn next.
    scroll_to: Option<usize>,
    /// Whether the table has the keyboard.
    keys: bool,
    /// The id of the table as the last frame drew it.
    grid: Option<Id>,
    /// Where the panel was drawn in the last frame.
    pub(super) area: Option<Rect>,
    /// How far the lines were scrolled, and how high their view was, when they were drawn last.
    scrolled: (Vec2, f32),
    /// How far Left and Right ask the columns to be scrolled when the table is drawn next.
    across: Option<f32>,
    is_notes_open: bool,
    /// Whether the window asks before it exports a run that the drawing has moved on from.
    is_asking: bool,
}

impl ResultsView {
    /// The table in front: the one chosen, or the elements where the results have none of that name.
    fn front(&self) -> Option<&ShownTable> {
        let data = self.data.as_deref()?;
        data.table(self.table.unwrap_or(TableName::Elements)).or_else(|| data.table(TableName::Elements))
    }

    fn sort_of(&self, table: TableName) -> Option<Sort> {
        self.sorts.get(&table).copied()
    }

    /// Puts `table` in front, with no row chosen.
    fn choose(&mut self, table: TableName) {
        if self.front().map(|shown| shown.name) != Some(table) {
            self.selection = Selection::default();
            self.followed = None;
        }
        self.table = Some(table);
    }

    /// Sorts `table` as `sort` says, or puts it in the order of the process.
    fn sort(&mut self, table: TableName, sort: Option<Sort>) {
        match sort {
            Some(sort) => self.sorts.insert(table, sort),
            None => self.sorts.remove(&table),
        };
        self.order = None;
    }

    /// The rows of the table in front, as the positions of its cells in the order shown.
    fn rows(&mut self) -> Arc<Vec<usize>> {
        let Some(table) = self.front() else { return Arc::default() };
        let name = table.name;
        if let Some((of, rows)) = &self.order
            && *of == name
        {
            return Arc::clone(rows);
        }
        let rows = Arc::new(self.ordered(table));
        self.order = Some((name, Arc::clone(&rows)));
        rows
    }

    /// The positions of the rows of `table` in the order that its sort gives them.
    fn ordered(&self, table: &ShownTable) -> Vec<usize> {
        let by =
            self.sort_of(table.name).and_then(|sort| Some((table.columns.iter().position(|&column| column == sort.column)?, sort.is_descending)));
        order::order(&table.sheet.rows, by, table.pinned)
    }

    /// How many whole lines are in view, one at the least.
    fn lines_in_a_screenful(&self) -> usize {
        ((self.scrolled.1 / table::ROW_H).floor().max(1.0)) as usize
    }

    /// The table in front as `window.simulationResults` names it.
    pub(super) fn table_word(&self) -> Option<String> {
        self.front().map(|table| table.name.words().to_lowercase())
    }

    /// The column that the table in front is sorted by, as the engine names it, and whether it runs down.
    pub(super) fn sorted(&self) -> Option<(&'static str, bool)> {
        let sort = self.sort_of(self.front()?.name)?;
        Some((sort.column.words(), sort.is_descending))
    }

    /// Takes the tables of new results: the order, the rows chosen and the question are of the results before them.
    fn take(&mut self, data: ResultsData) {
        self.data = Some(Arc::new(data));
        self.order = None;
        self.selection = Selection::default();
        self.followed = None;
        self.scroll_to = None;
        self.is_asking = false;
    }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/simulation/results/seams.rs"]
mod seams;
