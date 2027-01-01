//! Which groups a double click leaves shut: one that a person or a file made, with nothing said about a double click.
//!
//! A structure that a person writes into is none of them: a container, a list, a lane, a pool, a callout, a table, a border or a title, a shape that a data
//! graphic made a group, and every instance of a master of DiaCraft's own stencils, the shapes of BPMN, organization charts, timelines, Gantt charts and
//! calendars among them.

use diacraft_doc::{CellAddr, Document, Resolver, RowKey, Shape, ShapeRef, ShapeType, SheetRef, TableMark};

use crate::draw::data_graphic;
use crate::draw::decor;
use crate::draw::ties::{LIST_MEMBERS, MEMBERS, TARGET, Ties};
use crate::solutions::report::REPORT_ROW;
use crate::stencil::{known_master, orgchart};

/// The `User` row that says what a shape is to a structure.
const STRUCTURE_ROW: &str = "msvStructureType";

/// The `User` rows of the structures that DiaCraft makes without a master: a card of an organization chart, a report's table, a border or a title.
const MADE_ROWS: [&str; 3] = [orgchart::MARKER_ROW, REPORT_ROW, decor::MARK_ROW];

/// Whether the shape at `at` is a group that a person or a file made.
pub(super) fn is_plain_group(doc: &Document, at: &ShapeRef) -> bool {
    let Some(shape) = doc.shape(at) else { return false };
    shape.kind == ShapeType::Group && !is_of_own_stencil(doc, at) && !is_structure(doc, at, shape)
}

/// Whether the shape at `at`, or a group it is in, is an instance of a master of DiaCraft's own stencils.
fn is_of_own_stencil(doc: &Document, at: &ShapeRef) -> bool {
    (1..=at.path.len()).filter_map(|depth| at.path.get(..depth)).any(|path| {
        let master = doc.shape(&ShapeRef { owner: at.owner, path: path.to_vec() }).and_then(|shape| shape.master);
        master.and_then(|id| doc.master(id)).is_some_and(|master| known_master(master).is_some())
    })
}

/// Whether the group at `at` says, by its rows, its ties, its table or its data graphic, that it is a structure.
fn is_structure(doc: &Document, at: &ShapeRef, shape: &Shape) -> bool {
    let (resolver, sheet) = (Resolver::new(doc), SheetRef::Shape(at.clone()));
    let text = |row: &str| {
        let found = resolver.resolve(&sheet, &CellAddr::in_row("User", None, RowKey::name(row), "Value"))?;
        found.value.cell.and_then(|cell| cell.value.as_ref()).map(|value| value.text().trim().to_owned())
    };
    // A row that holds a number or nothing says that the shape is no structure.
    text(STRUCTURE_ROW).is_some_and(|kind| !kind.is_empty() && kind.parse::<f64>().is_err())
        || MADE_ROWS.into_iter().any(|row| text(row).is_some())
        || Ties::of_shape(shape).is_some_and(|ties| [MEMBERS, LIST_MEMBERS, TARGET].into_iter().any(|code| ties.has_code(code)))
        || shape.ext.get().and_then(|data| TableMark::of(&data.odf)).is_some()
        || data_graphic::is_graphic(shape)
        || data_graphic::only_members(doc, shape)
}
