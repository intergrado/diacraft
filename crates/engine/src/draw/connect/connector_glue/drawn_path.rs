//! The path a one-dimensional shape draws, on the page, in drawing units: straight pieces, in order, each at least two points, and the pieces apart where the path lifts its pen. Places along a path that
//! is no route are measured on its curves ([`Curves`]).

mod curves;

use std::sync::OnceLock;

use diacraft_doc::{ShapeRef, SheetRef};
use kurbo::{Affine, BezPath, PathEl};

use curves::Curves;

use crate::draw::read::Reader;
use crate::draw::reroute::MAX_CROSSING_ROWS;
use crate::draw::route::{P, distance, dot, sub};
use crate::snap::geometry::{self, Budget, Purpose};

/// The most straight pieces of a path that are read: a path of more is not glued to (no connector or line a person draws has so many).
const MAX_POINTS: usize = 65_536;

/// How far a curve may leave the straight pieces it is flattened into, in paper inches.
const FLATNESS: f64 = 1.0e-3;

/// The path a one-dimensional shape draws, on the page, in drawing units: straight pieces, in order, each at least two points, and the pieces apart where the path lifts its pen.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DrawnPath {
    pub(super) pieces: Vec<Vec<P>>,
    /// The paths that the pieces are flattened from, in drawing units; none for a route, which is straight, and for pieces that no outline made.
    paths: Vec<BezPath>,
    /// Their curves, measured when a place along the path is first asked for.
    curves: OnceLock<Option<Curves>>,
    /// Whether these pieces are the route DiaCraft wrote, which leaves its line jumps out.
    route: bool,
}

impl DrawnPath {
    fn from_pieces(pieces: Vec<Vec<P>>) -> Option<DrawnPath> {
        let pieces: Vec<Vec<P>> = pieces.into_iter().filter(|piece| piece.len() >= 2).collect();
        let points: usize = pieces.iter().map(Vec::len).sum();
        let finite = pieces.iter().flatten().all(|p| p.0.is_finite() && p.1.is_finite());
        (!pieces.is_empty() && points <= MAX_POINTS && finite).then_some(DrawnPath {
            pieces,
            paths: Vec::new(),
            curves: OnceLock::new(),
            route: false,
        })
    }

    /// Whether these pieces are the route DiaCraft wrote, which leaves its line jumps out.
    pub(crate) fn is_route(&self) -> bool {
        self.route
    }

    /// The route a connector of ours holds at `at`: the rows the router wrote, with a hop left out. `None` for any other shape, and for a route that is no path of straight legs.
    pub(crate) fn routed(reader: &Reader<'_>, at: &ShapeRef) -> Option<DrawnPath> {
        let sheet = SheetRef::Shape(at.clone());
        if !reader.is_routed(&sheet) {
            return None;
        }
        let points = crate::draw::hand::base_route_within(reader, &sheet, &reader.pose(&sheet), MAX_CROSSING_ROWS).ok()??;
        let on_page: Vec<P> = points.iter().map(|p| reader.parent_to_page(at, *p)).collect();
        DrawnPath::from_pieces(vec![on_page]).map(|path| DrawnPath { route: true, ..path })
    }

    /// The path of the shape `at`: the route a connector of ours holds ([`DrawnPath::routed`]), else every `Geometry` section the shape draws, a curve flattened.
    /// `None` for a shape that draws no path, a path that cannot be read, or one of more than [`MAX_POINTS`] points. `k` is the drawing units to a paper inch.
    pub(crate) fn of(reader: &Reader<'_>, at: &ShapeRef, k: f64) -> Option<DrawnPath> {
        if let Some(route) = DrawnPath::routed(reader, at) {
            return Some(route);
        }
        let mut budget = Budget::new();
        let outline = geometry::outline_for(reader, at, k, &mut budget, Purpose::Box);
        let mut pieces: Vec<Vec<P>> = Vec::new();
        for path in &outline.paths {
            let mut piece: Vec<P> = Vec::new();
            // The flattening is as fine as the path is large (a part in ten million of its extent, never finer than [`FLATNESS`]): a curve of enormous size is not cut into more pieces than a
            // small one, and the work of a path is bounded by the points it may hold, not by its size.
            let extent = kurbo::Shape::bounding_box(path);
            let size = extent.width().max(extent.height());
            if !size.is_finite() {
                return None;
            }
            kurbo::flatten(path.iter(), FLATNESS.max(size * 1.0e-7), |el| match el {
                PathEl::MoveTo(p) => {
                    if piece.len() >= 2 && pieces.len() <= MAX_POINTS {
                        pieces.push(std::mem::take(&mut piece));
                    } else {
                        piece.clear();
                    }
                    piece.push((p.x * k, p.y * k));
                }
                PathEl::LineTo(p) => {
                    if piece.len() <= MAX_POINTS {
                        piece.push((p.x * k, p.y * k));
                    }
                }
                PathEl::ClosePath => {
                    if let (Some(first), true) = (piece.first().copied(), piece.len() <= MAX_POINTS) {
                        piece.push(first);
                    }
                }
                _ => {}
            });
            pieces.push(piece);
        }
        let mut path = DrawnPath::from_pieces(pieces)?;
        path.paths = outline.paths;
        path.paths.iter_mut().for_each(|paths| paths.apply_affine(Affine::scale(k)));
        Some(path)
    }

