//! What `simulate` was asked: the drawing, what of its process to run, and where the tables go.

use clap::ArgMatches;
use diacraft_engine::shown;
use diacraft_engine::simulation::{Level, TableName};

use super::{MOST_SHOWN, flag, one, page_value, single_file};

/// The tables `--table` names, by their words in lower case.
const TABLES: [(&str, TableName); 4] =
    [("processes", TableName::Processes), ("elements", TableName::Elements), ("resources", TableName::Resources), ("run", TableName::Run)];

/// The ends of `--out`: what `simulation.export` writes by the end of the path alone.
const ENDS: [&str; 3] = ["xlsx", "csv", "tsv"];

/// What `simulate` was asked.
#[derive(Debug, PartialEq)]
pub struct SimulateArgs {
    /// The drawing to read.
    pub file: String,
    /// `--list`: print the scenarios and run none. Goes alone.
    pub list: bool,
    /// `--scenario NAME|ID`; `None` is the first that holds no results of a run.
    pub scenario: Option<String>,
    /// `--level 1|2|3`; `None` is the level of the scenario.
    pub level: Option<Level>,
    /// `--page N`: the page's number, from 1, as `export` counts it; `None` is the first page with a start event.
    pub page: Option<usize>,
    /// `--table WORD`: the table printed or written; `None` is the elements, and every table of a workbook.
    pub table: Option<TableName>,
    /// `--out PATH`: the file to write, whose name ends in `.xlsx`, `.csv` or `.tsv`; `None` prints the table.
    pub out: Option<String>,
}

impl SimulateArgs {
    /// What `sub` was given.
    pub(super) fn read(sub: &ArgMatches) -> Result<SimulateArgs, String> {
        let list = flag(sub, "list")?;
        let scenario = one(sub, "scenario")?;
        let level = one(sub, "level")?.map(|value| level_value(&value)).transpose()?;
        let page = one(sub, "page")?.map(|value| page_value(&value)).transpose()?;
        let table = one(sub, "table")?.map(|value| table_value(&value)).transpose()?;
        let out = one(sub, "out")?;
        let file = single_file(sub, "`simulate` takes one drawing: a second file was given")?;
        let file = file.ok_or_else(|| "nothing to simulate: give the drawing's file".to_owned())?;
        if list && (scenario.is_some() || level.is_some() || page.is_some() || table.is_some() || out.is_some()) {
            return Err("--list goes alone: it lists the scenarios and runs none".to_owned());
        }
        if let Some(path) = &out {
            let end = end_of(path)?;
            if table.is_some() && end == "xlsx" {
                return Err("--table is for a .csv or .tsv file: a workbook has every table".to_owned());
            }
        }
        Ok(SimulateArgs { file, list, scenario, level, page, table, out })
    }
}

fn level_value(value: &str) -> Result<Level, String> {
    match value {
        "1" => Ok(Level::Validation),
        "2" => Ok(Level::Time),
        "3" => Ok(Level::Resources),
        _ => Err("--level must be 1, 2 or 3".to_owned()),
    }
}

fn table_value(value: &str) -> Result<TableName, String> {
    let found = TABLES.iter().find(|(word, _)| word.eq_ignore_ascii_case(value.trim()));
    found.map(|(_, table)| *table).ok_or_else(|| format!("--table must be processes, elements, resources or run, not `{}`", shown(value, MOST_SHOWN)))
}

/// The end of `out`, in lower case, when it says what to write.
fn end_of(out: &str) -> Result<&'static str, String> {
    let end = std::path::Path::new(out).extension().and_then(|end| end.to_str()).unwrap_or_default();
    let found = ENDS.into_iter().find(|known| known.eq_ignore_ascii_case(end));
    found.ok_or_else(|| "--out must end in .xlsx, .csv or .tsv: that says what to write".to_owned())
}
