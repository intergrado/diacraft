//! The lines of a page of the file that a save makes connectors of.

use super::super::compare::{FrameChange, PageDiff};
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::elements::own;
use crate::write::markup::scan::{Kind, ScanPage, ScanShape};

/// Makes a connector of each `draw:line` of the page that the model glued to a shape ([`Editor::make_connector`]), and gives the page **as it is with them**, by which everything else of the save is planned:
/// each such element is a connector to it. `None` for a page with none.
///
/// The copy of the page's list is as long as the list, and is counted before it is made.
pub(super) fn as_connectors(ed: &mut Editor<'_, '_>, scan: &ScanPage, diff: &PageDiff) -> Result<Option<ScanPage>, WriteError> {
    let is_made = |ord: u32| scan.shape(ord).is_some_and(|shape| shape.kind == Kind::Line);
    if !diff.shapes.iter().any(|change| change.connector && is_made(change.ord)) {
        return Ok(None);
    }
    let list = scan.shapes.len().saturating_mul(size_of::<ScanShape>());
    ed.work.hold(list as u64, "memory for the plan of a page")?;
    ed.work.charge_steps(scan.shapes.len().saturating_add(diff.shapes.len()).saturating_add(diff.glue.len()))?;
    let mut page = scan.clone();
    for change in diff.shapes.iter().filter(|change| change.connector && is_made(change.ord)) {
        let shape = super::element(scan, change.ord)?;
        let ends = match change.frame {
            FrameChange::None => own::ends(&change.sheet, &change.outer),
            _ => None,
        };
        // (The edits of the glue are sorted by their connector.)
        let first = diff.glue.partition_point(|end| end.ord < change.ord);
        let mut free = [true; 2];
        for end in diff.glue.iter().skip(first).take_while(|end| end.ord == change.ord) {
            // An end with an edit of its own is written with it.
            free[usize::from(!end.start)] = false;
        }
        ed.make_connector(shape, ends, free)?;
        if let Some(made) = (change.ord as usize).checked_sub(1).and_then(|at| page.shapes.get_mut(at)) {
            made.kind = Kind::Connector;
        }
    }
    Ok(Some(page))
}
