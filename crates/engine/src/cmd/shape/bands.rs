//! What follows a size given to shapes: the containers that hold them are fitted, a flowchart whose lanes or phases are among them is laid out again, and the page grows.

use diacraft_doc::Document;

use crate::cmd::swimlane::grow_for_structure;
use crate::draw::container::swimlane::bands_among;
use crate::draw::{self, Problem};

/// What followed a size given to shapes.
pub(super) struct Followed {
    /// The containers on a locked layer that were passed over.
    pub(super) passed: Vec<u32>,
    /// Whether a lane or a phase was sized.
    pub(super) band: bool,
    /// Whether anything is left of the change: a phase that its flowchart put back as it was changed nothing.
    pub(super) changed: bool,
}

/// After a resize of the shapes `ids`, all of which `before` holds with the size they had.
pub(super) fn resized(doc: &mut Document, before: &Document, page: u32, ids: &[u32]) -> Result<Followed, Problem> {
    let bands = bands_among(doc, page, ids)?;
    if bands.is_empty() {
        draw::fit_page(doc, page, ids)?;
        // The containers that hold the shapes are fitted, and the shapes on the edges of a container that was resized go to them.
        let passed = draw::container::changed(doc, before, page, ids)?.locked;
        return Ok(Followed { passed, band: false, changed: true });
    }
    laid_out(doc, before, page, (ids, &bands), ids)
}

/// After a size typed for the shapes `ids` (Size & Position), which fits no container: the lanes and the phases among them are laid out as after a resize.
pub(super) fn sized(doc: &mut Document, before: &Document, page: u32, ids: &[u32]) -> Result<Followed, Problem> {
    let bands = bands_among(doc, page, ids)?;
    if bands.is_empty() {
        draw::fit_page(doc, page, ids)?;
        return Ok(Followed { passed: Vec::new(), band: false, changed: true });
    }
    laid_out(doc, before, page, (ids, &bands), &bands)
}

/// Lays out the flowcharts of the lanes and phases `bands` among `ids` with the containers of `fitted`, and only then grows the page, for each whole flowchart: the boxes of `before` are measured
/// against the ones now, and a page that grows to the left moves them all.
fn laid_out(doc: &mut Document, before: &Document, page: u32, (ids, bands): (&[u32], &[u32]), fitted: &[u32]) -> Result<Followed, Problem> {
    let passed = draw::container::changed(doc, before, page, fitted)?.locked;
    if ids.iter().all(|id| bands.contains(id)) && draw::container::stays(doc, before, page, bands)? {
        return Ok(Followed { passed, band: true, changed: false });
    }
    grow_for_structure(doc, page, ids)?;
    Ok(Followed { passed, band: true, changed: true })
}
