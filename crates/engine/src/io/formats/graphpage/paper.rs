//! The paper a page has from its size on paper, in inches, and the way it is held.

use diacraft_doc::paper::kind_of_size;
use diacraft_render::print::{Orientation, PAPERS};

use crate::io::formats::drawiofile::paper::is_entry;

/// The code of the paper `width` by `height` inches is, each side within 0.01 inch, and the way the page is held: `None` for a size that is no paper a page prints on.
pub(crate) fn paper_of(width: f64, height: f64) -> (Option<u32>, Orientation) {
    // `kind_of_size` takes the papers that the table gives taller than wide. The square one, Envelope Invite, is looked up here.
    let square = || {
        let of = (width * 100.0, height * 100.0);
        PAPERS
            .iter()
            .find(|paper| paper.width >= paper.height && is_entry(of.0, of.1, (paper.width * 100.0, paper.height * 100.0)))
            .map(|paper| paper.kind)
    };
    (kind_of_size(width, height).or_else(square), Orientation::of(width, height))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/graphpage/paper/tests.rs"]
mod tests;
