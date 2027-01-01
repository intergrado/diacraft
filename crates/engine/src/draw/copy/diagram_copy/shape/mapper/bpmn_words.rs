//! What a `.drawio` save says of the kind of a BPMN shape: the words of its style, from the rows of
//! Shape Data as they are now.

use std::collections::HashSet;

use diacraft_doc::{CellAddr, Origin, RowKey, SectionKey, Shape, ShapeRef, SheetRef};
use diacraft_mxfile::library::bpmn_words::{self, Element, Field};
use diacraft_mxfile::library::{self, Row};

use super::{drawn_as_master, stand_in, user_text};
use crate::draw::read::Reader;
use crate::solutions::process::drawio_rows::{RowValue, row_of, writes};

/// The rows that hold the kind of a BPMN shape, and `BpmnInstantiate`, which goes with the task type.
const KIND_ROWS: [&str; 22] = [
    "BpmnEventType",
    "BpmnTriggerOrResult",
    "BpmnTriggerOrResult_Start",
    "BpmnTriggerOrResult_Intermediate",
    "BpmnTriggerOrResult_Start_NonInterrupting",
    "BpmnTriggerOrResult_Intermediate_NonInterrupting",
    "BpmnTriggerOrResult_End_Throwing",
    "BpmnTriggerOrResult_End",
    "BpmnTaskType",
    "BpmnInstantiate",
    "BpmnGatewayType",
    "BpmnExclusiveType",
    "BpmnMarkerVisible",
    "BpmnLoopType",
    "BpmnActivityType",
    "BpmnIsCollapsed",
    "BpmnIsATransaction",
    "BpmnBoundaryType",
    "BpmnAdHoc",
    "BpmnIsForCompensation",
    "BpmnDataRole",
    "BpmnCollection",
];

/// The style keys a save writes beside the name of a library shape drawn by `row`: those that chose the row and those the shape was read with, and for a BPMN shape what
/// its rows of Shape Data say now.
pub(super) fn words(reader: &Reader<'_>, sheet: &SheetRef, shape: &Shape, name: &str, row: &Row) -> Vec<(&'static str, String)> {
    let kept = [library::VALUES_ROW, library::ARROW_VALUES_ROW].into_iter().find_map(|row| user_text(reader, sheet, row));
    let mut written = row.written_from(kept.as_deref());
    if let Some(element) = bpmn_words::element_of(name, row.target) {
        bpmn_words::say_now(element, &mut written, kept.as_deref().unwrap_or(""), |field| held(reader, sheet, shape, field));
    }
    written
}

