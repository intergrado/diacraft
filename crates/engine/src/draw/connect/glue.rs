//! Glue to the whole of a shape, a `Connect` row with `ToPart` 3: the one place where the engine puts such an end.
//!
//! The rules are in `docs/commands/connectors.md`: "Where an end on a whole shape goes", "On a slant or side by side"
//! (which go first: `slant_glue.rs`) and "The outline of a shape with no point". An end
//! is at the connection point of the shape nearest the other end, or, on a shape with none, at the nearest point of the outline it draws
//! (`nearest_spot`, the outline `slant_glue/on_outline.rs` reads); two whole ends take the nearest pair (`pair`), and a connector glued twice to one
//! shape goes round it (`loops.rs`). A place leaves by the side of the box it is nearest ([`outline_nearest`]).

mod centre;
mod loops;
mod way_out;

use std::collections::{BTreeMap, BTreeSet};

use diacraft_calc::{Budget, CellAddress, EvalCtx, Evaluator, Value as Calc};
use diacraft_doc::{CachedUnit, CellAddr, CellEdit, CellWrite, Document, FormulaSlot, OdfDoc, OdfShape, ShapeRef, SheetRef, Value, WriteOrigin};

use crate::draw::Problem;
use crate::draw::connectors::Which;
use crate::draw::inner_point;
use crate::draw::read::{ConnectionPoint, GluedPoints, Reader};
use crate::draw::reroute::MAX_CROSSING_POINT_ROWS;
use crate::draw::route::{Dir, P, distance_squared, dot, sub};
use crate::draw::scan::Located;
use crate::draw::slant_glue::{Outlines, Whole, on_point, share_place, shared_pair, slant_pair, square_box};
use crate::stencil::number_text;

/// `ToPart` of a `Connect` row that glues to the whole of a shape.
pub(crate) const WHOLE_SHAPE: u32 = 3;

/// How many connection points of a shape are looked at when an end picks the nearest.
pub(crate) const MAX_SPOTS: usize = 256;

/// Distances squared and cosines closer than this are equal when two sides of a box are compared.
const NEAR_SIDE: f64 = 1.0e-9;

/// How far an end may be from a connection point and still be at it, in drawing units: a saved value is rounded, a point is not.
pub(crate) const AT_POINT: f64 = 1.0e-4;

/// A place an end can be glued.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Spot {
    at: P,
}

/// The way a connector leaves a shape from a connection point ([`point_way`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PointWay {
    pub(crate) dir: Dir,
    /// The point faces no way and stands on the outline of its shape's box, so `dir` is the way out of the side it is on. A Z between two such ends turns near one of
    /// them ([`crate::draw::route::Turn`]).
    pub(crate) from_outline: bool,
    /// The point faces no way and stands inside its shape's box near a side, so the route leaves the box by that side ([`inner_point`]).
    pub(crate) inner: bool,
}

// ---- placing the ends calc cannot ----------------------------------------------------------------------------------------------------------

/// An end of a connector that the engine places: calc cannot work out its cells (`_WALKGLUE`: behaviour `unknown`), or it has no
/// formula at all, and its shape has changed.
#[derive(Clone, Copy, Debug)]
struct Unplaced {
    which: Which,
    target: u32,
    /// The `ToPart` of its `Connect` row: [`WHOLE_SHAPE`] or 100 plus a connection point's `IX`.
    part: u32,
}

/// The point of the segment `a` to `b` nearest `p`.
fn on_segment(a: P, b: P, p: P) -> P {
    let ab = sub(b, a);
    let length_squared = dot(ab, ab);
    if length_squared <= 0.0 || !length_squared.is_finite() {
        return a;
    }
    let t = (dot(sub(p, a), ab) / length_squared).clamp(0.0, 1.0);
    (a.0 + ab.0 * t, a.1 + ab.1 * t)
}

/// The point of the outline of shape `at` nearest `toward`, and the way out of the shape there: the normal of the side it is
/// on, pointing away from the middle of the box. At a corner, where two sides are as near, the side that faces `faces` more is taken (the larger
/// cosine of the angle between its normal and the way from the point to `faces`); the first of equals after that.
pub(crate) fn outline_nearest(reader: &Reader<'_>, at: &ShapeRef, toward: P, faces: P) -> Option<(P, P)> {
    let corners = reader.corners(at);
    if !corners.iter().all(|c| c.0.is_finite() && c.1.is_finite()) {
        return None;
    }
    let middle = ((corners[0].0 + corners[2].0) / 2.0, (corners[0].1 + corners[2].1) / 2.0);
    // The distance squared, the point, the way out and how much that way faces `toward`, for each side.
    let mut sides: Vec<(f64, P, P, f64)> = Vec::with_capacity(4);
    for i in 0..4 {
        let (a, b) = (corners[i], corners[(i + 1) % 4]);
        let q = on_segment(a, b, toward);
        let d = sub(q, toward);
        let side = sub(b, a);
        let normal = (side.1, -side.0);
        let out = if dot(normal, sub(q, middle)) >= 0.0 { normal } else { (-normal.0, -normal.1) };
        let length = out.0.hypot(out.1);
        let facing = if length > 0.0 { dot(out, sub(faces, q)) / length } else { 0.0 };
        sides.push((dot(d, d), q, out, facing));
    }
    let least = sides.iter().map(|s| s.0).fold(f64::INFINITY, f64::min);
    let mut best: Option<(P, P, f64)> = None;
    for (distance, q, out, facing) in &sides {
        if *distance <= least + NEAR_SIDE && best.is_none_or(|(_, _, f)| *facing > f + NEAR_SIDE) {
            best = Some((*q, *out, *facing));
        }
    }
    best.map(|(q, out, _)| (q, out))
}

