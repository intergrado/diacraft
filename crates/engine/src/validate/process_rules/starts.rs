//! Start events with no trigger that stand beside each other in one process.

use std::collections::HashMap;

use diacraft_bpmn::model::{Position, Trigger};
use diacraft_doc::Page;

use super::Compared;
use super::page_read::{Process, process_of};
use super::reads::{ProcessReads, Stop};
use crate::solutions::process::graph::{Element, ElementKind};

/// The start events with no trigger of each process that holds two or more of them itself. One in a sub-process counts for that one alone.
pub(super) fn several(reads: &mut ProcessReads<'_>, page: &Page) -> Result<Compared, Stop> {
    let read = reads.page(page)?;
    reads.charge(read.graph.elements.len())?;
    let mut starts: HashMap<Process, Vec<u32>> = HashMap::new();
    let mut looked_at = 0_usize;
    for (_, element) in read.elements().filter(|(_, element)| is_plain_start(element)) {
        looked_at = looked_at.saturating_add(1);
        starts.entry(process_of(element)).or_default().push(element.shape);
    }
    let several = starts.into_values().filter(|starts| starts.len() > 1).flatten();
    Ok(read.compared(several, looked_at))
}

/// Whether it is a start event that says it has no trigger. One whose rows hold a word that is no kind is told as one too, and says nothing.
fn is_plain_start(element: &Element) -> bool {
    let odd = element.odd_kinds;
    matches!(element.kind, ElementKind::Event { position: Position::Start | Position::StartNonInterrupting, trigger: Trigger::None })
        && !odd.position
        && !odd.trigger
}