/// The names of the rows of the shape at `at` that are no data of its: the kind rows whose value the style says, or that hold what the master's row does. Of a BPMN shape drawn as
/// a master only.
pub(in crate::draw::copy::diagram_copy) fn said_by_style(reader: &Reader<'_>, at: &ShapeRef) -> HashSet<&'static str> {
    let sheet = SheetRef::Shape(at.clone());
    let Some(shape) = reader.resolver().shape(at) else { return HashSet::new() };
    let Some((name, _)) = stand_in(reader, &sheet) else { return HashSet::new() };
    let Some(row) = drawn_as_master(reader, &sheet, shape) else { return HashSet::new() };
    let Some(element) = bpmn_words::element_of(&name, row.target) else { return HashSet::new() };
    let said = said_rows(element, &words(reader, &sheet, shape, &name, row));
    let master = master_rows(reader, shape);
    KIND_ROWS
        .into_iter()
        .filter(|row| {
            let Some(value) = value_of(reader, &sheet, row) else { return false };
            let styled = said.iter().any(|(of, word)| of == row && same(row, &value, word));
            styled || master.iter().any(|(of, word)| of == row && same(row, &value, word))
        })
        .collect()
}

/// The rows the words of `written` say, each with its value, as [`value_of`] reads it.
fn said_rows(element: Element, written: &[(&'static str, String)]) -> Vec<(&'static str, String)> {
    let style: Vec<String> = written.iter().map(|(key, word)| format!("{key}={word}")).collect();
    let mut rows = Vec::new();
    for (field, word) in bpmn_words::said(element, &style.join(";")) {
        rows.extend(writes(field, word).into_iter().map(|(row, value)| (row, value_text(value))));
        if field == Field::Trigger {
            let typed = KIND_ROWS.into_iter().filter(|row| row.starts_with(row_of(Field::Trigger)));
            rows.extend(typed.map(|row| (row, word.to_owned())));
        }
    }
    rows
}

fn value_text(value: RowValue) -> String {
    match value {
        RowValue::Word(word) => word.to_owned(),
        RowValue::Truth(on) => u8::from(on).to_string(),
    }
}

/// Whether two values of the row `row` are the same, as [`bpmn_words::same`] holds them; a truth value is `1` or `0`.
fn same(row: &str, a: &str, b: &str) -> bool {
    let truth = |word: &str| match word.to_ascii_uppercase().as_str() {
        "TRUE" => "1".to_owned(),
        "FALSE" => "0".to_owned(),
        _ => word.to_owned(),
    };
    let field = if row == row_of(Field::TaskType) { Field::TaskType } else { Field::Trigger };
    bpmn_words::same(field, &truth(a), &truth(b))
}

/// What the kind `field` is on the shape now, and whether the shape holds the row's value itself and not its master's. `None` for a row the shape lacks, and for the task type of a
/// sub-process, whose row keeps a word that shows nothing.
fn held(reader: &Reader<'_>, sheet: &SheetRef, shape: &Shape, field: Field) -> Option<(String, bool)> {
    let value = value_of(reader, sheet, row_of(field))?;
    let flag = |on: bool| if on { "TRUE" } else { "FALSE" }.to_owned();
    let is_sub_process = || value_of(reader, sheet, row_of(Field::Collapsed)).is_some_and(|kind| kind.eq_ignore_ascii_case("Sub-Process"));
    let said = match field {
        Field::TaskType if is_sub_process() => return None,
        Field::EventBased => flag(value.eq_ignore_ascii_case("Event")),
        Field::Collapsed => flag(value.eq_ignore_ascii_case("Sub-Process")),
        Field::EventSubProcess => flag(value.eq_ignore_ascii_case("Event")),
        Field::Marker | Field::Transaction | Field::AdHoc | Field::Compensation | Field::Collection => flag(is_true(&value)),
        _ => value,
    };
    let trigger_row = |name: &str| name.starts_with(row_of(Field::Trigger));
    let own = if field == Field::Trigger { holds_value(shape, trigger_row) } else { holds_value(shape, |name| name == row_of(field)) };
    Some((said, own))
}

fn is_true(value: &str) -> bool {
    value == "1" || value.eq_ignore_ascii_case("TRUE")
}

/// The value of the Shape Data row `name` of a shape, its own or its master's; `None` for a row it lacks. A truth value reads as the cell holds it.
fn value_of(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> Option<String> {
    let addr = CellAddr::in_row("Property", None, RowKey::name(name), "Value");
    let found = reader.resolver().resolve(sheet, &addr)?;
    Some(reader.worked().text_of(sheet, &addr, &found).unwrap_or_default())
}

/// The value the master's shape holds in each of the rows of [`KIND_ROWS`] it has.
fn master_rows(reader: &Reader<'_>, shape: &Shape) -> Vec<(&'static str, String)> {
    let Some(master) = shape.master.and_then(|id| reader.doc().master(id)) else { return Vec::new() };
    let Some(first) = master.shapes.iter().find(|held| !held.del) else { return Vec::new() };
    let Some(section) = first.sheet.section(&SectionKey::new("Property", None)) else { return Vec::new() };
    KIND_ROWS
        .into_iter()
        .filter_map(|name| {
            let row = section.rows.iter().find(|row| !row.del && row.name.as_deref() == Some(name))?;
            let value = row.cells.get("Value")?.value.as_ref()?;
            Some((name, value.text().to_owned()))
        })
        .collect()
}

/// Whether the shape's own sheet holds a value in a Shape Data row that `named` picks: its `Value` cell is not the master's.
fn holds_value(shape: &Shape, named: impl Fn(&str) -> bool) -> bool {
    let rows = shape.sheet.section(&SectionKey::new("Property", None)).into_iter().flat_map(|section| section.rows.iter());
    rows.filter(|row| !row.del && row.name.as_deref().is_some_and(&named))
        .any(|row| row.cells.get("Value").is_some_and(|value| value.origin() == Origin::Local))
}
