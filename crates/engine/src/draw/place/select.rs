//! Selecting shapes by what they are and by where they lie: Select by Type, Area Select and Lasso Select
//! (`docs/commands/shapes.md`
//!). Selection itself is the window's: the engine answers **which shapes a selection would hold**: the `ID`s of the
//! page's top-level shapes, in the page's order (back to front), that types, roles and layers ([`by_type`], [`TypeQuery`]) or a region of the
//! page in paper inches ([`by_region`]) take. A shape on a locked layer is never taken. Nothing here changes the document.
//!
//! **Bounded before the work.** A page is read to [`MAX_SELECT_TYPE_SHAPES`] or [`MAX_SELECT_REGION_SHAPES`] shapes and a polygon has at most
//! [`MAX_SELECT_POINTS`] points. The paths come from the snap's reader of outlines under one page budget (`snap::Budget::page`: a shape it cannot pay
//! for is taken by its box, `coarse`), cut into at most [`MAX_SHAPE_POINTS`] pieces, and every test of a segment against the polygon is charged
//! first: more than [`MAX_SELECT_WORK`] is refused in words.

mod bands;
mod mode;
mod offer;
mod region;
mod role;

pub use mode::Mode;
pub use role::Role;

pub(crate) use offer::choices;

use bands::Bands;
use std::collections::{HashMap, HashSet};

use diacraft_doc::{CellAddr, Document, ForeignData, ShapeList, ShapeRef, ShapeType, SheetRef};
use kurbo::{BezPath, PathEl};

use crate::draw::inside::{self, Inside};
use crate::draw::layers::{Layer, MemberBudget, read_layers, shape_layers_worked, standing_of};
use crate::draw::pictures::shown_foreign;
use crate::draw::{Problem, Reader, require_page};
use crate::snap::{P, Rect};
use role::has_role;

/// The most top-level shapes a selection by type reads: as many as a page holds.
pub const MAX_SELECT_TYPE_SHAPES: usize = diacraft_doc::MAX_SHAPES_PER_PAGE;

/// The most top-level shapes a selection by region reads: as many as a page holds. What a region costs against the loop is held to [`MAX_SELECT_WORK`].
pub const MAX_SELECT_REGION_SHAPES: usize = diacraft_doc::MAX_SHAPES_PER_PAGE;

/// The most points a polygon has, counted before any is read: a lasso is simplified by the window long before it comes to this.
pub const MAX_SELECT_POINTS: usize = 2_048;

/// The most tests of a point or a segment against the edges of the polygon that one selection by region makes, about a fifth of a second.
pub const MAX_SELECT_WORK: usize = 40_000_000;

/// The most straight pieces the paths of one shape are cut into: past them the shape is taken by its box.
pub const MAX_SHAPE_POINTS: usize = 4_096;

// The layer table and the bounded reader of a `LayerMember` are the layers module's (`layers::read_layers`, `layers::read_members` and `layers::MemberBudget`): one table and one set
// of caps (a list of at most 16 KiB, a call of at most 8 MiB of lists, at most 1,024 pieces of a list, at most 4,096 layers) for the window's pointer, the snap, the commands that make
// layers and these queries.

/// What a shape is, in the words of the Select by Type dialog ("Shapes, Groups, Guides, OLE, Objects, Metafiles, Bitmaps and Ink Objects", read as seven types).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Shape,
    Group,
    Guide,
    Ole,
    Metafile,
    Bitmap,
    Ink,
}

/// A layer a query names: by its `IX` in the page's `Layer` section or by its name.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum LayerPick {
    Ix(u32),
    Name(String),
}

/// A selection by type: any of the `kinds`, any of the `roles`, on any of the `layers` or, with `no_layer`, on none. A list asks when it has
/// entries, or when `mode` names it: then an empty one takes nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct TypeQuery {
    pub mode: Option<Mode>,
    pub kinds: Vec<Kind>,
    pub roles: Vec<Role>,
    pub layers: Vec<LayerPick>,
    pub no_layer: bool,
}

