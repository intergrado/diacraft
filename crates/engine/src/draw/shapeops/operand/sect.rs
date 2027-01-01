//! One shown `Geometry` section of an operand, in the container's coordinates.

use diacraft_geom::{Bound, GeomRow, SectionFlags, rules};
use kurbo::{Affine, BezPath, Size};

use super::{has_open_run, path_is_finite, too_much};
use crate::draw::Problem;
use crate::draw::shapeops::{Budget, ops};

/// One shown `Geometry` section of an operand, in the container's coordinates.
#[derive(Debug)]
pub(in crate::draw::shapeops) struct Sect {
    pub ix: Option<u32>,
    pub flags: SectionFlags,
    pub no_snap: bool,
    pub no_quick_drag: bool,
    /// The rows as numbers, in the shape's own frame: kept for Combine, which carries them, and for Trim, which finds its arcs in them; empty for
    /// the others.
    pub rows: Vec<GeomRow>,
    /// How many rows the section holds, kept or not: what Fit Curve compares a fit's rows with.
    pub row_count: usize,
    /// The path as drawn, with a gap at each move.
    pub stroke: BezPath,
    /// The ring that is filled: every move a straight edge, closed once.
    pub fill: BezPath,
    /// Whether the ring may cover an area (`ops::may_cover_area`): a line there and back, a point and a run along one line cover none.
    pub covers: bool,
    /// Whether some run of the path does not come back to where it started.
    pub open: bool,
}

impl Sect {
    /// The section `ix` that draws `stroke` and `fill`, with no rows kept and nothing that stops a snap.
    pub(in crate::draw::shapeops) fn of(ix: Option<u32>, flags: SectionFlags, (stroke, fill): (BezPath, BezPath)) -> Sect {
        Sect {
            ix,
            flags,
            no_snap: false,
            no_quick_drag: false,
            row_count: 0,
            rows: Vec::new(),
            covers: ops::may_cover_area(&fill),
            open: has_open_run(&stroke),
            stroke,
            fill,
        }
    }

    /// Whether the section has a fill area: it takes the fill (`NoFill` 0) and its ring may cover an area. An open path along one line with `NoFill` 0 takes the fill and has
    /// none, so it is an open section, which Subtract keeps.
    pub(in crate::draw::shapeops) fn takes_fill(&self) -> bool {
        !self.flags.no_fill && self.covers
    }
}

/// What the `rows` of a section of shape `id`, `size` large, draw: the path with a gap at each move and the ring that is filled, carried by `map` to the
/// container and charged to `budget`.
pub(in crate::draw::shapeops) fn drawn(
    id: u32,
    rows: &[GeomRow],
    size: (f64, f64),
    map: Affine,
    budget: &mut Budget,
) -> Result<(BezPath, BezPath), Problem> {
    let bound = Bound { curve_work: budget.work, path_elements: budget.elements };
    let built = diacraft_geom::build_paths_bounded(rows, Size::new(size.0, size.1), rules::FILL_RUN_JOIN, bound)
        .map_err(|e| too_much(id, &format!(crate::said!("a section cannot be built ({e})"), e = e)))?;
    budget.work = budget.work.saturating_sub(built.curve_work);
    let (mut stroke, mut fill) = (built.stroke, built.fill);
    budget.elements = budget.elements.saturating_sub(stroke.elements().len().saturating_add(fill.elements().len()));
    stroke.apply_affine(map);
    fill.apply_affine(map);
    if !(path_is_finite(&stroke) && path_is_finite(&fill)) {
        return Err(Problem::failed(format!("shape {id} has geometry with a number that is not finite")));
    }
    Ok((stroke, fill))
}
