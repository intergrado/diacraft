//! The sets of an outline that are painted one after the other (item 3), from the row [`FACES_ROW`] of a shape.

use std::collections::BTreeMap;

use diacraft_color::Rgba;
use diacraft_doc::{CellAddr, FACES_ROW, RowKey, Shade, SheetRef, read_faces};
use diacraft_geom::kurbo::BezPath;

use super::SectionPaths;
use crate::cells::read::Cx;
use crate::cells::style::{FillLook, GradientSpec, Stop};

/// One set of an outline: what it fills by odd crossings, in the frame of the shape, and its shade.
pub(crate) struct PaintedSet {
    pub path: BezPath,
    pub shade: Shade,
}

impl PaintedSet {
    /// The fill `fill` of the shape as the set shows it: every colour of a gradient shaded, and the lines of a hatch but not the ground behind them. A tile keeps its colours.
    pub(crate) fn shaded(&self, fill: &FillLook) -> FillLook {
        let shaded = |colour: Rgba| {
            let [r, g, b] = self.shade.of_channels([colour.r, colour.g, colour.b]);
            Rgba { r, g, b, a: colour.a }
        };
        match fill {
            FillLook::Solid(colour) => FillLook::Solid(shaded(*colour)),
            FillLook::Gradient(spec) => {
                let stops = spec.stops.iter().map(|stop| Stop { color: shaded(stop.color), ..*stop }).collect();
                FillLook::Gradient(GradientSpec { stops, ..spec.clone() })
            }
            FillLook::Pattern { number, fore, back } => FillLook::Pattern { number: *number, fore: shaded(*fore), back: *back },
            FillLook::None | FillLook::Custom { .. } => fill.clone(),
        }
    }
}

/// The sets of the shape at `at`, whose `Geometry` sections are `sections`, in the order they are painted. None for a shape without the row, for a row of another number of sections, and where the
/// first set was given no fill since: the shape is then filled as its cells say. A section that is not shown is in no set.
pub(super) fn painted_sets(cx: &Cx<'_, '_>, at: &SheetRef, sections: &[SectionPaths]) -> Vec<PaintedSet> {
    if sections.len() < 2 {
        return Vec::new();
    }
    let row = CellAddr::in_row("User", None, RowKey::name(FACES_ROW), "Value");
    let Some(faces) = cx.text_at(at, &row).and_then(|text| read_faces(&text, sections.len())) else { return Vec::new() };
    let first = faces.iter().flatten().map(|face| face.set).min();
    let mut sets: BTreeMap<u16, PaintedSet> = BTreeMap::new();
    for (section, face) in sections.iter().zip(&faces) {
        let Some(face) = face else { continue };
        if Some(face.set) == first && section.flags.no_fill {
            return Vec::new();
        }
        if !section.flags.no_show {
            let set = sets.entry(face.set).or_insert_with(|| PaintedSet { path: BezPath::new(), shade: face.shade });
            set.path.extend(section.fill.elements().iter().copied());
        }
    }
    sets.into_values().collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/cells/geometry/faces/tests.rs"]
mod tests;
