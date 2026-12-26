//! The tables of one run's results as the panel shows them: their cells, the shapes their rows are about and the notes of the run.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_engine::simulation::{At, Cell, Column, NodeId, Place, Prepared, Results, SimulationSheet, Table, TableName, TimeUnit, sheet, tables};
use diacraft_i18n::{filled, tl};

use super::{cells, heading};
use crate::features::simulation::running::Running;

/// The tables of the results of one run.
#[derive(Clone)]
pub(super) struct ResultsData {
    results: Arc<Results>,
    pub tables: Vec<ShownTable>,
    pub unit: TimeUnit,
    pub currency: String,
    pub notes: Vec<ResultNote>,
}

/// One table of the results.
#[derive(Clone)]
pub(super) struct ShownTable {
    pub name: TableName,
    pub columns: Vec<Column>,
    pub sheet: SimulationSheet,
    /// The shape each row is about. A row of a process, of a resource or of the run has none.
    pub shapes: Vec<Option<(u32, u32)>>,
    /// For a row of a shape that stands in more rows than one, the name of the sub-process it goes through.
    pub through: Vec<Option<String>>,
    /// How many rows at the end stay there in every order.
    pub pinned: usize,
}

/// Something that the run went on without, or that a person should know of it.
#[derive(Clone)]
pub(super) struct ResultNote {
    pub words: String,
    pub shape: Option<(u32, u32)>,
}

impl ResultsData {
    /// The tables of a run that has ended. None while it has no results.
    pub(super) fn of(run: &Running) -> Option<ResultsData> {
        let results = Arc::clone(run.results.as_ref()?);
        let prepared = &run.prepared;
        let tables = tables(&prepared.model, &prepared.scenario, &results).iter().map(|table| shown_table(prepared, table)).collect();
        let notes = notes(prepared, &results);
        Some(ResultsData { results, tables, unit: prepared.scenario.unit, currency: prepared.currency.clone(), notes })
    }

    /// Whether these are the tables of `results`.
    pub(super) fn is_of(&self, results: &Arc<Results>) -> bool {
        Arc::ptr_eq(&self.results, results)
    }

    pub(super) fn results(&self) -> &Results {
        &self.results
    }

    pub(super) fn table(&self, name: TableName) -> Option<&ShownTable> {
        self.tables.iter().find(|table| table.name == name)
    }

    /// What the cell at `row` and `column` of `table` shows. The table of the run names the unit of a time in the item beside it, so its number stands as it is.
    pub(super) fn text(&self, table: &ShownTable, row: usize, column: usize) -> String {
        let Some(cell) = table.sheet.rows.get(row).and_then(|cells| cells.get(column)) else { return String::new() };
        let words = match cell {
            Cell::Time(time) if table.name == TableName::Run => cells::number(*time),
            Cell::Text(words) if table.name == TableName::Run => heading::run_word(words),
            cell => cells::shown(cell, self.unit),
        };
        match table.through.get(row).and_then(Option::as_deref) {
            Some(parent) if column == 0 => through_words(&words, parent),
            _ => words,
        }
    }

    /// What a screen reader says of a cell: the row's name, the column and the exact value. The first cell of a row is its name.
    pub(super) fn label(&self, table: &ShownTable, row: usize, column: usize, is_gone: bool) -> String {
        let name = self.text(table, row, 0);
        if column == 0 {
            // i18n: A screen reader says it of a row of the results of a simulation whose shape was deleted after the run. {name} is the shape's name.
            return if is_gone { tl!("{name}, no longer in the drawing").replace("{name}", &name) } else { name };
        }
        let (Some(&of), Some(cell)) = (table.columns.get(column), table.sheet.rows.get(row).and_then(|cells| cells.get(column))) else {
            return name;
        };
        let value = self.tip(table, row, column).unwrap_or_else(|| self.text(table, row, column));
        let value = match cell {
            // i18n: A screen reader says it of an empty cell of a table of results.
            Cell::None if value.is_empty() => tl!("empty").to_owned(),
            _ => value,
        };
        format!("{name}, {}, {value}", heading::words(of))
    }

