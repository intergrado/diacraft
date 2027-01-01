//! What a BPMN menu row does that sets more than one row (M11). The masters are `stencil::bpmn`'s.
//! The rows a trigger set on an event writes are in `trigger_rows`, what a change of the event's type does to it in `event_type`, the trigger it keeps in `kept_trigger`, what a choice
//! writes beside its cell in `choices`, and what linked data takes with it in `linked`.

mod choices;
mod event_type;
mod kept_trigger;
mod linked;
mod read_row;
mod trigger_notes;
mod trigger_pair;
mod trigger_rows;

pub(crate) use choices::{also_written, asked_of_flow, not_of_a_task};
pub(crate) use event_type::{no_trigger, retype, retypes, trigger_back, trigger_change};
pub(crate) use kept_trigger::{Keep, choice_forgets, forget_unless_event, keep, kept};
pub(crate) use linked::{concerns, followed};
pub(crate) use trigger_notes::TriggerNotes;
pub(crate) use trigger_pair::TriggerPair;
pub(crate) use trigger_rows::{TRIGGER_ROWS, taking};

use diacraft_doc::{CellAddr, Document, Lookup, RowKey, ShapeRef, SheetRef};

use crate::draw::actions::{Handler, Literal, Local, apply};
use crate::draw::sheet::Write;
use crate::draw::{Problem, require_shape};
use crate::sheetview::Target;

/// The row that says of which type a BPMN element is: an event, an activity, a gateway and so on.
const ELEMENT_TYPE: &str = "BpmnElementType";

/// The row of the `User` section that names the figure of a BPMN element among its categories.
const CATEGORIES: &str = "msvShapeCategories";

/// Gateway Type's Exclusive Data, Exclusive Data (with Marker) and Exclusive Event: each sets the gateway's type, its exclusive type and whether its X shows, in one step.
pub(in crate::stencil) const EXCLUSIVE_DATA: Handler = Handler { key: "exclusive_data", word: "exclusive_data", run: exclusive_data };

pub(in crate::stencil) const EXCLUSIVE_DATA_MARKER: Handler =
    Handler { key: "exclusive_data_marker", word: "exclusive_data_marker", run: exclusive_data_marker };

pub(in crate::stencil) const EXCLUSIVE_EVENT: Handler = Handler { key: "exclusive_event", word: "exclusive_event", run: exclusive_event };

/// Activity Type's Task and Collapsed Sub-Process: each says in `BpmnActivityType` what the activity is, and in `BpmnIsCollapsed` what a drop of that kind says, in one step. The
/// figure and the menu follow the first row.
pub(in crate::stencil) const ACTIVITY_TASK: Handler = Handler { key: "activity_task", word: "activity_task", run: activity_task };

pub(in crate::stencil) const ACTIVITY_SUB_PROCESS: Handler =
    Handler { key: "activity_sub_process", word: "activity_sub_process", run: activity_sub_process };

/// Whether the shape at `at` has the row `row` from the master that it gets by Change Shape, whatever it held there: the row that says of which type a BPMN element is goes with the figure. A
/// shape that holds its categories itself, as a pool does, keeps them, and with them its type: the two together say what it is.
pub(crate) fn is_of_the_new_figure(doc: &Document, at: &ShapeRef, row: &RowKey) -> bool {
    let categories = CellAddr::in_row("User", None, RowKey::name(CATEGORIES), "Value");
    *row == RowKey::name(ELEMENT_TYPE) && doc.shape(at).is_some_and(|shape| !matches!(shape.sheet.lookup(&categories), Lookup::Found(_)))
}

fn activity_task(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    activity(doc, page, id, "Task", false)
}

/// Writes the two rows that make an activity a collapsed sub-process. The caller recalculates.
pub(crate) fn activity_sub_process(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    activity(doc, page, id, "Sub-Process", true)
}

/// Writes the two rows of an activity of `kind`, and for a Task the rows that hold what a Task has not, but one a `GUARD` holds.
fn activity(doc: &mut Document, page: u32, id: u32, kind: &'static str, collapsed: bool) -> Result<(), Problem> {
    let mut values = vec![(Local::Prop(choices::ACTIVITY), Literal::Text(kind)), (Local::Prop("BpmnIsCollapsed"), Literal::Bool(collapsed))];
    if kind == "Task" {
        let sheet = SheetRef::Shape(require_shape(doc, page, id)?);
        let holds = |row: &str| read_row::held(doc, &sheet, row).map(|held| held.word);
        values.extend(
            not_of_a_task(doc, &sheet, &holds).into_iter().filter(|(_, _, guarded)| !guarded).map(|(row, value, _)| (Local::Prop(row), value)),
        );
    }
    apply::set(doc, page, id, &values)
}

fn exclusive_data(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    exclusive(doc, page, id, "Data", false)
}

fn exclusive_data_marker(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    exclusive(doc, page, id, "Data", true)
}

fn exclusive_event(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    exclusive(doc, page, id, "Event", false)
}

/// Writes an exclusive gateway's three rows on the shape `id` of `page`, as the ShapeSheet window would.
fn exclusive(doc: &mut Document, page: u32, id: u32, kind: &str, marker: bool) -> Result<(), Problem> {
    let write = |row: &str, text: String| Write {
        target: Target::Shape { id, page: Some(page), master: None },
        addr: CellAddr::in_row("Property", None, RowKey::name(row), "Value"),
        text,
        force: false,
    };
    let writes = [
        write("BpmnGatewayType", "\"Exclusive\"".to_owned()),
        write("BpmnExclusiveType", format!("\"{kind}\"")),
        write("BpmnMarkerVisible", u8::from(marker).to_string()),
    ];
    crate::draw::sheet::apply(doc, &writes, true).map(|_| ())
}