/// The place of the outline shape `target` draws nearest `toward`: the point of the outline `outlines` reads for it, and the point of its box [`outline_nearest`] gives where
/// that is as near (a shape that draws its box there has the box's place, and a corner its choice of the side that faces `toward`), or where the shape keeps its box. `None` for a shape with no box.
fn outline_place(reader: &Reader<'_>, outlines: &mut Outlines, target: &ShapeRef, toward: P) -> Option<P> {
    let (boxed, _) = outline_nearest(reader, target, toward, toward)?;
    let Some(drawn) = outlines.edge_of(reader, target).nearest(toward) else { return Some(boxed) };
    let (box_distance, drawn_distance) = (distance_squared(boxed, toward), distance_squared(drawn, toward));
    Some(if (drawn_distance - box_distance).abs() <= NEAR_SIDE * (1.0 + box_distance) { boxed } else { drawn })
}

/// The place of the outline of `target`, which has no connection point, nearest `toward` and the way out of the shape's box there ([`outline_place`], [`outline_nearest`]): the place a connector made
/// to the whole of such a shape ends at, and the way its route leaves it. `None` for a shape with no box.
pub(crate) fn whole_place(reader: &Reader<'_>, target: &ShapeRef, toward: P) -> Option<(P, P)> {
    let place = outline_place(reader, &mut Outlines::default(), target, toward)?;
    outline_nearest(reader, target, place, toward).map(|(_, out)| (place, out))
}

/// The places of shape `target`, whose connection points are `points`, for an end whose other end is at `toward`: each connection point (the first [`MAX_SPOTS`]),
/// or, for a shape with none, the one point of its outline nearest `toward` ([`outline_place`]).
fn spots(reader: &Reader<'_>, outlines: &mut Outlines, target: &ShapeRef, points: &[ConnectionPoint], toward: P) -> Vec<Spot> {
    if points.is_empty() {
        return outline_place(reader, outlines, target, toward).map(|at| Spot { at }).into_iter().collect();
    }
    points.iter().take(MAX_SPOTS).map(|p| Spot { at: (p.x, p.y) }).collect()
}

/// The place of `target` (whose connection points are `points`) nearest `other`: the first of equals.
fn nearest_spot(reader: &Reader<'_>, outlines: &mut Outlines, target: &ShapeRef, points: &[ConnectionPoint], other: P) -> Option<P> {
    let mut best: Option<(f64, P)> = None;
    for spot in spots(reader, outlines, target, points, other) {
        let d = distance_squared(spot.at, other);
        if best.is_none_or(|(least, _)| d < least) {
            best = Some((d, spot.at));
        }
    }
    best.map(|(_, at)| at)
}

/// The places for the two ends of a connector glued to the whole of two shapes: the pair, one place of each shape, with
/// the least distance between them, the first of equals. A shape with no connection point gives the point of its outline nearest the middle of the
/// other shape's box. `first_points` and `second_points` are the connection points of each.
fn pair(
    reader: &Reader<'_>,
    outlines: &mut Outlines,
    first: (&ShapeRef, &[ConnectionPoint]),
    second: (&ShapeRef, &[ConnectionPoint]),
) -> Option<(P, P)> {
    let middle = |at: &ShapeRef| {
        let c = reader.corners(at);
        ((c[0].0 + c[2].0) / 2.0, (c[0].1 + c[2].1) / 2.0)
    };
    let a = spots(reader, outlines, first.0, first.1, middle(second.0));
    let b = spots(reader, outlines, second.0, second.1, middle(first.0));
    let mut best: Option<(f64, P, P)> = None;
    for pa in &a {
        for pb in &b {
            let d = distance_squared(pa.at, pb.at);
            if best.is_none_or(|(least, _, _)| d < least) {
                best = Some((d, pa.at, pb.at));
            }
        }
    }
    best.map(|(_, x, y)| (x, y))
}