/// The shapes a selection would hold, and what it cost.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Picked {
    pub page: u32,
    /// The `ID`s, in the page's order.
    pub ids: Vec<u32>,
    /// How many top-level shapes were read, and how many were left unread because the page has more than the limit.
    pub looked_at: usize,
    pub unread: usize,
    /// How many shapes the query would have taken but for a locked layer.
    pub locked: usize,
    /// How many shapes the query would have taken but for their `LockSelect`, while the drawing protects shapes.
    pub protected: usize,
    /// By region: how many shapes were taken by their box alone because their paths could not be paid for.
    pub coarse: usize,
    /// By region: the tests of a point or a segment against the polygon's edges that were made.
    pub work: usize,
    /// By region: the straight pieces the flattening of curves made, and by type or region, the bytes of `LayerMember` text that were read.
    pub steps: usize,
    pub read: usize,
    /// How many shapes had a `LayerMember` too long to read ([`crate::draw::layers::MAX_MEMBER_BYTES`]), which is read as empty.
    pub overlong: usize,
}

// ---------------------------------------------------------------------------------------------------------------------- by region

/// One run of points of a shape's place: its box, or a path it draws.
struct Piece {
    points: Vec<P>,
    /// Whether the last point joins the first and the piece has an inside.
    closed: bool,
}

impl Kind {
    /// Every type, in the dialog's order.
    pub const ALL: [Kind; 7] = [Kind::Shape, Kind::Group, Kind::Guide, Kind::Ole, Kind::Metafile, Kind::Bitmap, Kind::Ink];

    /// The word the commands take.
    pub const fn word(self) -> &'static str {
        match self {
            Kind::Shape => "shape",
            Kind::Group => "group",
            Kind::Guide => "guide",
            Kind::Ole => "ole",
            Kind::Metafile => "metafile",
            Kind::Bitmap => "bitmap",
            Kind::Ink => "ink",
        }
    }

    /// The words the dialog lists it by.
    pub const fn label(self) -> &'static str {
        match self {
            Kind::Shape => "Shapes",
            Kind::Group => "Groups",
            Kind::Guide => "Guides",
            Kind::Ole => "OLE objects",
            Kind::Metafile => "Metafiles",
            Kind::Bitmap => "Bitmaps",
            Kind::Ink => "Ink objects",
        }
    }

    /// The type a word names, whatever its case.
    pub(crate) fn from_word(word: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.word().eq_ignore_ascii_case(word.trim()))
    }
}

// ---------------------------------------------------------------------------------------------------------------------- what a shape is

/// The type of the shape at `at`: `None` for one the file gives none (a `Type` it does not name, or a picture with no `ForeignData`, its own or its master's).
fn kind_of<'d>(reader: &Reader<'d>, at: &ShapeRef, shape: &'d diacraft_doc::Shape) -> Option<Kind> {
    match &shape.kind {
        ShapeType::Guide => Some(Kind::Guide),
        ShapeType::Group => Some(Kind::Group),
        ShapeType::Shape => Some(if shape.children.is_empty() { Kind::Shape } else { Kind::Group }),
        ShapeType::Foreign => foreign_kind(shown_foreign(reader.resolver(), at, shape)?),
        ShapeType::Unspecified | ShapeType::Other(_) => None,
    }
}

/// The type of a picture or an object: its `ForeignType`, else what its picture is (`Bitmap`, `Metafile` and `EnhMetaFile`,
/// `Object`, `Ink`).
fn foreign_kind(data: &ForeignData) -> Option<Kind> {
    match data.attr("ForeignType") {
        Some("Bitmap") => Some(Kind::Bitmap),
        Some("Metafile" | "EnhMetaFile") => Some(Kind::Metafile),
        Some("Object") => Some(Kind::Ole),
        Some("Ink") => Some(Kind::Ink),
        Some(_) => None,
        None => data.picture.as_ref().map(|media| {
            let kind = media.content_type.to_ascii_lowercase();
            if kind.contains("emf") || kind.contains("wmf") { Kind::Metafile } else { Kind::Bitmap }
        }),
    }
}

