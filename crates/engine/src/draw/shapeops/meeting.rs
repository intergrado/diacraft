//! Where the paths of a Trim meet: the places each path is cut at.
//!
//! The library says where paths cross or touch, by the ends of the pieces it makes of them. It keeps a stretch two paths share once, so its pieces are not Trim's: their ends
//! are taken, with the ends of every open path, as places of the drawing, and every path is cut at those that lie on it, the stretch it shares with another too
//! ([`super::split`]). Where paths run along each other the library may cut at a place where nothing happens, so a place that only it names counts when the paths
//! through it part there. An end of an open path, and a cut of a touch, count as they are.

use std::collections::HashMap;

use kurbo::{ParamCurve, ParamCurveExtrema, ParamCurveNearest, PathSeg, Point, Rect};

use super::touch::Track;
use super::{MERGE, cell_of};
use crate::draw::Problem;

/// The most steps the search for the places takes: each is a few nanoseconds.
const STEPS: u64 = 100_000_000;

/// The steps one nearest-point search is charged.
const NEAREST: u64 = 16;

/// How far from a place the paths through it are looked at, to tell whether they part: a line and the corner of a rounded shape that leaves it are apart by more than
/// [`MERGE`] there, unless the corner is wider than 100 inches.
const BESIDE: f64 = 0.05;

/// How many cells the places are put in across the drawing.
const ACROSS: f64 = 128.0;

/// The most times a segment is halved to find the places near it.
const DEEPEST: u32 = 16;

/// The paths that meet at each place: the places by their `x` and in cells, so that those near a segment are found, and what has been found through each.
struct Meeting {
    places: Vec<Place>,
    bounds: Rect,
    size: f64,
    cells: HashMap<(i64, i64), Vec<usize>>,
    passes: Vec<Vec<Pass>>,
    steps: u64,
}

/// A place of the drawing where paths may be cut, and whether it counts whatever the paths through it do.
struct Place {
    at: Point,
    certain: bool,
}

/// One path through a place: which, and where on it.
#[derive(Clone, Copy)]
struct Pass {
    run: usize,
    at: f64,
}

/// A part of one segment of a path: which path, the place the segment starts at, and the parameters of the part.
#[derive(Clone, Copy)]
struct Stretch {
    run: usize,
    base: f64,
    from: f64,
    to: f64,
}

impl Meeting {
    fn of(places: Vec<Place>) -> Meeting {
        let bounds = places.iter().map(|p| Rect::from_points(p.at, p.at)).reduce(|a, b| a.union(b)).unwrap_or(Rect::ZERO).inflate(MERGE, MERGE);
        let size = (bounds.width().max(bounds.height()) / ACROSS).max(8.0 * MERGE);
        let passes = vec![Vec::new(); places.len()];
        let mut meeting = Meeting { places, bounds, size, cells: HashMap::new(), passes, steps: STEPS };
        for k in 0..meeting.places.len() {
            if let Some(cell) = meeting.places.get(k).map(|p| meeting.cell(p.at)) {
                meeting.cells.entry(cell).or_default().push(k);
            }
        }
        meeting
    }

    #[expect(clippy::cast_possible_truncation, reason = "the cell is floored and clamped from 0 to 4 * ACROSS (512)")]
    fn cell(&self, p: Point) -> (i64, i64) {
        let at = |v: f64, low: f64| ((v - low) / self.size).floor().clamp(0.0, 4.0 * ACROSS) as i64;
        (at(p.x, self.bounds.x0), at(p.y, self.bounds.y0))
    }

    /// Finds the places within [`MERGE`] of the part `along` of the segment `seg`, halving a part larger than a cell.
    fn look(&mut self, along: Stretch, seg: PathSeg, depth: u32) -> Result<(), Problem> {
        charge(&mut self.steps, 1)?;
        let around = seg.bounding_box().inflate(MERGE, MERGE);
        if !around.overlaps(self.bounds) {
            return Ok(());
        }
        let rect = around.intersect(self.bounds);
        if depth < DEEPEST && (rect.width() > self.size || rect.height() > self.size) {
            let (first, second) = seg.subdivide();
            let middle = f64::midpoint(along.from, along.to);
            self.look(Stretch { to: middle, ..along }, first, depth + 1)?;
            return self.look(Stretch { from: middle, ..along }, second, depth + 1);
        }
        let ((x0, y0), (x1, y1)) = (self.cell(Point::new(rect.x0, rect.y0)), self.cell(Point::new(rect.x1, rect.y1)));
        for cell in (x0..=x1).flat_map(|x| (y0..=y1).map(move |y| (x, y))) {
            self.look_in(cell, along, seg, rect)?;
        }
        Ok(())
    }