/// The way a connector leaves shape `target` at the place `at` on it, its other end being at `other`: a connection point's way where `at` is
/// one ([`point_way`]), and the way out of the outline there where it is not (an end that was glued to the whole of the shape and put on its outline). `points` are the connection
/// points of `target`, read once for a call (the crossing tests and the routings of a call read them once for each shape, within a number of
/// rows, and have none for a shape past it, whose ends then leave by the outline).
pub(crate) fn exit_at_among(reader: &Reader<'_>, target: &ShapeRef, points: &[ConnectionPoint], at: P, other: P) -> Option<PointWay> {
    let point = points.iter().find(|p| (p.x - at.0).abs() < AT_POINT && (p.y - at.1).abs() < AT_POINT);
    if let Some(p) = point {
        return point_way(reader, target, p, other);
    }
    let plain = |dir| PointWay { dir, from_outline: false, inner: false };
    // Inside the box, on the outline the shape draws: along the straight leg to the other end.
    if let Some(way) = inner_point::along_leg(&reader.corners(target), at, other) {
        return Some(plain(way));
    }
    // On the outline: the side `at` is on, and at a corner the side that faces the other end of the connector.
    let (_, out) = outline_nearest(reader, target, at, other)?;
    Dir::from_vector(out.0, out.1).map(plain)
}

/// The way a connector leaves shape `target` from its connection point `point`, its other end being at `other` (ours, after a change
/// item 5: an end that may leave any way and stands on the shape it is glued to leaves that shape's box outward, so that no route starts along its shape's own side):
///
/// * where it has a direction (`DirX`, `DirY`, turned to the page), the one of it and its opposite that is out of the shape's box, on the nearest axis, as `way_out.rs` says;
/// * for a point that faces no way (`DirX` and `DirY` 0) and stands on the outline of the shape's box (within [`AT_POINT`]), the way out of
///   the side it is on, and at a corner the side that faces `other` more ([`outline_nearest`]), as for the four points of a UML Class;
/// * for a point that faces no way and stands inside the box within a quarter of the box's extent of a side, the way out of that side, or of the nearer of two ([`inner_point::side_of`]);
/// * `None` for a point with a direction in the middle of the box, for one that faces no way and stands farther inside, and for one of a shape that has no box to leave: a connector or another
///   one-dimensional shape, or a shape whose box has no area. Such an end is a free end, which gives a way. A two-dimensional shape that draws an open path has its box.
pub(crate) fn point_way(reader: &Reader<'_>, target: &ShapeRef, point: &ConnectionPoint, other: P) -> Option<PointWay> {
    if let Some(own) = Dir::from_vector(point.dir_x, point.dir_y) {
        return way_out::of_direction(reader, target, point, own);
    }
    let (at, corners) = ((point.x, point.y), reader.corners(target));
    if way_out::has_no_box(reader, target, &corners) {
        return None;
    }
    let (on, out) = outline_nearest(reader, target, at, other)?;
    if distance_squared(on, at) > AT_POINT * AT_POINT {
        return inner_point::side_of(&corners, at, other).map(|dir| PointWay { dir, from_outline: false, inner: true });
    }
    Dir::from_vector(out.0, out.1).map(|dir| PointWay { dir, from_outline: true, inner: false })
}

/// Whether calc cannot give the end cell of `sheet` a value: its formula calls a function calc does not have, or it has none.
fn calc_cannot(ev: &mut Evaluator<'_, '_>, reader: &Reader<'_>, sheet: &SheetRef, which: Which) -> bool {
    let addr = CellAddr::direct(which.x_cell());
    let no_formula = reader
        .resolver()
        .resolve(sheet, &addr)
        .is_some_and(|found| found.formula.cell.is_none_or(|c| matches!(c.formula, FormulaSlot::Absent | FormulaSlot::NoFormula)));
    no_formula || matches!(ev.evaluate(&CellAddress::new(sheet.clone(), addr)), Calc::Unsupported(_))
}