    /// The curves of the path, measured the first time; none where [`Curves::of`] measures none, and the straight pieces are used.
    fn curves(&self) -> Option<&Curves> {
        self.curves.get_or_init(|| Curves::of(&self.paths)).as_ref()
    }

    /// The straight pieces of the path, in order.
    pub(crate) fn pieces(&self) -> &[Vec<P>] {
        &self.pieces
    }

    /// How long the path is.
    pub(crate) fn length(&self) -> f64 {
        if let Some(curves) = self.curves() {
            return curves.length();
        }
        self.pieces.iter().flat_map(|piece| piece.windows(2)).map(|w| distance(w[0], w[1])).sum()
    }

    /// The place on the path nearest `p`, how far along the path it is, and the piece it is on: the first of equals.
    pub(crate) fn nearest(&self, p: P) -> Option<(P, f64, usize)> {
        if let Some(curves) = self.curves() {
            return curves.nearest(p);
        }
        let mut best: Option<(f64, P, f64, usize)> = None;
        let mut walked = 0.0_f64;
        for (piece, w) in self.pieces.iter().flat_map(|piece| piece.windows(2)).enumerate() {
            let (a, b) = (w[0], w[1]);
            let ab = sub(b, a);
            let squared = dot(ab, ab);
            let t = if squared > 0.0 && squared.is_finite() { (dot(sub(p, a), ab) / squared).clamp(0.0, 1.0) } else { 0.0 };
            let q = (a.0 + ab.0 * t, a.1 + ab.1 * t);
            let d = distance(q, p);
            let along = walked + squared.sqrt() * t;
            if best.is_none_or(|(least, ..)| d < least - 1.0e-12) {
                best = Some((d, q, along, piece));
            }
            walked += squared.sqrt();
        }
        best.map(|(_, q, along, piece)| (q, along, piece))
    }

    /// How many pieces the path is walked in.
    pub(crate) fn piece_count(&self) -> usize {
        if let Some(curves) = self.curves() {
            return curves.count();
        }
        self.pieces.iter().map(|piece| piece.len().saturating_sub(1)).sum()
    }

    /// The straight piece `piece`: its ends, how far along the path it begins, and its length.
    fn piece_at(&self, piece: usize) -> Option<(P, P, f64, f64)> {
        let mut start = 0.0_f64;
        for (at, w) in self.pieces.iter().flat_map(|piece| piece.windows(2)).enumerate() {
            let length = distance(w[0], w[1]);
            if at == piece {
                return Some((w[0], w[1], start, length));
            }
            start += length;
        }
        None
    }

    /// The place `along` the path from its begin (held between 0 and its length); where it falls on a gap, the end of `piece` when one is given.
    pub(crate) fn at(&self, along: f64, piece: impl Into<Option<usize>>) -> Option<P> {
        if let Some(curves) = self.curves() {
            return curves.at(along, piece);
        }
        let total = self.length();
        let along = if along.is_finite() { along.clamp(0.0, total) } else { 0.0 };
        let piece: Option<usize> = piece.into();
        if let Some(want) = piece
            && let Some((a, b, start, length)) = self.piece_at(want)
        {
            let tolerance = 1.0e-12 * (1.0 + total);
            if along >= start - tolerance && along <= start + length + tolerance {
                let left = (along - start).clamp(0.0, length);
                let t = if length > 0.0 { left / length } else { 0.0 };
                return Some((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
            }
        }
        let mut left = along;
        let mut last: Option<P> = None;
        for w in self.pieces.iter().flat_map(|piece| piece.windows(2)) {
            let length = distance(w[0], w[1]);
            if left <= length {
                let t = if length > 0.0 { left / length } else { 0.0 };
                return Some((w[0].0 + (w[1].0 - w[0].0) * t, w[0].1 + (w[1].1 - w[0].1) * t));
            }
            left -= length;
            last = Some(w[1]);
        }
        last
    }

    /// The share of the path's length that `p`'s nearest place on it is from its begin, and the piece it is on: 0 for a path of no length.
    pub(crate) fn share(&self, p: P) -> Option<(f64, usize)> {
        let (_, along, piece) = self.nearest(p)?;
        let total = self.length();
        let share = if total > 0.0 { (along / total).clamp(0.0, 1.0) } else { 0.0 };
        Some((share, piece))
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/connector_glue/drawn_path/tests.rs"]
mod tests;
