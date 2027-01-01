//! The sentences the Data Selector writes with counts: the line of its choose page, and what the status bar says after an import.

use serde_json::Value;

use diacraft_i18n::{filled, reason, tl, tn};

use crate::features::data::file as data_file;
use crate::window::sentence::ended;

/// The line of the choose page: how much of the columns and of the rows is imported. Each part counts by its whole.
pub(super) fn imported_words(columns_kept: usize, columns: usize, rows_kept: usize, rows: usize) -> String {
    let counted = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
    let columns_said = tn!(counted(columns), "{kept} of {n} column", "{kept} of {n} columns").replace("{kept}", &columns_kept.to_string());
    let rows_said = tn!(counted(rows), "{kept} of {n} row", "{kept} of {n} rows").replace("{kept}", &rows_kept.to_string());
    filled(tl!("{columns} and {rows} are imported."), &[("columns", &columns_said), ("rows", &rows_said)])
}

/// What the status bar says after an import: how many rows came, and the notes of the engine, each as a sentence.
pub(crate) fn said_of_import(answer: &Value, path: &str) -> String {
    let rows = answer["sets"][0]["rows"].as_u64().unwrap_or(0);
    let mut said = tn!(rows, "Imported {n} row from {file}.", "Imported {n} rows from {file}.").replace("{file}", &data_file::name_of(path));
    for note in answer["notes"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        said.push(' ');
        said.push_str(&ended(reason(note).into_owned()));
    }
    said
}