/// Whether the layers a shape is `on` are among the ones a query takes: one of the `wanted` numbers, or, with `no_layer`, no layer of the page.
fn on_wanted_layer(on: &[u32], wanted: &HashSet<u32>, no_layer: bool, table: &HashMap<u32, &Layer>) -> bool {
    on.iter().any(|ix| wanted.contains(ix)) || (no_layer && !on.iter().any(|ix| table.contains_key(ix)))
}

/// The text of a cell, found by inheritance: a cell that holds a formula and no saved value is what the formula works out to, as the picture reads it.
pub(in crate::draw) fn text_of(reader: &Reader<'_>, sheet: &SheetRef, addr: &CellAddr) -> Option<String> {
    let found = reader.resolver().resolve(sheet, addr)?;
    reader.worked().text_of(sheet, addr, &found)
}

/// The numbers of the layers a query names, which the page must have.
fn wanted_layers(layers: &[Layer], picks: &[LayerPick]) -> Result<HashSet<u32>, Problem> {
    let mut wanted = HashSet::new();
    let numbers: HashSet<u32> = layers.iter().map(|l| l.ix).collect();
    for pick in picks {
        let found = match pick {
            LayerPick::Ix(ix) => numbers.contains(ix).then_some(*ix),
            LayerPick::Name(name) => layers.iter().find(|l| l.name == *name).or_else(|| layers.iter().find(|l| l.name_univ == *name)).map(|l| l.ix),
        };
        match (found, pick) {
            (Some(ix), _) => {
                wanted.insert(ix);
            }
            (None, LayerPick::Ix(ix)) => return Err(Problem::bad(format!("the page has no layer {ix}"))),
            (None, LayerPick::Name(name)) => {
                let named: Vec<String> = layers.iter().take(8).map(|l| format!("`{}`", crate::error::shown(&l.name))).collect();
                let name = crate::error::shown(name);
                return Err(Problem::bad(if named.is_empty() {
                    format!("the page has no layer `{name}`; it has no layers")
                } else {
                    format!("the page has no layer `{name}`; its layers include {}", named.join(", "))
                }));
            }
        }
    }
    Ok(wanted)
}

/// The shapes a selection on `page` is made among, and the path of their list: the page's own, or the members of the group that the command runs inside.
fn shapes_among(doc: &Document, page: u32) -> Result<(Vec<u32>, &ShapeList), Problem> {
    inside::list(doc, page, Inside::group_on(page)).ok_or_else(|| Problem::bad(format!("there is no page {page}")))
}

// ---------------------------------------------------------------------------------------------------------------------- by type

/// The shapes of `page` a query takes.
pub(crate) fn by_type(doc: &Document, page: u32, query: &TypeQuery) -> Result<Picked, Problem> {
    require_page(doc, page)?;
    let (base, shapes) = shapes_among(doc, page)?;
    let reader = Reader::new(doc);
    let layers = read_layers(doc, page)?;
    let wanted = wanted_layers(&layers, &query.layers)?;
    // A shape is left out when it is on a locked layer (and counted) or only on hidden ones (a hidden shape cannot be selected): the layers' own rule.
    let table: HashMap<u32, &Layer> = layers.iter().map(|l| (l.ix, l)).collect();
    let needs_lists = layers.iter().any(|l| l.lock || !l.visible);
    let mut out = Picked { page, unread: shapes.len().saturating_sub(MAX_SELECT_TYPE_SHAPES), ..Picked::default() };
    let mut tally = MemberBudget::default();
    let asks_kind = !query.kinds.is_empty() || query.mode == Some(Mode::Type);
    let asks_role = !query.roles.is_empty() || query.mode == Some(Mode::Role);
    let asks_layer = !query.layers.is_empty() || query.no_layer || query.mode == Some(Mode::Layer);
    // A shape whose `LockSelect` is on is not taken while the drawing protects shapes: the engine's one answer, which the window's pointer reads too.
    let protected = crate::draw::protect::unselectable(doc, page)?;
    for (index, shape) in shapes.iter().enumerate().take(MAX_SELECT_TYPE_SHAPES) {
        out.looked_at += 1;
        if shape.del {
            continue;
        }
        let Some(at) = inside::place(page, &base, index) else { continue };
        if asks_kind && !kind_of(&reader, &at, shape).is_some_and(|k| query.kinds.contains(&k)) {
            continue;
        }
        let sheet = SheetRef::Shape(at);
        if asks_role && !has_role(&reader, &sheet, shape, &query.roles) {
            continue;
        }
        let on = if !needs_lists && !asks_layer { Vec::new() } else { shape_layers_worked(reader.worked(), || sheet.clone(), shape, &mut tally)? };
        if asks_layer && !on_wanted_layer(&on, &wanted, query.no_layer, &table) {
            continue;
        }
        let standing = standing_of(&on, &table);
        if standing.locked {
            out.locked += 1;
            continue;
        }
        if standing.hidden {
            continue;
        }
        if protected.contains(&shape.id) {
            out.protected += 1;
            continue;
        }
        out.ids.push(shape.id);
    }
    (out.read, out.overlong) = (tally.read, tally.overlong);
    Ok(out)
}

