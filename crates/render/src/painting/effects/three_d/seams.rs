//! The seams of a solid: the edges two of its faces share.
//!
//! Two faces that meet on a pixel each cover a part of it, so what lies under the solid would show through as a thin line between them. So a face is carried a little past each edge that a
//! face painted after it shares: that face then covers all of the pixel but its own part.

use std::collections::{HashMap, HashSet};

use diacraft_color::Rgba;
use kurbo::{BezPath, ParamCurve, ParamCurveArclen, PathSeg, Point};

use crate::cells::style::FillLook;

use super::{Face, Role, Solid};

/// Two corners this near, in paper inches, are one: far below a pixel, and above what the arithmetic of a turn leaves between two faces.
const SAME: f64 = 1.0e-6;

/// How near, as a share of the length of an edge, its length is worked.
const LENGTH_WITHIN: f64 = 1.0e-2;

/// A corner, in steps of [`SAME`].
type Corner = (i64, i64);

/// For each face of `solid`, the edges it is carried past: those that a face painted after it shares, but for one that lets what is under it show. `fill` is the paint of the front face, and
/// `base` the colour of a bevel's faces. An edge that ends on the outline of the solid stops `short` of it, in paper inches, so that a pen that wide does not leave the solid.
pub(super) fn of(solid: &Solid, (fill, base): (&FillLook, Option<Rgba>), short: f64) -> Vec<BezPath> {
    if !solid.shading.opaque() {
        return Vec::new();
    }
    let hides = |role: Role| match role {
        Role::Cap(_) => solid.shows_front() && matches!(fill, FillLook::Solid(colour) if colour.a == u8::MAX),
        Role::Back(_) => solid.color.a == u8::MAX,
        Role::Wall(_) => solid.color.a == u8::MAX && !solid.shading.soft_walls(),
        Role::Band(_) => base.is_some_and(|colour| colour.a == u8::MAX),
    };
    shared_with_later(&solid.faces, hides, short)
}

/// For each of `faces`, which are painted in their order, the edges that one painted after it shares, each a path of its own. A face that does not hide what is under it (`hides`) shares none.
fn shared_with_later(faces: &[Face], hides: impl Fn(Role) -> bool, short: f64) -> Vec<BezPath> {
    let mut last: HashMap<(Corner, Corner), (usize, bool)> = HashMap::new();
    for (n, face) in faces.iter().enumerate().filter(|(_, face)| hides(face.role)) {
        for edge in face.path.segments() {
            last.entry(ends_of(&edge)).and_modify(|found| *found = (n, true)).or_insert((n, false));
        }
    }
    // The corners of the edges that one face alone has.
    let rim: HashSet<Corner> = last.iter().filter(|(_, (_, shared))| !shared).flat_map(|((a, b), _)| [*a, *b]).collect();
    let carried = |(n, face): (usize, &Face)| {
        let mut path = BezPath::new();
        for edge in face.path.segments().filter(|edge| last.get(&ends_of(edge)).is_some_and(|(later, _)| *later > n)) {
            push_edge(&mut path, edge, (rim.contains(&corner(edge.start())), rim.contains(&corner(edge.end()))), short);
        }
        path
    };
    faces.iter().enumerate().map(carried).collect()
}

/// `edge` without the first and the last `short` of it, where `rim` says so.
fn push_edge(path: &mut BezPath, edge: PathSeg, rim: (bool, bool), short: f64) {
    let length = edge.arclen(LENGTH_WITHIN * edge.start().distance(edge.end()).max(SAME));
    let share = short / length;
    let (from, to) = (if rim.0 { share } else { 0.0 }, if rim.1 { 1.0 - share } else { 1.0 });
    // An edge no longer than what is left off has nothing to carry, and one of no length has no share of it.
    if share.is_nan() || from >= to {
        return;
    }
    let edge = edge.subsegment(from..to);
    path.move_to(edge.start());
    path.push(edge.as_path_el());
}

fn ends_of(edge: &PathSeg) -> (Corner, Corner) {
    let (a, b) = (corner(edge.start()), corner(edge.end()));
    (a.min(b), a.max(b))
}

fn corner(p: Point) -> Corner {
    // The corners of a solid lie within 1e7 points of the page, and a cast holds what does not at the end of its range.
    ((p.x / SAME).round() as i64, (p.y / SAME).round() as i64)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/effects/three_d/seams/tests.rs"]
mod tests;
