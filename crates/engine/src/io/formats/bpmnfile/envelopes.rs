//! The envelopes of a page: a Message on the middle of each message flow that shows one, which is the message that the flow brings.
//!
//! An envelope is glued by its pin to the own point of its flow, as a Message that a person lets go there is. So it goes where the flow goes, and no `Connect` row tells of it.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_bpmn::model::Page;
use diacraft_doc::{Document, Shape, ShapeType};
use diacraft_sheetxml::model::SharedUnits;

use super::flow_points::FlowPoint;
use super::nodes::set_text;
use super::pools::common;
use super::rows::{self, Datum};
use crate::draw::flow_point::OWN_POINT;
use crate::draw::page_mut;
use crate::draw::pin_glue::PinGlue;
use crate::graphpage::cells::put;
use crate::graphpage::instances::{Instances, Unmade};
use crate::graphpage::{Meter, NoMemory};

const MASTER: &str = "bpmn.message";

/// What the model holds for an envelope beside its texts, with the record of its glue and the formulas of its flow's point, and how often it holds each of the texts.
const ENVELOPE_BYTES: usize = 32_768;
const TEXT_COPIES: usize = 4;

/// Whether the envelope starts the exchange: the row that the figure reads.
const INITIATING: &str = "BpmnInitiating";

/// Charges `meter` for all the envelopes of `page`, before one of them is made.
pub(super) fn charge(page: &Page, meter: &mut Meter) -> Result<(), NoMemory> {
    page.links.iter().filter_map(|link| link.envelope.as_ref()).try_for_each(|envelope| {
        let label = &envelope.label;
        let texts = [&label.id, &label.name, &label.documentation, &label.text].iter().map(|text| text.len()).fold(0, usize::saturating_add);
        meter.charge(ENVELOPE_BYTES.saturating_add(texts.saturating_mul(TEXT_COPIES)))
    })
}

/// Puts the envelopes of `page` on the page `id`, in front of all else, in the order of their flows. `points` are the own points of the flows. [`charge`] has charged for them. → their `ID`s.
pub(super) fn make(
    doc: &mut Document,
    id: u32,
    page: &Page,
    points: &HashMap<usize, FlowPoint>,
    given: &mut Instances,
    meter: &mut Meter,
) -> Result<Vec<u32>, Unmade> {
    let mut units = SharedUnits::default();
    let mut ids = Vec::new();
    for (at, link) in page.links.iter().enumerate() {
        let Some(envelope) = &link.envelope else { continue };
        let point = points.get(&at).ok_or(NoMemory)?;
        let mut shape = Shape::new(given.next_id()?);
        shape.kind = ShapeType::Shape;
        given.become_one(doc, meter, &mut shape, MASTER)?;
        let sheet = Arc::make_mut(&mut shape.sheet);
        let glue = PinGlue { target: point.flow, index: OWN_POINT, off: (0.0, 0.0) };
        for (name, cell) in glue.cells(point.at) {
            put(sheet, name, cell);
        }
        let mut data = common(&envelope.label);
        data.push((INITIATING, Datum::Truth(envelope.is_initiating)));
        rows::write(sheet, &data);
        set_text(&mut shape, &envelope.label.text, false);
        ids.push(shape.id);
        let mut shape = Arc::new(shape);
        units.share(&mut shape);
        page_mut(doc, id).ok_or(NoMemory)?.push_shape(shape);
    }
    Ok(ids)
}
