//! The arcs that the rows of one section draw, for Trim: a piece that is one arc is a shape with a begin and an end, as the Arc tool makes it.
//!
//! The paths are cut as cubic Beziers, which do not say what they were drawn from. So [`Arcs`] notes, for each segment a section draws, the row that drew
//! it, and each piece is held against the arcs of the rows of its own segments alone: the work does not grow with the rows of the section times the
//! pieces.

use diacraft_geom::{Bound, DrawStep, GeomRow, build_row_draws};
use kurbo::{Affine, Point, Size};

use super::budget::Budget;
use super::carry::{CRow, carry};
use super::conic::{Conic, conics_of};

/// A part of a segment, as a share of it, that is next to nothing: a cut at its joint.
const HAIR: f64 = 1.0e-9;

/// The most arcs one piece is held against: its own, and one at each end that it holds a sliver of.
const CANDIDATES: usize = 3;

/// The arcs of one section, and for each segment the section draws, in the order drawn, the arc of the row that drew it.
pub(super) struct Arcs {
    conics: Vec<Conic>,
    drawn_by: Vec<Option<usize>>,
}

impl Arcs {
    /// The arcs of the section of `rows`, the rows of a shape of `size`, carried by `map` into the frame of the paths.
    pub(super) fn of(rows: &[GeomRow], size: (f64, f64), map: Affine) -> Arcs {
        let mut arcs = Arcs { conics: Vec::new(), drawn_by: Vec::new() };
        let is_arc = |row: &GeomRow| {
            matches!(row, GeomRow::ArcTo { .. } | GeomRow::EllipticalArcTo { .. } | GeomRow::RelEllipticalArcTo { .. } | GeomRow::Ellipse { .. })
        };
        if !rows.iter().any(is_arc) {
            return arcs;
        }
        // The steps that made the section's path, row by row. The path was built within a command's limits, so these are too.
        let limits = Budget::new();
        let bound = Bound { curve_work: limits.work, path_elements: limits.elements };
        let Ok(draws) = build_row_draws(rows, Size::new(size.0, size.1), bound) else { return arcs };
        let mut pen: Option<Point> = None;
        for draw in &draws.rows {
            let own = rows.get(draw.first..=draw.first).map_or_else(Vec::new, |row| carry(row, size, map));
            let path: Vec<CRow> = pen.map(|p| CRow::Move(map * p)).into_iter().chain(own).collect();
            let before = arcs.conics.len();
            arcs.conics.extend(conics_of(&path));
            let arc = (arcs.conics.len() > before).then_some(before);
            for step in &draw.steps {
                match *step {
                    DrawStep::Jump(p) => pen = Some(p),
                    DrawStep::Line(p) | DrawStep::Quad(_, p) | DrawStep::Cubic(_, _, p) => {
                        pen = Some(p);
                        arcs.drawn_by.push(arc);
                    }
                }
            }
        }
        arcs
    }

    /// The arcs that drew the segments under the stretch from `from` to `to` of the path whose first segment is the section's `first`: those a piece
    /// that is one arc can be. None when there are more than [`CANDIDATES`], which no such piece has.
    pub(super) fn under(&self, first: usize, from: f64, to: f64) -> Vec<Conic> {
        let mut found: Vec<usize> = Vec::new();
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a place is from 0 to the count of the segments, which a vector holds"
        )]
        let mut segment = first.saturating_add(from.floor() as usize);
        let mut place = from.floor();
        while place < to {
            if to.min(place + 1.0) - from.max(place) > HAIR
                && let Some(Some(arc)) = self.drawn_by.get(segment)
                && !found.contains(arc)
            {
                if found.len() == CANDIDATES {
                    return Vec::new();
                }
                found.push(*arc);
            }
            segment = segment.saturating_add(1);
            place += 1.0;
        }
        found.iter().filter_map(|arc| self.conics.get(*arc).copied()).collect()
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/shapeops/arcs/tests.rs"]
mod tests;
