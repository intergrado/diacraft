//! What the BPMN rows of a shape say of its sub-process page: its kind, and the Tasks that gain a page becoming collapsed sub-processes.

use diacraft_doc::{CellAddr, Document, RowKey, SectionKey, ShapeRef, SheetRef};

use super::takes::Standing;
use crate::draw::{MAX_DATA_ROWS, Problem, Reader};

/// What the name of every Shape Data row of a BPMN shape begins with.
const BPMN: &str = "Bpmn";

/// `reusable` for a Call Activity, `embedded` for every other activity, `None` for a shape that is no BPMN activity.
pub(crate) fn activity_kind(reader: &Reader<'_>, at: &ShapeRef) -> Option<&'static str> {
    let sheet = SheetRef::Shape(at.clone());
    text_of(reader, &sheet, "BpmnActivityType")?;
    let call = text_of(reader, &sheet, "BpmnBoundaryType").as_deref() == Some("Call");
    Some(if call { "reusable" } else { "embedded" })
}

/// Whether the shape is a BPMN activity: a Task, a sub-process or a Call Activity.
pub(super) fn is_activity(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    text_of(reader, &SheetRef::Shape(at.clone()), "BpmnActivityType").is_some()
}

/// Whether the shape is a BPMN event.
pub(super) fn is_event(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    text_of(reader, &SheetRef::Shape(at.clone()), "BpmnEventType").is_some()
}

/// Whether the shape is one of BPMN's: a Shape Data row of it, its own or its master's, has a name that begins with `Bpmn`. A shape with more rows than are read is none.
pub(super) fn is_bpmn(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    let rows = reader.resolver().effective_rows_within(&SheetRef::Shape(at.clone()), &SectionKey::new("Property", None), MAX_DATA_ROWS);
    matches!(rows, Some(Ok(rows)) if rows.iter().any(|row| matches!(&row.key, RowKey::Name(name) if name.starts_with(BPMN))))
}

/// Turns into collapsed sub-processes those of `shapes`, of the page `page`, that are Tasks and whose rows are not locked, and gives their ids.
pub(crate) fn turn_tasks(doc: &mut Document, page: u32, shapes: &[Standing]) -> Result<Vec<u32>, Problem> {
    let open: Vec<u32> = {
        let reader = Reader::new(doc);
        shapes.iter().filter(|shape| is_open_task(&reader, &shape.at)).map(|shape| shape.id).collect()
    };
    if open.is_empty() {
        return Ok(open);
    }
    let before = doc.clone();
    for &id in &open {
        crate::stencil::hooks::collapse_activity(doc, page, id)?;
    }
    crate::draw::settle(doc, &before, page, &open, &[])?;
    Ok(open)
}

/// The text the `Value` of a Shape Data row holds, its formula worked out; `None` when the shape has no such row.
pub(crate) fn text_of(reader: &Reader<'_>, sheet: &SheetRef, row: &str) -> Option<String> {
    let addr = value_of(row);
    let found = reader.resolver().resolve(sheet, &addr)?;
    reader.worked().text_of(sheet, &addr, &found)
}

/// The address of the `Value` cell of a Shape Data row.
fn value_of(row: &str) -> CellAddr {
    CellAddr::in_row("Property", None, RowKey::name(row), "Value")
}

/// Whether the shape is a Task that may be turned: its activity type is exactly `Task`, its Shape Data is not locked, and the two rows that are written are there and not guarded.
fn is_open_task(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    if text_of(reader, &sheet, "BpmnActivityType").as_deref() != Some("Task") || reader.number(&sheet, "LockCustProp") != 0.0 {
        return false;
    }
    ["BpmnActivityType", "BpmnIsCollapsed"]
        .into_iter()
        .all(|row| reader.resolver().resolve(&sheet, &value_of(row)).is_some_and(|found| !found.formula.cell.is_some_and(|cell| cell.is_guarded())))
}
