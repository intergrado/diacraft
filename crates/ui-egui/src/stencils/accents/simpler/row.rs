//! A long row of one picture, so low on a tile that none of its pieces can be made out.

use super::super::super::Figure;
use super::super::{Accents, ROOM};
use crate::edit::geom::{P, bounds_of, union};

/// The highest a row is, in points of the tile, for it to be cut to its first pieces.
const LOW: f64 = 3.2;
/// The least pieces of a row that is cut, and how many are left of it.
const LONG: usize = 5;
const KEPT: usize = 3;
/// The most outlines a figure has for its row to be looked for.
const MOST: usize = 512;
/// The most parts that stand apart in one picture of the row: a knife, a plate and a fork.
const PARTS: usize = 4;
/// How far two places may be from one another to be one, in shares of the row's height: how much two parts overlap that are one, and how far the pieces may differ.
const NEAR: f64 = 0.06;
/// The least height of a picture, of its own width: a row of rods seen from above is no row of pictures.
const HIGH: f64 = 0.4;
/// How much shorter than the pieces beside it the piece at an end of the row is that is no picture of it, but the end of a chain.
const END: f64 = 0.6;

/// Where an outline stands in a figure.
#[derive(Clone, Copy)]
enum Place {
    Area(usize),
    Line(usize),
}

/// Outlines that meet or overlap along the row, in the box round them.
struct Clump {
    places: Vec<Place>,
    lo: P,
    hi: P,
}

/// The first [`KEPT`] pieces of a level row of [`LONG`] pictures or more that are alike, as far apart as each other and [`LOW`], drawn as `accents` says: large enough to be made out.
pub(super) fn first_pieces(figure: &Figure, accents: &Accents) -> Option<Figure> {
    let clumps = clumps(figure)?;
    let (from, pieces, each) = pictures(&clumps)?;
    let kept: Vec<&Clump> = clumps.iter().skip(from).take(each.checked_mul(KEPT.min(pieces))?).collect();
    let (lo, hi) = kept.iter().map(|clump| (clump.lo, clump.hi)).reduce(union)?;
    let longest = (hi.0 - lo.0).max(hi.1 - lo.1);
    let fit = |p: &P| ((p.0 - lo.0) / longest, (p.1 - lo.1) / longest);
    let fitted = |paths: &[Vec<P>]| paths.iter().map(|path| path.iter().map(fit).collect()).collect::<Vec<Vec<P>>>();
    let mut simple = Figure { aspect: ((hi.0 - lo.0) / longest, (hi.1 - lo.1) / longest), pattern: 1, ..Figure::default() };
    for place in kept.iter().flat_map(|clump| &clump.places) {
        match *place {
            Place::Area(at) => {
                let (ring, triangles) = figure.areas.get(at)?;
                let now = simple.areas.len();
                if accents.solid.contains(&at) {
                    simple.accents.solid.push(now);
                }
                if accents.tinted.contains(&at) {
                    simple.accents.tinted.push(now);
                }
                let drawn = accents.outline_of_area(at, ring);
                if !drawn.first().is_some_and(|path| std::ptr::eq(path, ring)) {
                    simple.accents.bridged.push((now, fitted(drawn)));
                }
                let extra = figure.fill_points.get(at).filter(|points| !points.is_empty()).map(|points| points.iter().map(fit).collect());
                simple.areas.push((ring.iter().map(fit).collect(), triangles.clone()));
                simple.fill_points.push(extra.unwrap_or_default());
            }
            Place::Line(at) => {
                let line = figure.lines.get(at)?;
                simple.lines.extend(fitted(accents.outline_of_line(at, line)));
            }
        }
    }
    Some(simple)
}

/// The outlines of `figure` in clumps from left to right, where they stand in a level row that is [`LOW`].
fn clumps(figure: &Figure) -> Option<Vec<Clump>> {
    let count = figure.areas.len().saturating_add(figure.lines.len());
    if !(LONG..=MOST).contains(&count) {
        return None;
    }
    let areas = figure.areas.iter().enumerate().map(|(at, (ring, _))| (Place::Area(at), bounds_of(ring)));
    let lines = figure.lines.iter().enumerate().map(|(at, line)| (Place::Line(at), bounds_of(line)));
    let mut all: Vec<Clump> = areas.chain(lines).filter_map(|(place, own)| own.map(|(lo, hi)| Clump { places: vec![place], lo, hi })).collect();
    let (lo, hi) = all.iter().map(|clump| (clump.lo, clump.hi)).reduce(union)?;
    let (wide, high) = (hi.0 - lo.0, hi.1 - lo.1);
    if high <= 0.0 || high * ROOM > LOW * wide {
        return None;
    }
    all.sort_by(|a, b| a.lo.0.total_cmp(&b.lo.0));
    let mut clumps: Vec<Clump> = Vec::new();
    for one in all {
        match clumps.last_mut().filter(|last| one.lo.0 < last.hi.0 - NEAR * high) {
            Some(last) => {
                (last.lo, last.hi) = union((last.lo, last.hi), (one.lo, one.hi));
                last.places.extend(one.places);
            }
            None => clumps.push(one),
        }
    }
    Some(clumps)
}

/// The place of the first clump of the first picture, how many pictures there are and how many clumps each has, where `clumps` are a row of one picture. A smaller clump at either end is none of it.
fn pictures(clumps: &[Clump]) -> Option<(usize, usize, usize)> {
    let wide = |clump: &Clump| clump.hi.0 - clump.lo.0;
    let is_end = |end: Option<&Clump>, beside: Option<&Clump>| end.zip(beside).is_some_and(|(end, beside)| wide(end) < END * wide(beside));
    let is_chain = is_end(clumps.first(), clumps.get(1)) && is_end(clumps.last(), clumps.iter().nth_back(1));
    let ends = usize::from(is_chain);
    let row = clumps.get(ends..clumps.len().checked_sub(ends)?)?;
    (1..=PARTS)
        .filter(|each| row.len() % each == 0 && row.len() / each >= LONG)
        .find(|each| are_alike(row, *each))
        .map(|each| (ends, row.len() / each, each))
}

/// Whether each clump of `row` is as the one `each` places before it, and all of them stand as far apart.
fn are_alike(row: &[Clump], each: usize) -> bool {
    let (Some(first), Some(next)) = (row.first(), row.get(each)) else { return false };
    let step = next.lo.0 - first.lo.0;
    let Some((lo, hi)) = row.iter().take(each).map(|clump| (clump.lo, clump.hi)).reduce(union) else { return false };
    let high = hi.1 - lo.1;
    let near = |a: f64, b: f64| (a - b).abs() <= NEAR * high;
    let is_next = |(one, other): (&Clump, &Clump)| {
        let (a, b) = ((one.lo, one.hi), (other.lo, other.hi));
        one.places.len() == other.places.len() && near(a.0.0 + step, b.0.0) && near(a.1.0 + step, b.1.0) && near(a.0.1, b.0.1) && near(a.1.1, b.1.1)
    };
    high >= HIGH * (hi.0 - lo.0) && row.iter().zip(row.iter().skip(each)).all(is_next)
}