    /// The tooltip of a cell that says more than its text: the exact number of a time or an amount of money, and why a utilization is empty.
    pub(super) fn tip(&self, table: &ShownTable, row: usize, column: usize) -> Option<String> {
        let cell = table.sheet.rows.get(row)?.get(column)?;
        if *cell == Cell::None && table.columns.get(column) == Some(&Column::Utilization) && row < table.sheet.rows.len().saturating_sub(table.pinned)
        {
            // i18n: Why the utilization of a person or a tool is empty in the results of a simulation: none of it is there.
            return Some(tl!("none available").to_owned());
        }
        cells::exact(cell, self.unit, &self.currency)
    }
}

fn shown_table(prepared: &Prepared, table: &Table) -> ShownTable {
    let shapes: Vec<Option<(u32, u32)>> = (0..table.rows.len()).map(|row| shape_of_row(prepared, table.name, row)).collect();
    let through = through(prepared, &shapes);
    let pinned = usize::from(table.name == TableName::Resources);
    let sheet = sheet(table, prepared.scenario.unit, &prepared.currency);
    ShownTable { name: table.name, columns: table.columns.clone(), sheet, shapes, through, pinned }
}

/// The shape of the row `row`: only the rows of the elements are about shapes, each the element of the model at its place.
fn shape_of_row(prepared: &Prepared, table: TableName, row: usize) -> Option<(u32, u32)> {
    if table != TableName::Elements {
        return None;
    }
    shape_of(prepared.place(At::Node(NodeId(u32::try_from(row).ok()?))))
}

fn shape_of(place: Option<Place>) -> Option<(u32, u32)> {
    match place {
        Some(Place::Shape { page, id }) => Some((page, id)),
        Some(Place::Resource(_)) | None => None,
    }
}

/// An element of a sub-process page that two shapes use is run once for each: its rows say through which.
fn through(prepared: &Prepared, shapes: &[Option<(u32, u32)>]) -> Vec<Option<String>> {
    let mut uses: HashMap<(u32, u32), usize> = HashMap::new();
    for &shape in shapes.iter().flatten() {
        *uses.entry(shape).or_default() += 1;
    }
    let name_of_parent = |row: usize| {
        let parent = prepared.model.nodes.get(row)?.parent?;
        Some(prepared.model.nodes.get(usize::try_from(parent.0).ok()?)?.name.clone())
    };
    let is_twice = |shape: &Option<(u32, u32)>| shape.is_some_and(|shape| uses.get(&shape).is_some_and(|&uses| uses > 1));
    shapes.iter().enumerate().map(|(row, shape)| if is_twice(shape) { name_of_parent(row) } else { None }).collect()
}

/// The name of a row of a shape that stands in more rows than one, with the sub-process it goes through.
fn through_words(name: &str, parent: &str) -> String {
    if parent.is_empty() {
        // i18n: The name of a row of the results of a simulation: an element of a sub-process that has no name.
        return tl!("{name} (in a sub-process without a name)").replace("{name}", name);
    }
    // i18n: The name of a row of the results of a simulation: an element that is run once for each sub-process shape that leads to its page. {parent} is that shape's name.
    filled(tl!("{name} (in {parent})"), &[("name", name), ("parent", parent)])
}

/// The notes of the run, then what was drawn or given and the run went on without.
fn notes(prepared: &Prepared, results: &Results) -> Vec<ResultNote> {
    let of_run = results.notes.iter().map(|note| ResultNote { words: note.words.clone(), shape: shape_of(prepared.place(note.at)) });
    let left_out = prepared.notes.iter().map(|note| ResultNote { words: note.words.clone(), shape: shape_of(Some(note.at)) });
    of_run.chain(left_out).collect()
}
