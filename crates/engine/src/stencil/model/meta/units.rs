//! The units of a page, which choose between the two sizes a master has.

use diacraft_doc::{Document, Page};

/// The units of a page, which choose between the two sizes a master has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Units {
    Us,
    Metric,
}

impl Units {
    /// The word a command answers: `us` or `metric`.
    pub fn word(self) -> &'static str {
        match self {
            Units::Us => "us",
            Units::Metric => "metric",
        }
    }

    /// The units of page `page` of `doc`. A page the drawing does not have is US.
    pub fn of_page(doc: &Document, page: u32) -> Units {
        doc.page(page).map_or(Units::Us, units_of)
    }

    /// The units of a drawing's own page, which a listing that names no page answers for: its first page that is not a background, else its first page; US with no drawing or no page.
    pub fn of_drawing(doc: Option<&Document>) -> Units {
        if doc.is_some_and(Document::is_metric) { Units::Metric } else { Units::Us }
    }
}

fn units_of(page: &Page) -> Units {
    if page.is_metric() { Units::Metric } else { Units::Us }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/model/meta/units/tests.rs"]
mod tests;
