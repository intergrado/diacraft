//! The description, version and author of a page's process: three rows of the page's own Shape Data, read and written as a whole.

use diacraft_doc::{Document, SheetRef};

use crate::draw::Problem;
use crate::draw::shapedata::{self, FieldSpec, Listed};

/// The rows in the order of the table, which is the order they are made in.
const ROWS: [Row; 3] = [
    Row { name: "BpmnDocumentation", label: "Description", most: 32_768, takes_lines: true },
    Row { name: "BpmnVersion", label: "Version", most: 255, takes_lines: false },
    Row { name: "BpmnAuthor", label: "Author", most: 255, takes_lines: false },
];

/// What a page's three rows say, an empty text for a row that the page lacks or that holds no value.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ProcessProperties {
    pub(crate) description: String,
    pub(crate) version: String,
    pub(crate) author: String,
    /// Whether the page holds any of the three rows.
    pub(crate) held: bool,
}

/// The values a call gives, `None` for one that it does not name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Changes {
    pub(crate) description: Option<String>,
    pub(crate) version: Option<String>,
    pub(crate) author: Option<String>,
}

/// A row of the table: its name, its label, the most characters it takes and whether it takes line ends.
struct Row {
    name: &'static str,
    label: &'static str,
    most: usize,
    takes_lines: bool,
}

/// What the page `page` says of its process. A row is read whether it is shown or hidden.
pub(crate) fn read(doc: &Document, page: u32) -> Result<ProcessProperties, Problem> {
    let listed = shapedata::read_sheet(doc, &SheetRef::Page(page))?;
    let [description, version, author] = ROWS.map(|row| row_name(&listed, &row));
    let held = description.is_some() || version.is_some() || author.is_some();
    let [description, version, author] = [description, version, author].map(|name| value_of(&listed, name.as_deref()));
    Ok(ProcessProperties { description, version, author, held })
}

/// Writes what `changes` names, making the rows that the page lacks first, as one write. → whether anything changed. Refused, with nothing written, for a value past its limit or a line end in
/// Version or Author. A call whose values are the ones the page reads makes no row.
pub(crate) fn write(doc: &mut Document, page: u32, changes: &Changes) -> Result<bool, Problem> {
    let given = [changes.description.as_deref(), changes.version.as_deref(), changes.author.as_deref()];
    let mut values: [Option<String>; 3] = [None, None, None];
    for ((value, row), given) in values.iter_mut().zip(&ROWS).zip(given) {
        *value = given.map(|text| checked(row, text)).transpose()?;
    }
    let listed = shapedata::read_sheet(doc, &SheetRef::Page(page))?;
    let now = ROWS.map(|row| row_name(&listed, &row));
    let changed = values.iter().zip(&now).any(|(value, name)| value.as_ref().is_some_and(|value| *value != value_of(&listed, name.as_deref())));
    if !changed {
        return Ok(false);
    }
    let specs: Vec<FieldSpec> = ROWS.iter().zip(values).zip(now).filter_map(|((row, value), name)| spec_of(&listed, row, value, name)).collect();
    shapedata::page::apply(doc, page, &specs).map(|applied| applied.changed)
}

/// The names and the labels of the three rows, in the order of the table.
pub(crate) fn rows() -> [(&'static str, &'static str); 3] {
    ROWS.map(|row| (row.name, row.label))
}

/// Makes the rows that the page lacks, empty.
pub(crate) fn make_rows(doc: &mut Document, page: u32) -> Result<(), Problem> {
    let listed = shapedata::read_sheet(doc, &SheetRef::Page(page))?;
    let lacking = ROWS.iter().filter(|row| row_name(&listed, row).is_none());
    let specs: Vec<FieldSpec> = lacking.filter_map(|row| spec_of(&listed, row, None, None)).collect();
    shapedata::page::apply(doc, page, &specs).map(drop)
}

/// The name under which the page holds `row`, whose letter case a formula does not mind.
fn row_name(listed: &Listed, row: &Row) -> Option<String> {
    listed.fields.iter().find(|field| field.row.eq_ignore_ascii_case(row.name)).map(|field| field.row.clone())
}

fn value_of(listed: &Listed, name: Option<&str>) -> String {
    listed.fields.iter().find(|field| name == Some(field.row.as_str())).map(|field| field.value.clone()).unwrap_or_default()
}

/// What the call makes of one row: nothing for a row that keeps its value, a value for a row that the page holds, or a new row.
fn spec_of(listed: &Listed, row: &Row, value: Option<String>, name: Option<String>) -> Option<FieldSpec> {
    match name {
        Some(name) => {
            let value = value.filter(|value| *value != value_of(listed, Some(&name)))?;
            Some(FieldSpec { row: Some(name), value: Some(value), ..FieldSpec::default() })
        }
        None => Some(FieldSpec {
            name: Some(row.name.to_owned()),
            label: Some(row.label.to_owned()),
            value: Some(value.unwrap_or_default()),
            ..FieldSpec::default()
        }),
    }
}

/// The value as the row holds it: every line end one line feed, where the row takes line ends. Refused, in words, past the row's most characters and, for a row of one line, at a line end.
fn checked(row: &Row, text: &str) -> Result<String, Problem> {
    let text = text.replace("\r\n", "\n").replace(['\r', '\u{85}', '\u{2028}', '\u{2029}'], "\n");
    if !row.takes_lines && text.contains('\n') {
        return Err(Problem::bad(format!("{} is one line: it takes no line end", row.label)));
    }
    if text.chars().nth(row.most).is_some() {
        return Err(Problem::bad(format!("{} takes at most {} characters", row.label, row.most)));
    }
    if text.chars().any(|c| shapedata::is_hidden(c) && !(row.takes_lines && matches!(c, '\n' | '\t'))) {
        return Err(Problem::bad(format!("{} takes no control characters or invisible marks", row.label)));
    }
    Ok(text)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/process/properties/tests.rs"]
mod tests;
