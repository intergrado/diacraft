//! The scale all pages of a drawing have, or that they have not the same.

use diacraft_doc::Document;

use super::scale::Scale;

/// The scale the pages of a drawing have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shared {
    /// One for all, `None` for 1 to 1.
    One(Option<Scale>),
    /// Two pages or more have not the same.
    Differs,
}

impl Shared {
    /// The scale of the pages of `doc`, by their own cells.
    pub(crate) fn of(doc: &Document) -> Shared {
        let mut scales = doc.pages.iter().map(|page| Scale::of_page(page));
        let first = scales.next().flatten();
        if scales.all(|scale| scale == first) { Shared::One(first) } else { Shared::Differs }
    }

    /// The scale that is said and used for the whole file.
    pub(crate) fn scale(self) -> Option<Scale> {
        match self {
            Shared::One(scale) => scale,
            Shared::Differs => None,
        }
    }
}

/// How many inches of the drawing `doc` an inch of the paper is in the `.odg` a save makes of it: 1 for a drawing whose pages have more than one scale, whose file is in its own lengths.
pub fn drawing_inches_per_paper_inch(doc: &Document) -> f64 {
    Shared::of(doc).scale().map_or(1.0, Scale::factor)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/paper/shared/tests.rs"]
mod tests;
