//! What a drawing without the shapes of its pages holds in memory with the rolls that stand for them ([`held_by_a_frame`]): the first of the two reads of a file in parts gives it, and it is held while the
//! second hands the shapes over.

use std::sync::Arc;

use diacraft_doc::{Document, Page};

use super::held::held_bytes;
use super::report::held_by_a_report;
use super::weight::Weight;
use crate::read::ReadFrame;
use crate::report::ReadReport;

/// The bytes of memory that `frame` and the `report` of its read hold, each allocation once.
pub(crate) fn held_by_a_frame(frame: &ReadFrame, report: &ReadReport) -> u64 {
    let mut weight = Weight::default();
    frame.weigh(&mut weight);
    let mut markers = Page::new(0, "");
    markers.shapes = frame.rolls().iter().flat_map(|roll| roll.markers()).map(|(_, shape)| Arc::clone(shape)).collect();
    let of_markers = if markers.shapes.is_empty() {
        0
    } else {
        let mut doc = Document::empty();
        doc.pages.push(Arc::new(markers));
        held_bytes(&doc)
    };
    [held_bytes(&frame.doc), of_markers, held_by_a_report(report)].into_iter().fold(weight.bytes(), u64::saturating_add)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/figures/frame/tests.rs"]
mod tests;