/// The ends of the connectors glued to a shape in `reach`, or inside a shape the command changed (`inside`: the members of what it named, and not the
/// connector it names itself, whose glued end stays where the file put it, ROTATE-1D-1), that calc cannot work out, by connector: both ends of a
/// connector, whichever of its shapes changed, since the place nearest the other end changes with it. A glue to anything but the whole of a shape or a
/// connection point of it is left to the file.
fn unplaced_ends(
    doc: &Document,
    reader: &Reader<'_>,
    page: u32,
    followers: &BTreeSet<u32>,
    paths: &Located,
    steps: &mut u64,
    strict: bool,
) -> Result<BTreeMap<u32, Vec<Unplaced>>, Problem> {
    let mut found: BTreeMap<u32, Vec<Unplaced>> = BTreeMap::new();
    let Some(p) = doc.page(page) else { return Ok(found) };
    // One budget for the whole command, so that a page of formulas that are slow to work out is not worked out again for each end: `steps` of it, which the
    // caller shares with what else the command works out (a refit of a group routes the connectors glued to it within what its commit left).
    // And one evaluator: it lists the shapes of the page once, and not for each end.
    let mut ctx = EvalCtx::new(crate::measure::eval_options(), Budget::with_steps(*steps));
    let mut ev = Evaluator::new(doc, &mut ctx);
    for c in p.connects.iter().filter(|c| followers.contains(&c.from_sheet)) {
        let which = match c.from_cell.as_deref() {
            Some("BeginX" | "BeginY") => Which::Begin,
            Some("EndX" | "EndY") => Which::End,
            _ => continue,
        };
        let Some(part) = c.to_part.filter(|part| *part == WHOLE_SHAPE || *part >= crate::draw::connectors::TO_PART_BASE) else { continue };
        let list = found.entry(c.from_sheet).or_default();
        if list.iter().any(|u| u.which == which) {
            continue;
        }
        let Some(at) = paths.get(&c.from_sheet).cloned() else { continue };
        let sheet = SheetRef::Shape(at);
        // A connector DiaCraft made is glued to a connection point by formulas calc works out, and to the whole of a shape by `_WALKGLUE` formulas, which it cannot (the
        // end is placed here, as a file's is). A connector an `.odg` file holds carries the same marker (`User.DiaCraftRoute`: the reader lets DiaCraft route it again), and an end
        // of it glued to the whole of a shape holds plain values for the engine to place: it is placed as any file's is.
        if (part == WHOLE_SHAPE || !reader.is_routed(&sheet)) && calc_cannot(&mut ev, reader, &sheet, which) {
            list.push(Unplaced { which, target: c.to_sheet, part });
        }
    }
    found.retain(|_, ends| !ends.is_empty());
    *steps = steps.saturating_sub(ctx.stats.steps);
    // With `strict`, a budget that ran out is the refusal the other recalculations give; without it the ends are left to calc, as they always were.
    if strict && ctx.stats.budget_exhausted {
        return Err(Problem::past_steps());
    }
    Ok(found)
}

/// The glue of each end of the connectors in `of`, from one walk of a page's `Connect` rows: by connector, and by end (0 the begin, 1 the end), the shape and the `ToPart` of
/// the end's first row.
fn glue_by_end<'c>(
    connects: impl Iterator<Item = &'c diacraft_doc::Connect>,
    of: &BTreeMap<u32, Vec<Unplaced>>,
) -> BTreeMap<u32, BTreeMap<u8, (u32, u32)>> {
    let mut out: BTreeMap<u32, BTreeMap<u8, (u32, u32)>> = BTreeMap::new();
    for c in connects.filter(|c| of.contains_key(&c.from_sheet)) {
        let key = match c.from_cell.as_deref() {
            Some("BeginX" | "BeginY") => 0u8,
            Some("EndX" | "EndY") => 1u8,
            _ => continue,
        };
        if let Some(part) = c.to_part {
            out.entry(c.from_sheet).or_default().entry(key).or_insert((c.to_sheet, part));
        }
    }
    out
}

/// The kind of an `.odg` connector, from its route cells as the `.odg` reader set them (`ShapeRouteStyle` 2 for `line` and `lines`,
/// `ConLineRouteExt` 2 for `curve`, which is placed as `standard` is) or as Straight did (16) and, for a straight one, the `draw:type` the file wrote, which the reader
/// holds (`lines` and `line` read alike).
fn odg_kind(reader: &Reader<'_>, at: &ShapeRef) -> crate::draw::odg_glue::Kind {
    use crate::draw::odg_glue::Kind;
    let sheet = SheetRef::Shape(at.clone());
    if !crate::draw::style::is_one_leg(reader.number(&sheet, "ShapeRouteStyle")) {
        return Kind::Standard;
    }
    let lines =
        reader.doc().shape(at).and_then(|s| s.ext.get()).is_some_and(|ext| {
            ext.odf.held.iter().any(|h| h.group == diacraft_doc::HeldGroup::Geometry && h.attrs.get("draw:type") == Some("lines"))
        });
    if lines { Kind::Lines } else { Kind::Line }
}