/// The polygon's own points with what repeats removed: a point equal to the one before it, and a closing point equal to the first.
fn normalised(points: &[P]) -> Vec<P> {
    let mut out: Vec<P> = Vec::with_capacity(points.len());
    for p in points {
        if out.last() != Some(p) {
            out.push(*p);
        }
    }
    if out.len() > 1 && out.first() == out.last() {
        out.pop();
    }
    out
}

/// The polygon's edges, the last point joining the first.
fn edges(poly: &[P]) -> impl Iterator<Item = (P, P)> + '_ {
    poly.iter().copied().zip(poly.iter().copied().cycle().skip(1))
}

/// The rectangle the polygon is, when it is one: four points, each step along one axis, and so the net of a rectangular drag.
fn as_rect(poly: &[P]) -> Option<Rect> {
    if poly.len() != 4 {
        return None;
    }
    let r = Rect::round(poly)?;
    let on_corner = |p: &P| (p.0 == r.x0 || p.0 == r.x1) && (p.1 == r.y0 || p.1 == r.y1);
    let one_axis = edges(poly).all(|(a, b)| (a.0 == b.0) != (a.1 == b.1));
    (r.width() > 0.0 && r.height() > 0.0 && poly.iter().all(on_corner) && one_axis).then_some(r)
}

/// Whether the box `inner` lies inside the box `outer`, an edge in common allowed.
pub(crate) fn box_inside(inner: &Rect, outer: &Rect) -> bool {
    inner.x0 >= outer.x0 && inner.y0 >= outer.y0 && inner.x1 <= outer.x1 && inner.y1 <= outer.y1
}

/// Whether `p` is on the segment `a` to `b`, to within a billionth of an inch.
fn on_segment(a: P, b: P, p: P) -> bool {
    const NEAR: f64 = 1.0e-9;
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    if len2 <= f64::MIN_POSITIVE {
        return (p.0 - a.0).hypot(p.1 - a.1) <= NEAR;
    }
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0);
    (p.0 - (a.0 + t * dx)).hypot(p.1 - (a.1 + t * dy)) <= NEAR
}

/// Whether `p` is inside the polygon or on its edge (even-odd rule, the polygon closing itself).
fn inside(poly: &[P], p: P) -> bool {
    let mut odd = false;
    for (a, b) in edges(poly) {
        if on_segment(a, b, p) {
            return true;
        }
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
            odd = !odd;
        }
    }
    odd
}

/// Which side of the line `a` to `b` the point `c` is on: positive to the left, negative to the right, 0 on it.
fn side(a: P, b: P, c: P) -> f64 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

/// Whether the segments `a`-`b` and `c`-`d` share a point, one that is an end of either included.
fn meet(a: P, b: P, c: P, d: P) -> bool {
    let (s1, s2, s3, s4) = (side(a, b, c), side(a, b, d), side(c, d, a), side(c, d, b));
    if ((s1 > 0.0 && s2 < 0.0) || (s1 < 0.0 && s2 > 0.0)) && ((s3 > 0.0 && s4 < 0.0) || (s3 < 0.0 && s4 > 0.0)) {
        return true;
    }
    on_segment(a, b, c) || on_segment(a, b, d) || on_segment(c, d, a) || on_segment(c, d, b)
}

