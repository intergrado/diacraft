//! The path of a one-dimensional shape on its page, as the steps its sections draw: what a connector's corners are read from, for a draw.io file and for every other file that writes
//! them.

use diacraft_doc::SheetRef;
use diacraft_geom::kurbo::{BezPath, PathEl, Point, Size};
use diacraft_geom::{Bound, GeomRow, rules};

use super::outline::Section;
use super::shape::Node;
use crate::draw::draws_only_jumps;
use crate::draw::read::Reader;
use crate::draw::route::P;

/// How near, drawing units, the start of a section is to the end of the one before it where the two draw one line.
pub(super) const JOINED: f64 = 1e-6;

/// Whether every row of `sections` draws a straight piece: the two sides of a line jump of a route DiaCraft keeps (`routed`) are one leg.
pub(super) fn is_straight(sections: &[Section], routed: bool) -> bool {
    sections.iter().flat_map(|section| &section.rows).all(|row| match row {
        GeomRow::MoveTo { .. } | GeomRow::LineTo { .. } | GeomRow::RelMoveTo { .. } | GeomRow::RelLineTo { .. } | GeomRow::PolylineTo { .. } => true,
        GeomRow::ArcTo { .. } => routed,
        _ => false,
    })
}

/// The first section of `sections` that has a line, what has none is not what the connector shows; the first of all when none has one.
pub(super) fn first_lined(sections: &[Section]) -> usize {
    sections.iter().position(|section| !section.no_line).unwrap_or(0)
}

/// The points on the page, in drawing units, of a route with line jumps, without the jumps: the vertices the route passes through. `None` for a section that has no jump, and for one
/// that is no route of the kind.
pub(super) fn jumpless(reader: &Reader<'_>, node: &Node, sheet: &SheetRef, section: &Section) -> Option<Vec<P>> {
    let arcs = section.rows.iter().any(|row| matches!(row, GeomRow::ArcTo { .. }));
    // A jump drawn as a gap or a square is a `MoveTo` past the first row or a `PolylineTo`.
    let others = section.rows.iter().skip(1).any(|row| matches!(row, GeomRow::MoveTo { .. } | GeomRow::PolylineTo { .. }));
    if !(arcs || others && draws_only_jumps(reader, sheet, section.ix)) || !node.left_out.is_empty() {
        return None;
    }
    let pose = reader.pose(sheet);
    let route = crate::draw::hand::route_of_section(reader, sheet, &pose, section.ix)?;
    Some(route.into_iter().map(|p| node.parent_to_page(reader, p)).collect())
}

/// The steps, in the shape's frame, of the section `first` and of every lined section after it that goes on where the one before it ends; and whether some of them could not be built
/// within a bound of `most` points.
pub(super) fn joined_run(sections: &[Section], first: usize, size: Size, most: usize) -> (Vec<PathEl>, bool) {
    let Some(section) = sections.get(first) else { return (Vec::new(), false) };
    let (mut run, mut short) = built_run(&section.rows, size, most);
    let mut count = vertices(&run).count();
    let mut last = vertices(&run).last();
    for next in sections.iter().skip(first.saturating_add(1)).filter(|section| !section.no_line) {
        let (more, unbuilt) = built_run(&next.rows, size, most);
        let goes_on = last.zip(vertices(&more).next()).is_some_and(|(a, b)| (a.x - b.x).hypot(a.y - b.y) <= JOINED);
        if !goes_on || count > most {
            break;
        }
        short |= unbuilt;
        count = count.saturating_add(vertices(&more).count().saturating_sub(1));
        last = vertices(&more).last();
        run.extend(more.into_iter().skip(1));
    }
    (run, short)
}

/// The points the steps end at: a close ends at none.
pub(super) fn vertices(steps: &[PathEl]) -> impl Iterator<Item = Point> + '_ {
    steps.iter().filter_map(PathEl::end_point)
}

/// The steps that `rows` draw, and whether they could not be built within the bound.
fn built_run(rows: &[GeomRow], size: Size, most: usize) -> (Vec<PathEl>, bool) {
    let bound = Bound { path_elements: most.saturating_mul(2), ..Bound::default() };
    let built = diacraft_geom::build_paths_bounded(rows, size, rules::FILL_RUN_JOIN, bound);
    let unbuilt = built.is_err();
    let stroke: BezPath = built.map(|built| built.stroke).unwrap_or_default();
    (stroke.elements().to_vec(), unbuilt)
}