/// The target places an end on: the shape's four standard points, rows 0 to 3 of its `Connection` section as the `.odg` reader made them (the middles of
/// the sides of the frame as LibreOffice draws it, or of an outline's box), or the middles of the sides of its frame when it has not all four or when rows 0 to 3 do not
/// stand at the middles of four sides ([`at_side_middles`]: a BPMN task lists three points of its left side first). `None` for a shape whose section holds more rows than an
/// end looks at, or whose points are no numbers.
pub(super) fn odg_target(reader: &Reader<'_>, cache: &mut GluedPoints, id: u32, at: &ShapeRef) -> Option<crate::draw::odg_glue::Target> {
    let corners = reader.corners(at);
    let points = odg_points(reader, cache, id, at)?;
    let row = |ix: u32| points.iter().find(|p| p.index == ix).map(|p| (p.x, p.y));
    // A custom shape whose rows are its own glue points (`diacraft:glue="own"`) has no standard rows: rows 0 to 3 are its first four points, and the four
    // standard points LibreOffice puts a whole-shape end on are the middles of its frame's sides.
    let own = reader.doc().shape(at).is_some_and(|shape| diacraft_odg::rows_are_listed_glue(shape));
    let standard = match (own, row(0), row(1), row(2), row(3)) {
        (false, Some(a), Some(b), Some(c), Some(d)) if at_side_middles(&corners, [a, b, c, d]) => [a, b, c, d],
        _ => {
            let mid = |p: P, q: P| ((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0);
            let [c0, c1, c2, c3] = corners;
            [mid(c0, c1), mid(c1, c2), mid(c2, c3), mid(c3, c0)]
        }
    };
    crate::draw::odg_glue::Target::of(standard, corners)
}

/// Whether four places stand at the middles of the four sides of one box, each on the side next to the one before it, as the four standard points of ODG do (top, left,
/// bottom and right as the `.odg` reader makes them; the other way round after a flip, from another side after a quarter turn): the first and the third stand one above the
/// other, the second and the fourth side by side, and both pairs share their middle. The box stands square in the frame of the shape, whose `corners` on the page these are,
/// or square to the page (an outline's box of a turned shape is the page's).
pub(super) fn at_side_middles(corners: &[P; 4], places: [P; 4]) -> bool {
    let near = |x: f64, y: f64| (x - y).abs() <= AT_POINT;
    // Whether `upright` stand one above the other and `level` side by side, round one middle.
    let crossed = |upright: (P, P), level: (P, P)| {
        near(upright.0.0, upright.1.0)
            && !near(upright.0.1, upright.1.1)
            && near(level.0.1, level.1.1)
            && !near(level.0.0, level.1.0)
            && near(upright.0.0, (level.0.0 + level.1.0) / 2.0)
            && near(level.0.1, (upright.0.1 + upright.1.1) / 2.0)
    };
    let diamond = |[a, b, c, d]: [P; 4]| crossed((a, c), (b, d)) || crossed((b, d), (a, c));
    let [origin, right, _, up] = *corners;
    let (along, across) = (sub(right, origin), sub(up, origin));
    let (width, height) = (along.0.hypot(along.1), across.0.hypot(across.1));
    let in_frame = |p: P| (dot(sub(p, origin), along) / width, dot(sub(p, origin), across) / height);
    diamond(places) || (width > 0.0 && height > 0.0 && diamond(places.map(in_frame)))
}

/// The connection points of shape `id` (at `at`), from the points read once for the call: `None` for a shape whose section holds more rows than an
/// end looks at ([`MAX_SPOTS`]), or more than the call had left.
pub(super) fn odg_points<'c>(reader: &Reader<'_>, cache: &'c mut GluedPoints, id: u32, at: &ShapeRef) -> Option<&'c [ConnectionPoint]> {
    cache.of(reader, id, at).filter(|(rows, _)| *rows <= MAX_SPOTS).map(|(_, points)| points)
}

/// The way an end glued to connection point `index` of `target` (shape `id`), at `at` on the page, leaves the shape: the way out its direction says, on the
/// nearest page axis ([`inner_point::odg_way_out`]), or, for a point with none, the outward normal of the side of the target's box it is nearest (in shares of the box).
pub(super) fn odg_way(
    reader: &Reader<'_>,
    cache: &mut GluedPoints,
    id: u32,
    target: &ShapeRef,
    box_of: &crate::draw::odg_glue::Target,
    index: u32,
    at: P,
) -> Option<P> {
    let own = odg_points(reader, cache, id, target)?.iter().find(|p| p.index == index).and_then(|p| inner_point::odg_way_out(reader, target, p));
    if let Some(way) = own.and_then(|d| crate::draw::odg_glue::axes_of(d)[0]) {
        return Some(way);
    }
    let (lo, hi) = (box_of.lo, box_of.hi);
    let (hw, hh) = ((hi.0 - lo.0) / 2.0, (hi.1 - lo.1) / 2.0);
    let (cx, cy) = ((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0);
    let share = |d: f64, half: f64| if half > 0.0 { d / half } else { 0.0 };
    crate::draw::odg_glue::axes_of((share(at.0 - cx, hw), share(at.1 - cy, hh)))[0]
}

/// The `.odg` glue rule for connector `at` of an `.odg` drawing ([`from_odg`]; the caller asks): its ends glued to the whole of a shape go where LibreOffice
/// puts them when it loads the file (`odg_glue.rs`), and not where the rule for an end glued to a shape would. `glue` is the glue of each of its ends. `None` when the rule has nothing to say (no end glued to the whole of a shape,
/// both glued to one shape, a shape whose points cannot be read), and the ends are then placed as any file's. A connector of no `.odg` drawing never comes here: DiaCraft's
/// own carry the marker too, and their ends are.
fn odg_place(
    reader: &Reader<'_>,
    paths: &Located,
    cache: &mut GluedPoints,
    at: &ShapeRef,
    ends: &[Unplaced],
    glue: Option<&BTreeMap<u8, (u32, u32)>>,
) -> Option<Vec<(Which, P)>> {
    use crate::draw::odg_glue::{Other, pair, toward};
    let sheet = SheetRef::Shape(at.clone());
    let current = |which: Which| reader.parent_to_page(at, (reader.number(&sheet, which.x_cell()), reader.number(&sheet, which.y_cell())));
    let whole: Vec<&Unplaced> = ends.iter().filter(|e| e.part == WHOLE_SHAPE).collect();
    let kind = odg_kind(reader, at);
    match whole.as_slice() {
        [first, second] if first.target != second.target => {
            let (begin, end) = if first.which == Which::Begin { (first, second) } else { (second, first) };
            let a = odg_target(reader, cache, begin.target, paths.get(&begin.target)?)?;
            let b = odg_target(reader, cache, end.target, paths.get(&end.target)?)?;
            let (pa, pb) = pair(kind, &a, &b)?;
            Some(vec![(Which::Begin, pa), (Which::End, pb)])
        }
        [only] => {
            let target = odg_target(reader, cache, only.target, paths.get(&only.target)?)?;
            let other = match only.which {
                Which::Begin => Which::End,
                Which::End => Which::Begin,
            };
            let there = current(other);
            let toward_other = match glue.and_then(|g| g.get(&u8::from(other == Which::End))).copied() {
                Some((to, part)) if part >= crate::draw::connectors::TO_PART_BASE => {
                    let shape = paths.get(&to)?;
                    let box_of = odg_target(reader, cache, to, shape)?;
                    let way = odg_way(reader, cache, to, shape, &box_of, part.saturating_sub(crate::draw::connectors::TO_PART_BASE), there)?;
                    Other::Glued { at: there, way, lo: box_of.lo, hi: box_of.hi }
                }
                // Glued to the whole of the same shape, or by a glue no rule here knows: left.
                Some(_) => return None,
                None => Other::Free(there),
            };
            Some(vec![(only.which, toward(kind, &target, toward_other)?)])
        }
        _ => None,
    }
}

/// Whether connector `at` is drawn by LibreOffice's rule: it is one an `.odg` file gave (the `.odg` reader holds the data of its `draw:connector` beside it, where
/// [`odg_kind`] reads its type), or the drawing came from an `.odg` file (the reader holds the document's ODF data). LibreOffice places every end glued to the whole of a shape
/// itself whenever it loads such a file, a connector DiaCraft made in it too. **A connector with no `User.DiaCraftRoute` is not one**: the `.odg` reader gives every connector the
/// marker but one whose data in the file says it had none, a VSDX drawing's, which goes on being placed as before it was saved.
pub(crate) fn from_odg(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    let doc = reader.doc();
    let odf = doc.ext.get().is_some_and(|ext| ext.odf != OdfDoc::default())
        || doc.shape(at).and_then(|shape| shape.ext.get()).is_some_and(|ext| ext.odf != OdfShape::default());
    odf && reader.is_routed(&SheetRef::Shape(at.clone()))
}

/// `slant_glue.rs` for connector `at` of page `page`: the places of its two ends, both glued to the whole of a shape, when the shapes'
/// boxes stand square to the page and are apart on at least one axis and its ends are placed for right angles (`end_style.rs`). `None` where the rule does not hold, and the ends are then placed by the other rules: one end to
/// place, both ends on one shape, a connector of an `.odg` file or of a drawing that came from one, a straight, curved or centre-to-centre path, a box turned by other than a quarter turn, boxes that overlap or
/// touch at a corner, on a slant, a shape that has connection points but none at the middle of the side the rule names, and, side by side, shapes for which [`share_place`] finds no
/// place. The points come from `cache` and the outlines from `outlines`, each read once for the call.
fn slant_place(
    reader: &Reader<'_>,
    page: u32,
    paths: &Located,
    (cache, outlines): (&mut GluedPoints, &mut Outlines),
    at: &ShapeRef,
    ends: &[Unplaced],
) -> Option<Vec<(Which, P)>> {
    let [first, second] = ends else { return None };
    let (begin, end) = match (first.which, second.which) {
        (Which::Begin, Which::End) => (first, second),
        (Which::End, Which::Begin) => (second, first),
        _ => return None,
    };
    if begin.part != WHOLE_SHAPE || end.part != WHOLE_SHAPE || begin.target == end.target || from_odg(reader, at) {
        return None;
    }
    if crate::draw::end_style::end_style(reader, page, at) != crate::draw::style::PathStyle::RightAngle {
        return None;
    }
    let (a, b) = (paths.get(&begin.target)?, paths.get(&end.target)?);
    let (box_a, box_b) = (square_box(reader.corners(a))?, square_box(reader.corners(b))?);
    // Two boxes that share a stretch of one axis: the sides and the line picks by what points the shapes have, the ends on the outlines of the shapes.
    if shared_pair(box_a, box_b).is_some() {
        let shapes = [(begin.target, a, box_a), (end.target, b, box_b)].map(|(id, at, in_box)| Whole { id, at, in_box });
        let (pa, pb) = share_place(reader, (cache, outlines), shapes, crate::draw::end_style::placed_as_ours(reader, at))?;
        return Some(vec![(Which::Begin, pa), (Which::End, pb)]);
    }
    let (pa, pb) = slant_pair(box_a, box_b)?;
    let pa = on_point(cache.points(reader, begin.target, a), pa)?;
    let pb = on_point(cache.points(reader, end.target, b), pb)?;
    Some(vec![(Which::Begin, pa), (Which::End, pb)])
}

/// Where the engine puts the unplaced ends of connector `id`: an end glued to a connection point is at that point; ends glued
/// to the whole of a shape are at the places [`pair`] picks, or, with the other end placed or calc's, at the place nearest it ([`nearest_spot`]). The points of the
/// shapes come from `cache`, read once for the call.
fn place(
    reader: &Reader<'_>,
    paths: &Located,
    (cache, outlines): (&mut GluedPoints, &mut Outlines),
    at: &ShapeRef,
    ends: &[Unplaced],
) -> Vec<(Which, P)> {
    let sheet = SheetRef::Shape(at.clone());
    // The end cells are in the frame of the connector's parent (a group's, for a member); the places are on the page.
    let current = |which: Which| reader.parent_to_page(at, (reader.number(&sheet, which.x_cell()), reader.number(&sheet, which.y_cell())));
    let mut spots: BTreeMap<u8, P> = BTreeMap::new();
    let key = |which: Which| u8::from(which == Which::End);
    for end in ends.iter().filter(|e| e.part != WHOLE_SHAPE) {
        let Some(target) = paths.get(&end.target) else { continue };
        let index = end.part.saturating_sub(crate::draw::connectors::TO_PART_BASE);
        if let Some(point) = cache.points(reader, end.target, target).iter().find(|p| p.index == index) {
            spots.insert(key(end.which), (point.x, point.y));
        }
    }
    let whole: Vec<&Unplaced> = ends.iter().filter(|e| e.part == WHOLE_SHAPE).collect();
    let targets: Vec<Option<ShapeRef>> = whole.iter().map(|e| paths.get(&e.target).cloned()).collect();
    let mut remaining: Vec<(&Unplaced, ShapeRef)> = Vec::new();
    for (end, target) in whole.iter().copied().zip(targets) {
        if let Some(target) = target {
            remaining.push((end, target));
        }
    }
    if let [(first, a), (second, b)] = remaining.as_slice()
        && first.target != second.target
        && let Some((pa, pb)) = {
            // Both are read first, then looked at together.
            cache.of(reader, first.target, a);
            cache.of(reader, second.target, b);
            pair(reader, outlines, (a, cache.held(first.target)), (b, cache.held(second.target)))
        }
    {
        spots.insert(key(first.which), pa);
        spots.insert(key(second.which), pb);
        remaining.clear();
    }
    for (end, target) in remaining {
        let other = match end.which {
            Which::Begin => Which::End,
            Which::End => Which::Begin,
        };
        let toward = spots.get(&key(other)).copied().unwrap_or_else(|| current(other));
        if let Some(spot) = nearest_spot(reader, outlines, &target, cache.points(reader, end.target, &target), toward) {
            spots.insert(key(end.which), spot);
        }
    }
    [Which::Begin, Which::End].into_iter().filter_map(|which| spots.get(&key(which)).map(|p| (which, *p))).collect()
}

/// Puts the ends of the connectors glued to a shape in `reach` that calc cannot work out where says, as the cached values of their
/// cells under the `Evaluation` origin, so the formula stays as the file had it, within `steps` of the evaluator (taken off as they are used); with
/// `strict`, a budget that runs out is refused in words. → whether any cell was written; the caller then recalculates what reads the ends.
pub(crate) fn place_ends_within(
    doc: &mut Document,
    page: u32,
    reach: &BTreeSet<u32>,
    inside: &BTreeSet<u32>,
    located: &mut Located,
    steps: &mut u64,
    strict: bool,
) -> Result<bool, Problem> {
    place_ends(doc, page, (reach, inside), located, (steps, strict), None)
}

/// Puts the ends of the connectors glued to the shapes `moved`, which an arranging has carried elsewhere since they were placed, where says: calc cannot work out a `_WALKGLUE`
/// end, so nothing else brings it along. The caller works the page out after. → whether any cell was written.
pub(crate) fn place_moved_ends(doc: &mut Document, page: u32, moved: &BTreeSet<u32>) -> Result<bool, Problem> {
    let mut steps = Budget::DEFAULT_STEPS;
    place_ends_within(doc, page, moved, &BTreeSet::new(), &mut Located::default(), &mut steps, false)
}

/// Puts the ends `which` of connectors `ids`, which a command has just glued (a new connector, an end moved to a shape), where says (an `.odg` connector's by:
/// `place_ends_within` decides by what the connector carries), as the next change to the shape it is glued to would: a connector made and a connector moved then agree,
/// and a shape with no connection point is glued to by one rule from the first. The other end of the connector is left where it is (ROTATE-1D-1: a command about the connector
/// keeps the ends it does not change). → whether a cell was written; the caller settles after, which works out what reads the ends.
pub(crate) fn place_new_ends(doc: &mut Document, page: u32, ids: &[u32], which: &[Which]) -> Result<bool, Problem> {
    crate::tally::draw::end_placing_pass();
    let mut located = Located::default();
    let mut steps = Budget::DEFAULT_STEPS;
    place_ends(doc, page, (&BTreeSet::new(), &ids.iter().copied().collect()), &mut located, (&mut steps, false), Some(which))
}

/// [`place_ends_within`], for the ends `only` names when it is given. `follow` is `reach` and `inside`, and `budget` the steps and `strict`.
fn place_ends(
    doc: &mut Document,
    page: u32,
    follow: (&BTreeSet<u32>, &BTreeSet<u32>),
    located: &mut Located,
    budget: (&mut u64, bool),
    only: Option<&[Which]>,
) -> Result<bool, Problem> {
    let (reach, inside) = follow;
    let (steps, strict) = budget;
    let writes: Vec<(SheetRef, CellWrite)> = {
        let Some(p) = doc.page(page) else { return Ok(false) };
        let followers: BTreeSet<u32> =
            p.connects.iter().filter(|c| reach.contains(&c.to_sheet) || inside.contains(&c.from_sheet)).map(|c| c.from_sheet).collect();
        if followers.is_empty() {
            return Ok(false);
        }
        // The connectors and the shapes they are glued to, looked up with the rest of the settling (`located`: one walk of the page for those not looked up
        // yet) and not a search each (a guide that carries a thousand shapes puts them all in `reach`).
        let wanted: Vec<u32> = p.connects.iter().filter(|c| followers.contains(&c.from_sheet)).flat_map(|c| [c.from_sheet, c.to_sheet]).collect();
        located.find(doc, page, wanted)?;
        let paths: &Located = located;
        let reader = Reader::new(doc);
        let mut writes = Vec::new();
        // The connection points of the shapes the ends are glued to, each read once for the call (once for each end, ten thousand ends on a shape of
        // ten thousand points were a hundred million rows), within [`MAX_CROSSING_POINT_ROWS`] rows for all of them.
        let mut cache = GluedPoints::new(MAX_CROSSING_POINT_ROWS);
        // The outlines of the shapes side-by-side legs end on, each read once for the call.
        let mut outlines = Outlines::default();
        let unplaced = unplaced_ends(doc, &reader, page, &followers, paths, steps, strict)?;
        // The glue of every end of those connectors, for the other end: one walk of the page's rows.
        let glue = glue_by_end(p.connects.iter(), &unplaced);
        for (id, ends) in unplaced {
            let Some(at) = paths.get(&id) else { continue };
            let sheet = SheetRef::Shape(at.clone());
            // A file's centre-to-centre straight line first, then a right-angle connector glued to the whole of two boxes on a slant or side by side;
            // the ends of a connector of an `.odg` drawing glued to the whole of a shape go where LibreOffice puts them (and no other connector's); every other end, and one the rules say
            // nothing of, a connector from a shape to itself first.
            let placed = centre::places(&reader, page, paths, (&mut cache, &mut outlines), at, &ends, glue.get(&id))
                .or_else(|| slant_place(&reader, page, paths, (&mut cache, &mut outlines), at, &ends))
                .or_else(|| from_odg(&reader, at).then(|| odg_place(&reader, paths, &mut cache, at, &ends, glue.get(&id))).flatten())
                .or_else(|| loops::places(&reader, paths, (&mut cache, &mut outlines), &ends, glue.get(&id)));
            for (which, page_spot) in placed.unwrap_or_else(|| place(&reader, paths, (&mut cache, &mut outlines), at, &ends)) {
                if only.is_some_and(|only| !only.contains(&which)) {
                    continue;
                }
                // Into the frame the cells are in (a connector in a group has them in the group's).
                let spot = reader.point_from_page(at, page_spot);
                for (name, value) in [(which.x_cell(), spot.0), (which.y_cell(), spot.1)] {
                    if !value.is_finite() || (reader.number(&sheet, name) - value).abs() <= 1.0e-9 {
                        continue;
                    }
                    let edit = CellEdit::Cached { value: Value::from_text(&number_text(value)), error: None, unit: CachedUnit::Keep };
                    writes.push((sheet.clone(), CellWrite { addr: CellAddr::direct(name), edit, origin: WriteOrigin::Evaluation }));
                }
            }
        }
        writes
    };
    if writes.is_empty() {
        return Ok(false);
    }
    doc.write_batch(writes)?;
    Ok(true)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/connect/glue/tests.rs"]
mod tests;
