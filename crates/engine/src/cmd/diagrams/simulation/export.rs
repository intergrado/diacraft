//! `simulation.export`: the tables of a run written as a workbook or as delimited text.
//!
//! The run is `simulation.run`'s with the same values, so the numbers are the same. Nothing is written to the drawing, and the file is written whole or not at all.

use std::path::Path;

use diacraft_data::Separator;
use diacraft_sim::{TableName, tables};
use serde_json::{Value, json};

use super::run::{self, Ran};
use crate::Session;
use crate::cmd::file::is_the_open_drawing;
use crate::cmd::{optional_text, required_text};
use crate::error::{EngineError, Result, bad, failed, shown};
use crate::file::{save_target, write_target};
use crate::report::MAX_EXPORT_BYTES;
use crate::solutions::process::simulation::export::{Made, delimited, workbook};
use crate::solutions::process::simulation::{SimulationSheet, answer, sheet};

const ID: &str = "simulation.export";

/// The forms a file takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    Xlsx,
    Csv,
    Tsv,
}

/// A file made of a run, and the rows of each table in it.
struct Written {
    file: Made,
    tables: Vec<(TableName, usize)>,
}

impl Form {
    fn word(self) -> &'static str {
        match self {
            Self::Xlsx => "xlsx",
            Self::Csv => "csv",
            Self::Tsv => "tsv",
        }
    }

    /// The form that `word` names, in any letter case.
    fn from_word(word: &str) -> Option<Self> {
        [Self::Xlsx, Self::Csv, Self::Tsv].into_iter().find(|form| form.word().eq_ignore_ascii_case(word))
    }
}

pub(super) fn export(s: &mut Session, p: &Value) -> Result<Value> {
    if s.in_group() {
        return Err(failed(ID, format!("`{ID}` cannot run inside a batch or other undo group")));
    }
    let text = required_text(p, "path", ID)?;
    let path = Path::new(text);
    let format = format_of(p)?;
    let form = form_of(path, format)?;
    let asked = table_of(p, form)?;
    // The file that would be written is judged before the run: a link is refused unless it leads to the drawing's own file, and the drawing is never written.
    let target = save_target(path, s.path().or(s.drawing_path())).map_err(|e| failed(ID, format!("the results could not be saved: {e}")))?;
    if is_the_open_drawing(&target, &[s.path(), s.drawing_path()]) {
        return Err(failed(ID, "the results could not be saved: that is the drawing's own file, which an export never writes"));
    }
    // The file a link led to is judged as the path was.
    form_of(&target, format)?;
    let ran = run::ran(s, p, ID)?;
    let made = make(&ran, form, asked)?;
    write_target(&target, &made.file.bytes).map_err(|e| failed(ID, format!("the results could not be saved: {e}")))?;
    let mut notes = answer::notes(&ran.prepared, &ran.results.notes);
    notes.extend(file_notes(&made.file));
    let tables: Vec<Value> = made.tables.iter().map(|(name, rows)| json!({ "name": name.words(), "rows": rows })).collect();
    Ok(json!({
        "path": text,
        "format": form.word(),
        "tables": tables,
        "bytes": made.file.bytes.len(),
        "ended": answer::ended_word(ran.ended),
        "notes": notes,
    }))
}

/// The form that `format` names, when it is given.
fn format_of(p: &Value) -> Result<Option<Form>> {
    let Some(word) = optional_text(p, "format", ID)? else { return Ok(None) };
    Form::from_word(word).map(Some).ok_or_else(|| bad(ID, format!("there is no format `{}`; it is xlsx, csv or tsv", shown(word))))
}

/// The form of the file at `path`: what its end says, which `format` may not contradict. A `.txt` file is delimited text, of the kind `format` says.
/// Any other end is refused whatever `format` says, so that no call writes over a file of another type.
fn form_of(path: &Path, format: Option<Form>) -> Result<Form> {
    let end = path.extension().and_then(|end| end.to_str()).unwrap_or_default();
    match (Form::from_word(end), format) {
        (Some(of_end), None) => Ok(of_end),
        (Some(of_end), Some(format)) if of_end == format => Ok(format),
        (Some(of_end), Some(format)) => Err(bad(ID, format!("`format` {} does not go with a `path` that ends in .{}", format.word(), of_end.word()))),
        (None, Some(format)) if format != Form::Xlsx && end.eq_ignore_ascii_case("txt") => Ok(format),
        (None, _) => Err(bad(ID, "`path` must end in .xlsx, .csv or .tsv, or in .txt with `format` csv or tsv")),
    }
}

/// The one table of delimited text. A workbook has every table, so it takes no `table`.
fn table_of(p: &Value, form: Form) -> Result<TableName> {
    let Some(word) = optional_text(p, "table", ID)? else { return Ok(TableName::Elements) };
    if form == Form::Xlsx {
        return Err(bad(ID, "`table` goes with csv or tsv: a workbook has every table"));
    }
    match word {
        "processes" => Ok(TableName::Processes),
        "elements" => Ok(TableName::Elements),
        "resources" => Ok(TableName::Resources),
        "run" => Ok(TableName::Run),
        _ => Err(bad(ID, "`table` must be processes, elements, resources or run")),
    }
}

/// The file of the run in the form `form`.
fn make(ran: &Ran, form: Form, asked: TableName) -> Result<Written> {
    let Ran { prepared, results, .. } = ran;
    let unit = prepared.scenario.unit;
    let made = tables(&prepared.model, &prepared.scenario, results);
    let sheets: Vec<SimulationSheet> = made.iter().map(|table| sheet(table, unit, &prepared.currency)).collect();
    let counted = |sheet: &SimulationSheet| (sheet.name, sheet.rows.len());
    let (file, tables) = match form {
        Form::Xlsx => (workbook(&sheets, MAX_EXPORT_BYTES), sheets.iter().map(counted).collect()),
        Form::Csv | Form::Tsv => {
            let one = sheets.iter().find(|sheet| sheet.name == asked).ok_or_else(|| no_table(asked))?;
            let separator = if form == Form::Tsv { Separator::Tab } else { Separator::Comma };
            (delimited(one, separator, MAX_EXPORT_BYTES), vec![counted(one)])
        }
    };
    Ok(Written { file: file.map_err(|problem| problem.into_engine(ID))?, tables })
}

/// Why there is no file of a table that the run has not.
fn no_table(asked: TableName) -> EngineError {
    let name = asked.words().to_lowercase();
    failed(ID, format!("the run has no table of {name}, so no file was written: a table with no row is left out, and resources have one at level 3"))
}

/// What a person should know of the texts in the file.
fn file_notes(made: &Made) -> Vec<Value> {
    let mut notes = Vec::new();
    if made.guarded_texts > 0 {
        let n = made.guarded_texts;
        let words = crate::counted!(
            n,
            "{n} text that a spreadsheet would run as a formula got a quote before it, so the file shows it as text.",
            "{n} texts that a spreadsheet would run as a formula got a quote before them, so the file shows them as text."
        );
        notes.push(answer::of_file("guarded_text", &words));
    }
    if made.cut_texts > 0 {
        let n = made.cut_texts;
        let most = diacraft_data::MAX_FIELD_CHARS;
        let words = crate::counted!(
            n,
            "{n} text was longer than {most} characters, the most a spreadsheet's cell holds, and was cut.",
            "{n} texts were longer than {most} characters, the most a spreadsheet's cell holds, and were cut.",
            most = &most
        );
        notes.push(answer::of_file("cut_text", &words));
    }
    notes
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/cmd/diagrams/simulation/export/tests.rs"]
mod tests;
