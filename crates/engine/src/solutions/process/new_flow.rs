//! The look, the rows, the menu and the accessible description of a flow on a new connector of a BPMN page. Which kind it is, `flow_gate` says.

use std::sync::Arc;

use diacraft_doc::alt_text::{DESCRIPTION_ROW, STRING_UNIT, Where, read_in, value_addr};
use diacraft_doc::{Cell, CellAddr, Document, RowKey, SheetRef, Value};

use super::graph::CONNECTING_TYPE;
use super::may_join::FlowKind;
use super::words::Word;
use crate::draw::settle::settle_cells;
use crate::draw::{Problem, require_shape_indexed, shape_mut};
use crate::stencil::dress_as_flow;

/// The row that says which way an association points.
const DIRECTION: &str = "BpmnDirection";

/// The formula of what a screen reader hears of a flow: its kind, as the row says it now.
const HEARD: &str = concat!(
    r#"IF(STRSAME(Prop.BpmnConnectingObjectType,"Message Flow"),"Message flow","#,
    r#"IF(STRSAME(Prop.BpmnConnectingObjectType,"Association"),"Association","Sequence flow"))"#
);

/// The cells whose value follows the rows of a flow: the line and its two ends, and what hides the rows that another kind has.
const LOOK: [&str; 3] = ["LinePattern", "BeginArrow", "EndArrow"];
const ROWS_OF_ONE_KIND: [&str; 2] = ["BpmnConditionType", DIRECTION];

/// What a person is told of a new flow of the kind `kind`; `None` for a sequence flow, which is what a connector is as a rule.
pub(crate) fn words_of(kind: FlowKind) -> Option<&'static str> {
    match kind {
        FlowKind::Sequence => None,
        FlowKind::Message => Some(crate::said!("Drawn as a message flow, since the two shapes are in different pools.")),
        FlowKind::Association(_) => Some(crate::said!("Drawn as an association.")),
    }
}

/// What [`HEARD`] works out to for a flow of the kind `kind`.
fn heard(kind: FlowKind) -> &'static str {
    match kind {
        FlowKind::Sequence => "Sequence flow",
        FlowKind::Message => "Message flow",
        FlowKind::Association(_) => "Association",
    }
}

/// Gives the connector `id` of the page `page` the category, the rows, the menu, the look and the description of a flow of the kind `kind`. A description it has already stands.
pub(crate) fn dress_flow(doc: &mut Document, page: u32, id: u32, kind: FlowKind) -> Result<(), Problem> {
    let at = require_shape_indexed(doc, page, id)?;
    let undescribed = read_in(doc, &SheetRef::Shape(at.clone())).description.from == Where::Nowhere;
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the new connector is not on the page"))?;
    dress_as_flow(shape);
    let sheet = Arc::make_mut(&mut shape.sheet);
    let direction = if let FlowKind::Association(direction) = kind { Some((DIRECTION, direction.word())) } else { None };
    for (row, word) in std::iter::once((CONNECTING_TYPE, kind.row_word())).chain(direction) {
        let value = Cell::constant(Value::from_text(word)).with_unit("STR");
        sheet.set_cell(&row_cell(row, "Value"), value).map_err(|why| Problem::failed(why.to_string()))?;
    }
    if undescribed {
        let value = Cell::with_formula(HEARD, Some(Value::from_text(heard(kind)))).with_unit(STRING_UNIT);
        sheet.set_cell(&value_addr(DESCRIPTION_ROW), value).map_err(|why| Problem::failed(why.to_string()))?;
    }
    let sheet = SheetRef::Shape(at);
    let follow = LOOK.iter().map(|cell| CellAddr::direct(cell)).chain(ROWS_OF_ONE_KIND.iter().map(|row| row_cell(row, "Invisible")));
    settle_cells(doc, page, follow.map(|cell| (sheet.clone(), cell)).collect())
}

fn row_cell(row: &str, cell: &str) -> CellAddr {
    CellAddr::in_row("Property", None, RowKey::name(row), cell)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/process/new_flow/tests.rs"]
mod tests;
