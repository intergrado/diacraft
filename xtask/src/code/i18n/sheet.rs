//! `cargo xtask i18n sheet <code> <FILE>`: the rows of the list that a language's catalog lacks, as a sheet to translate.

use std::path::Path;

use super::catalog::Catalog;
use super::extract::{Rows, escape};
use super::{LIST, language};

/// Writes to `out` the sheet of the rows that the catalog of `code` lacks.
pub fn run(root: &Path, code: &str, out: &Path) -> Result<(), String> {
    language::known(root, code)?;
    let rows = super::listed(root)?;
    let catalog = Catalog::read(root, code)?;
    let lacking: Vec<String> = lines(&rows, &catalog);
    let text = format!("{}{}", head(code), lacking.concat());
    std::fs::write(out, text).map_err(|e| format!("{}: {e}", out.display()))?;
    println!("i18n sheet: {code} lacks {} of {} rows; written to {}", lacking.len(), rows.len(), out.display());
    Ok(())
}

/// One line for each row of the list that the `catalog` has not: its number in the list, context, English text, note and files.
fn lines(rows: &Rows, catalog: &Catalog) -> Vec<String> {
    rows.iter()
        .enumerate()
        .filter(|(_, (key, _))| !catalog.rows.contains_key(*key))
        .map(|(at, ((context, english), row))| {
            let notes = row.notes.iter().map(String::as_str).collect::<Vec<_>>().join(" ");
            let places = row.places.iter().map(String::as_str).collect::<Vec<_>>().join(" ");
            format!("{}\t{}\t{}\t{}\t{places}\n", at.saturating_add(1), escape(context), escape(english), escape(&notes))
        })
        .collect()
}

/// The comment lines that say how to answer.
fn head(code: &str) -> String {
    let forms = diacraft_i18n::plural_forms(code);
    let plural = if forms == 1 { "form" } else { "forms" };
    format!(
        "# The work sheet of `{code}`: the rows of {LIST} that its catalog lacks.\n\
         # A line is: number, context, English text, note, files, separated by tabs.\n\
         # Answer with lines number<TAB>translation in a file of your own, and give it to `cargo xtask i18n fill {code} FILE`.\n\
         # Keep each {{name}}, the three dots and the full stop of the English text. A translation takes the escapes of a catalog: \\n, \\t and \\\\.\n\
         # A row of the context @plural or @msgplural takes {forms} {plural}, joined by |.\n\
         # A number is the row's place in the list: make the sheet again after the list changes.\n"
    )
}
