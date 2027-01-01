//! What a shape says of its connection points for the lines that go to the whole of it (`ShapeFixedCode`; `docs/commands/connectors.md`, "The point of a side").

use diacraft_doc::{ShapeRef, SheetRef};

use crate::draw::obstacle::flags_of;
use crate::draw::read::Reader;

/// `ShapeFixedCode` flag 32: routing to the shape ignores where its connection points are.
const IGNORES_POINTS: u8 = 32;

/// `ShapeFixedCode` flag 64: routing to the shape uses only sides that have connection points.
const POINTS_ONLY: u8 = 64;

/// What a shape says of its connection points for an end glued to the whole of it. An end glued to one of the points stays on that point whatever this is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum PointUse {
    /// An end stands on the points of the side that it is on, and a way past other shapes may leave from the middle of any side.
    #[default]
    Free,
    /// An end is placed as on a shape with no connection point.
    Ignored,
    /// An end stands on a point on every side that it is put on.
    Only,
}

impl PointUse {
    /// What the shape at `at` says, by the cell as the shape has it from itself, its master or its styles. A shape that holds both flags has no point to stand on.
    pub(crate) fn of(reader: &Reader<'_>, at: &ShapeRef) -> PointUse {
        PointUse::from_flags(flags_of(reader.number(&SheetRef::Shape(at.clone()), "ShapeFixedCode")))
    }

    /// What the flags `held` of a `ShapeFixedCode` say.
    const fn from_flags(held: u8) -> PointUse {
        match (held & IGNORES_POINTS != 0, held & POINTS_ONLY != 0) {
            (true, _) => PointUse::Ignored,
            (false, true) => PointUse::Only,
            (false, false) => PointUse::Free,
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/behavior/point_use/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/behavior/point_use/kani_proofs.rs"]
mod kani_proofs;
