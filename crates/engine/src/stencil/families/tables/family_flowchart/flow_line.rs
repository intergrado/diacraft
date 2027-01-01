//! The look, the menu and the Shape Data of a BPMN flow on a connector that is no instance of a flow master: what the Connector tool and AutoConnect draw on a BPMN page. They come from
//! the tables that the flow masters are made with (`flow_data.rs`), and the finisher of the family puts the menu in order on both.

use std::sync::Arc;

use diacraft_doc::{Cell, Shape};

use super::{Extra, hide_data, menu_cells};
use crate::stencil::dress::{Dress, decorate};
use crate::stencil::flow_data::{
    ACTIONS_SEQUENCE_FLOW, CATEGORY, DATA_SEQUENCE_FLOW, FLOW_BEGIN, FLOW_END, FLOW_MENU, FLOW_PATTERN, FLOW_ROWS, FLOW_TICKS,
};
use crate::stencil::group_master::Factor;
use crate::stencil::look::Flag;
use crate::stencil::meta::{Catalog, Units, dress_master};
use crate::stencil::put;

/// What the finisher puts on every flow.
pub(in crate::stencil) const FLOW: Extra = Extra {
    flyout: &["ConditionNone", "ConditionExpression", "ConditionDefault", "DirectionNone", "DirectionOne", "DirectionBoth"],
    begins: &["ConditionType", "Direction"],
    hidden_data: &["BpmnId", "BpmnName", "BpmnElementType"],
    hidden_data_when: FLOW_ROWS,
    invisible_when: FLOW_MENU,
    checks: FLOW_TICKS,
    ..Extra::NONE
};

static DRESS: Dress = Dress { data: &DATA_SEQUENCE_FLOW, line_pattern: Some(Flag::Formula(FLOW_PATTERN)), ..Dress::NONE };
static CATALOG: Catalog = Catalog { actions: &ACTIONS_SEQUENCE_FLOW, user: &[CATEGORY], ..Catalog::NONE };

/// Makes the connector `shape` a Sequence Flow: the category, the rows, the menu, and the line and the ends that follow the rows. It keeps its place, its route, its text format, its layer and its
/// theme. What the formulas give is still to be worked out.
pub(crate) fn dress_as_flow(shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    decorate(&DRESS, sheet, Factor::Shape);
    for (name, formula) in [("BeginArrow", FLOW_BEGIN), ("EndArrow", FLOW_END)] {
        put(&mut sheet.cells, name, Cell::with_formula(formula, None));
    }
    dress_master(&CATALOG, Units::Us, ((0.0, 0.0), false), shape);
    menu_cells(&FLOW, shape);
    hide_data(&FLOW, shape);
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_flowchart/flow_line/tests.rs"]
mod tests;