    /// Finds those of the places of `cell` that are within [`MERGE`] of the segment, which lies in `rect`.
    fn look_in(&mut self, cell: (i64, i64), along: Stretch, seg: PathSeg, rect: Rect) -> Result<(), Problem> {
        charge(&mut self.steps, 1)?;
        let Some(list) = self.cells.get(&cell) else { return Ok(()) };
        let first = list.partition_point(|k| self.places.get(*k).is_some_and(|p| p.at.x < rect.x0));
        for &k in list.iter().skip(first) {
            let Some(place) = self.places.get(k).filter(|p| p.at.x <= rect.x1) else { break };
            charge(&mut self.steps, 1)?;
            if place.at.y < rect.y0 || place.at.y > rect.y1 {
                continue;
            }
            charge(&mut self.steps, NEAREST)?;
            let nearest = seg.nearest(place.at, 1.0e-9);
            if nearest.distance_sq.sqrt() <= MERGE
                && let Some(through) = self.passes.get_mut(k)
            {
                through.push(Pass { run: along.run, at: along.base + along.from + nearest.t * (along.to - along.from) });
            }
        }
        Ok(())
    }
}

/// For each of `tracks`, the places on it ([`Track`] places) where it is cut: those of the `ends` (each with whether it counts as it is) that lie on it. In no order, some
/// more than once. Refused in words past [`STEPS`].
pub(super) fn places(tracks: &[Track], ends: &[(Point, bool)]) -> Result<Vec<Vec<f64>>, Problem> {
    let mut meeting = Meeting::of(distinct(ends));
    for (run, track) in tracks.iter().enumerate() {
        for (base, seg) in track.segments() {
            meeting.look(Stretch { run, base, from: 0.0, to: 1.0 }, *seg, 0)?;
        }
    }
    let mut places: Vec<Vec<f64>> = vec![Vec::new(); tracks.len()];
    for (place, through) in meeting.places.iter().zip(&meeting.passes) {
        if place.certain || part(tracks, through, &mut meeting.steps)? {
            for pass in through {
                if let Some(list) = places.get_mut(pass.run) {
                    list.push(pass.at);
                }
            }
        }
    }
    Ok(places)
}

fn charge(steps: &mut u64, n: u64) -> Result<(), Problem> {
    *steps = steps.checked_sub(n).ok_or_else(|| {
        Problem::failed(format!(
            "Trim would take more than {STEPS} steps to cut the paths at the places they meet: too many places lie close to others, and the command is refused"
        ))
    })?;
    Ok(())
}

/// The `ends` with those within [`MERGE`] of an earlier one left out, which then counts if any of them does: by their `x`.
fn distinct(ends: &[(Point, bool)]) -> Vec<Place> {
    let mut cells: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    let mut found: Vec<Place> = Vec::new();
    for &(at, certain) in ends {
        let (cx, cy) = cell_of(at);
        let mut around = (-1..=1_i64).flat_map(|dx| (-1..=1_i64).map(move |dy| (cx.saturating_add(dx), cy.saturating_add(dy))));
        let old = around.find_map(|cell| cells.get(&cell)?.iter().copied().find(|k| found.get(*k).is_some_and(|p| p.at.distance(at) <= MERGE)));
        match old.and_then(|k| found.get_mut(k)) {
            Some(place) => place.certain |= certain,
            None => {
                cells.entry((cx, cy)).or_default().push(found.len());
                found.push(Place { at, certain });
            }
        }
    }
    found.sort_by(|a, b| a.at.x.total_cmp(&b.at.x));
    found
}

/// Whether the paths through a place part there: one does not go along another on both sides of it.
fn part(tracks: &[Track], through: &[Pass], steps: &mut u64) -> Result<bool, Problem> {
    let Some((first, rest)) = through.split_first() else { return Ok(false) };
    for other in rest {
        charge(steps, 8 * NEAREST)?;
        if !goes_along(tracks, *first, *other) || !goes_along(tracks, *other, *first) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether the path of `one` a little way to each side of the place lies on the path of `other`. Where `other` ends first it is as far as it goes: its end is a place of its
/// own.
fn goes_along(tracks: &[Track], one: Pass, other: Pass) -> bool {
    let (Some(a), Some(b)) = (tracks.get(one.run), tracks.get(other.run)) else { return true };
    [-1.0, 1.0].into_iter().all(|ahead| {
        let p = a.at(a.along(one.at, ahead, BESIDE));
        let (place, distance) = b.near(other.at, p);
        distance <= MERGE || b.tips().is_some_and(|[start, end]| place <= start || place >= end)
    })
}
