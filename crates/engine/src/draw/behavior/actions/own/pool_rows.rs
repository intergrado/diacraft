//! The menu rows that a part of a BPMN pool has by its role. A pool is a structure made in code, whose parts have no
//! master to declare a row, and a pool of a file may have another program's masters.

use diacraft_doc::Document;

use super::{Behaviour, Dialog, Local, RowBehaviour};
use crate::draw::container::swimlane_pool::{PoolPart, part_of};
use crate::stencil::swimlane::{FRAME_ITEM, LANE_ITEM, MULTI_INSTANCE};

/// A lane: Multi-Instance turns its Shape Data row over.
static LANE: [RowBehaviour; 1] = [RowBehaviour { row: LANE_ITEM, behaviour: Behaviour::Toggle { cell: Local::Prop(MULTI_INSTANCE) }, formula: None }];

/// The frame: BPMN Attributes opens the Shape Data of the pool, the rows that the Shape Data window shows of it, in that order.
static FRAME: [RowBehaviour; 1] = [RowBehaviour { row: FRAME_ITEM, behaviour: Behaviour::Open(Dialog::ShapeData(&FRAME_DATA)), formula: None }];
static FRAME_DATA: [&str; 6] = ["BpmnElementType", "BpmnCategories", "BpmnDocumentation", "BpmnProcessRef", "BpmnParticipantRef", "BPMNMainPool"];

/// The rows of the shape `id` of `page`: none for a shape that is no lane and no frame of a pool.
pub(super) fn rows_of(doc: &Document, page: u32, id: u32) -> &'static [RowBehaviour] {
    match part_of(doc, page, id) {
        Some(PoolPart::Lane) => &LANE,
        Some(PoolPart::Frame) => &FRAME,
        None => &[],
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/behavior/actions/own/pool_rows/tests.rs"]
mod tests;
