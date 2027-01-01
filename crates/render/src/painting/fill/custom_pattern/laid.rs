//! One copy of a line pattern's tile, laid on its line.

use kurbo::Affine;

use super::{Part, Tile};

/// One copy of a line pattern's tile, laid on its line.
#[derive(Clone, Debug)]
pub(crate) enum Laid {
    /// The tile as its master draws it, moved, turned and sized as a whole.
    Whole(Affine),
    /// The tile's shapes bent to the line, on paper.
    Bent(Vec<Part>),
}

impl Laid {
    /// The shapes of the copy, and what takes them to paper.
    pub(crate) fn parts<'a>(&'a self, tile: &'a Tile) -> (&'a [Part], Affine) {
        match self {
            Laid::Whole(place) => (&tile.parts, *place),
            Laid::Bent(parts) => (parts, Affine::IDENTITY),
        }
    }

    /// The pieces of path the copy draws.
    pub(crate) fn elements(&self, tile: &Tile) -> usize {
        let (parts, _) = self.parts(tile);
        parts.iter().map(|part| part.fill.elements().len().saturating_add(part.stroke.elements().len())).fold(0, usize::saturating_add)
    }
}