/// How many straight pieces a curve needs at most, for pieces no farther than `tolerance` from it, and `None` for one that needs more than `room` or whose numbers are not numbers. **Worked
/// out from the curve's control points, before it is cut**: Wang's bound for a Bezier curve, `n <= sqrt(d (d - 1) / 8 * m / tolerance)` for a curve of degree `d` whose greatest second
/// difference of control points is `m`, with its constant taken as 1 (it is 1/4 for a quadratic and 3/4 for a cubic), so the number is above what the cutting makes. A curve with
/// control points a million inches away at a fine tolerance is refused here, not cut into millions of pieces first.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss, reason = "room is at most MAX_SHAPE_POINTS, n whole")]
fn pieces_needed(points: &[kurbo::Point], tolerance: f64, room: usize) -> Option<usize> {
    let second = |a: kurbo::Point, b: kurbo::Point, c: kurbo::Point| ((a.x - 2.0 * b.x + c.x).hypot(a.y - 2.0 * b.y + c.y)).abs();
    let m = match points {
        [p0, p1, p2] => second(*p0, *p1, *p2),
        [p0, p1, p2, p3] => second(*p0, *p1, *p2).max(second(*p1, *p2, *p3)),
        _ => return None,
    };
    let n = (m / tolerance).sqrt().ceil() + 1.0;
    // A number that is not one (a curve with control points that are not numbers) is not finite, and is refused.
    if n.is_finite() && n <= room as f64 { Some(n as usize) } else { None }
}

/// Cuts the paths into pieces of straight segments no farther than `tolerance` from them; `None` when they come to more than `room` pieces. **Each curve is paid for before it is cut**
/// ([`pieces_needed`]), and `steps` counts the pieces the cutting made.
fn flatten(paths: &[BezPath], tolerance: f64, room: usize, steps: &mut usize) -> Option<Vec<Piece>> {
    if !(tolerance.is_finite() && tolerance > 0.0) {
        return None;
    }
    let mut left = room;
    let mut pieces: Vec<Piece> = Vec::new();
    let done = |current: &mut Vec<P>, closed: bool, pieces: &mut Vec<Piece>| {
        if current.len() > 1 {
            pieces.push(Piece { points: std::mem::take(current), closed });
        } else {
            current.clear();
        }
    };
    for path in paths {
        let mut current: Vec<P> = Vec::new();
        let (mut at, mut first) = (kurbo::Point::ZERO, kurbo::Point::ZERO);
        for el in path.elements() {
            match *el {
                PathEl::MoveTo(p) => {
                    done(&mut current, false, &mut pieces);
                    (at, first) = (p, p);
                    left = left.checked_sub(1)?;
                    current.push((p.x, p.y));
                }
                PathEl::LineTo(p) => {
                    at = p;
                    left = left.checked_sub(1)?;
                    current.push((p.x, p.y));
                }
                PathEl::ClosePath => {
                    done(&mut current, true, &mut pieces);
                    at = first;
                }
                PathEl::QuadTo(p1, p2) => {
                    left = left.checked_sub(pieces_needed(&[at, p1, p2], tolerance, left)?)?;
                    kurbo::flatten([PathEl::MoveTo(at), *el], tolerance, |e| cut(e, &mut current, steps));
                    at = p2;
                }
                PathEl::CurveTo(p1, p2, p3) => {
                    left = left.checked_sub(pieces_needed(&[at, p1, p2, p3], tolerance, left)?)?;
                    kurbo::flatten([PathEl::MoveTo(at), *el], tolerance, |e| cut(e, &mut current, steps));
                    at = p3;
                }
            }
        }
        done(&mut current, false, &mut pieces);
    }
    if pieces.iter().flat_map(|p| p.points.iter()).any(|p| !(p.0.is_finite() && p.1.is_finite())) {
        return None;
    }
    Some(pieces)
}

/// One element the cutting of a curve made: a line to a point joins the piece being made.
fn cut(el: PathEl, current: &mut Vec<P>, steps: &mut usize) {
    *steps += 1;
    if let PathEl::LineTo(p) = el {
        current.push((p.x, p.y));
    }
}

/// The tests that one shape's place costs against the polygon, charged to `work`: refused in words past [`MAX_SELECT_WORK`].
fn charge(work: &mut usize, tests: usize, poly_points: usize) -> Result<(), Problem> {
    *work = work.saturating_add(tests);
    if *work > MAX_SELECT_WORK {
        return Err(Problem::failed(format!(
            "the region has too many points ({poly_points}) for the shapes it is set over: more than {MAX_SELECT_WORK} tests would be needed; draw a simpler loop or a smaller one"
        )));
    }
    Ok(())
}

/// The pieces of a shape's place: the box for a shape (a one-dimensional shape has none: its box is the line between its ends), and the paths it draws; a one-dimensional shape that
/// draws none has the straight line between its ends.
fn pieces_of(corners: &[P; 4], one_d: bool, mut drawn: Vec<Piece>) -> Vec<Piece> {
    if one_d {
        if drawn.is_empty() {
            drawn.push(Piece { points: vec![corners[0], corners[1]], closed: false });
        }
        return drawn;
    }
    let mut all = vec![Piece { points: corners.to_vec(), closed: true }];
    all.append(&mut drawn);
    all
}

/// Whether the shape whose place is `pieces` lies wholly inside the polygon, whose edges are `bands`.
fn wholly(poly: &[P], bands: &Bands, pieces: &[Piece], work: &mut usize) -> Result<bool, Problem> {
    let tests = pieces.iter().flat_map(|piece| piece.points.iter()).map(|p| bands.tests_at(p.1)).fold(0_usize, usize::saturating_add);
    charge(work, tests, poly.len())?;
    Ok(pieces.iter().all(|piece| piece.points.iter().all(|p| bands.contains(*p))))
}

/// The segments of a piece, the one that closes it among them.
fn segments_of(piece: &Piece) -> impl Iterator<Item = (P, P)> + '_ {
    let closing = if piece.closed { piece.points.last().zip(piece.points.first()) } else { None };
    piece.points.windows(2).filter_map(|w| Some((*w.first()?, *w.get(1)?))).chain(closing.map(|(a, b)| (*a, *b)))
}

/// Whether the polygon, whose edges are `bands`, touches, crosses or lies inside the shape whose place is `pieces`.
fn partly(poly: &[P], bands: &Bands, pbox: &Rect, pieces: &[Piece], work: &mut usize) -> Result<bool, Problem> {
    let near = |a: P, b: P| Rect::of(a, b).meets(pbox);
    let crossing = pieces.iter().flat_map(segments_of).filter(|(a, b)| near(*a, *b)).map(|(a, b)| bands.tests_of(a, b));
    let starts = pieces.iter().filter_map(|piece| piece.points.first()).map(|p| bands.tests_at(p.1));
    let segments: usize = pieces.iter().map(|p| segments_of(p).count()).sum();
    charge(work, crossing.chain(starts).fold(segments, usize::saturating_add), poly.len())?;
    // A segment of the shape on a segment of the polygon.
    if pieces.iter().flat_map(segments_of).any(|(a, b)| near(a, b) && bands.crosses(a, b)) {
        return Ok(true);
    }
    // No crossing: each piece is wholly inside the polygon or wholly outside it, and the polygon is wholly inside a closed piece or wholly outside it.
    if pieces.iter().any(|piece| piece.points.first().is_some_and(|p| bands.contains(*p))) {
        return Ok(true);
    }
    let Some(first) = poly.first() else { return Ok(false) };
    Ok(pieces.iter().any(|piece| piece.closed && piece.points.len() >= 3 && inside(&piece.points, *first)))
}

/// The shapes of `page` the polygon `polygon` takes, in paper inches: those wholly inside it, and with `partial` those it touches or crosses as well.
pub(crate) fn by_region(doc: &Document, page: u32, polygon: &[P], partial: bool) -> Result<Picked, Problem> {
    require_page(doc, page)?;
    let region = region::polygon_of(polygon, partial)?;
    region::scan(doc, page, shapes_among(doc, page)?, &region)
}
