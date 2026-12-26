//! The rooms of a page: their sides near the shapes an edit moved, and the drawing of a room that holds doors, windows or openings.
//!
//! **The drawing.** An opening whose pin lies in the band of a side and whose frame runs along it leaves out what the room draws across its width, on the outside line and on the inside
//! one, and the room closes its band at the two edges, as a wall does. Openings side by side leave one gap. What is written is the room's own `Geometry` ([`write_outline`] with
//! [`Aside::Unstroked`]), only while an opening is there: without one the room holds what it held before and draws its master's figure. **A room's band is not joined** with the walls'
//! or with another room's.

use std::collections::{BTreeSet, HashMap};

use diacraft_doc::{Document, Shape, ShapeRef, SheetRef};
use kurbo::BezPath;

use super::Kind;
use super::kinds::on_page;
use super::sides::sides_of;
use super::walls::{Aside, Band, MAX_PIECES, MAX_WALLS, NEAR, Opening, Outline, bands, cut, gaps, inherited, openings, write_outline};
use crate::draw::{Problem, Reader};

/// The places of the page an edit is about, by how far right they are, so that a room finds the ones near it without a look at each.
struct Places(Vec<(P, usize)>);

type P = (f64, f64);

impl Places {
    fn of(points: impl IntoIterator<Item = P>) -> Places {
        let mut places: Vec<(P, usize)> =
            points.into_iter().enumerate().filter(|(_, p)| p.0.is_finite() && p.1.is_finite()).map(|(n, p)| (p, n)).collect();
        places.sort_by(|(a, _), (b, _)| a.0.total_cmp(&b.0));
        Places(places)
    }

    /// The numbers of the places in the box from `low` to `high`.
    fn within(&self, low: P, high: P) -> impl Iterator<Item = usize> {
        let from = self.0.partition_point(|(p, _)| p.0 < low.0);
        self.0.iter().skip(from).take_while(move |(p, _)| p.0 <= high.0).filter(move |(p, _)| p.1 >= low.1 && p.1 <= high.1).map(|(_, n)| *n)
    }
}

/// The box on the page of the shape at `at`, `more` of its larger side wider all round.
fn box_of(reader: &Reader<'_>, at: &ShapeRef, more: f64) -> (P, P) {
    let corners = reader.corners(at);
    let edge = |pick: fn(f64, f64) -> f64, start: f64| corners.iter().fold((start, start), |(x, y), p| (pick(x, p.0), pick(y, p.1)));
    let (low, high) = (edge(f64::min, f64::INFINITY), edge(f64::max, f64::NEG_INFINITY));
    let grow = (high.0 - low.0).max(high.1 - low.1) * more;
    ((low.0 - grow, low.1 - grow), (high.0 + grow, high.1 + grow))
}

/// The bands a shape may sit in: the page's walls, then the sides of its rooms, at most [`MAX_WALLS`] in all. With `pins`, the places of the shapes asked about, no room is read that is
/// near none of them.
pub(super) fn holders(doc: &Document, page: u32, masters: &HashMap<u32, Kind>, pins: Option<&[P]>) -> Vec<Band> {
    let mut found = bands(doc, page, masters);
    let reader = Reader::new(doc);
    let places = pins.map(|pins| Places::of(pins.iter().copied()));
    for (at, room) in rooms(doc, page, masters) {
        // A side takes a shape within a few thicknesses of its band, and no band is thicker than half its room.
        let (low, high) = box_of(&reader, &at, 1.5);
        if places.as_ref().is_some_and(|places| places.within(low, high).next().is_none()) {
            continue;
        }
        let sides = sides_of(&reader, room.id, &at, &inherited(doc, &at));
        if found.len().saturating_add(sides.len()) > MAX_WALLS {
            break;
        }
        found.extend(sides);
    }
    found
}

/// The rooms on the top level of `page`.
fn rooms<'a>(doc: &'a Document, page: u32, masters: &HashMap<u32, Kind>) -> impl Iterator<Item = (ShapeRef, &'a Shape)> {
    on_page(doc, page, masters).into_iter().filter(|(_, _, kind)| *kind == Kind::Room).map(|(at, shape, _)| (at, &**shape))
}

/// Draws the rooms of `page` again: each with the gaps of the openings on its sides, or as its master does with none.
pub(super) fn redraw(doc: &mut Document, page: u32, masters: &HashMap<u32, Kind>) -> Result<(), Problem> {
    let mut drawn: Vec<(ShapeRef, Outline)> = Vec::new();
    {
        let reader = Reader::new(doc);
        let open = openings(&reader, page, masters);
        let places = Places::of(open.iter().map(|(_, pose, _)| pose.pin));
        let mut worked = 0_usize;
        for (at, room) in rooms(doc, page, masters) {
            let figure = inherited(doc, &at);
            let (more, opened) = (draws_more(room, &figure), is_set_aside(room, &figure));
            // A figure somebody added to is theirs: the room holds its doors and is not drawn again.
            if more && !opened {
                continue;
            }
            let (low, high) = box_of(&reader, &at, 0.0);
            let near: Vec<Opening> = places.within(low, high).filter_map(|n| open.get(n).copied()).collect();
            if near.is_empty() {
                if more {
                    drawn.push((at, None));
                }
                continue;
            }
            let sides = sides_of(&reader, room.id, &at, &figure);
            worked = worked.saturating_add(sides.len());
            if worked > MAX_WALLS {
                break;
            }
            if !sides.is_empty() {
                let pieces = outline(&sides, &near);
                drawn.push((at, pieces));
            }
        }
        crate::tally::draw::walls_worked_out(worked);
    }
    for (at, pieces) in drawn {
        write_outline(doc, page, &at, pieces.as_deref(), Aside::Unstroked)?;
    }
    Ok(())
}

/// Whether the room holds a `Geometry` section that is none of its master's: the outline [`redraw`] gave it, or somebody's own.
fn draws_more(room: &Shape, figure: &BTreeSet<u32>) -> bool {
    room.sheet.sections.iter().any(|s| s.name.as_str() == "Geometry" && s.ix.is_some_and(|ix| !figure.contains(&ix)))
}

/// Whether the room's own flags set each section of its master's figure aside, as [`redraw`] does.
fn is_set_aside(room: &Shape, figure: &BTreeSet<u32>) -> bool {
    figure.iter().all(|ix| {
        let held = room.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry" && s.ix == Some(*ix));
        held.is_some_and(|s| {
            ["NoLine", "NoShow"].iter().any(|flag| s.cells.get(*flag).and_then(|cell| cell.value.as_ref()).is_some_and(|v| v.number() == Some(1.0)))
        })
    })
}

/// The stretches a room with the sides `sides` draws, in its frame: its outside line, its inside line and the ends of its band at each gap. `None` where no opening lies on a side, and past
/// [`MAX_PIECES`] stretches: the master's figure.
fn outline(sides: &[Band], open: &[Opening]) -> Outline {
    let mut lines: [Vec<(P, P)>; 2] = [Vec::new(), Vec::new()];
    let mut ends: Vec<(P, P)> = Vec::new();
    for band in sides {
        let side = band.side.as_ref()?;
        let gaps = joined(band, open);
        for ((line, (low, high)), y) in lines.iter_mut().zip(side.stretches()).zip([0.0, band.thickness]) {
            let left = cut(vec![((low, y), (high, y))], gaps.iter().copied())?;
            line.extend(left.into_iter().map(|(p, q)| (side.to_room(p), side.to_room(q))));
        }
        ends.extend(gaps.iter().flat_map(|(low, high)| [*low, *high]).map(|x| (side.to_room((x, 0.0)), side.to_room((x, band.thickness)))));
        if lines.iter().map(Vec::len).sum::<usize>().saturating_add(ends.len()) > MAX_PIECES {
            return None;
        }
    }
    let [mut all, inside] = lines;
    let opened = !ends.is_empty();
    all.extend(inside);
    all.extend(ends);
    opened.then_some(all)
}

/// The gaps the openings leave in a side, from its begin to its end, those that touch as one.
fn joined(side: &Band, open: &[Opening]) -> Vec<(f64, f64)> {
    let mut found: Vec<(f64, f64)> =
        gaps(side, open).into_iter().map(|(low, high)| (low.max(0.0), high.min(side.length))).filter(|(low, high)| high - low > NEAR).collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f64, f64)> = Vec::with_capacity(found.len());
    for (low, high) in found {
        match out.last_mut() {
            Some(last) if low <= last.1 + NEAR => last.1 = last.1.max(high),
            _ => out.push((low, high)),
        }
    }
    out
}

/// The bands of the page's rooms on the page, each its outside line and its inside one (what they fill is what lies between, by the odd crossings), while `most` sides are not passed.
pub(super) fn band_paths(doc: &Document, page: u32, masters: &HashMap<u32, Kind>, most: usize) -> Vec<BezPath> {
    let reader = Reader::new(doc);
    let mut left = most;
    let mut out = Vec::new();
    for (at, room) in rooms(doc, page, masters) {
        let sides = sides_of(&reader, room.id, &at, &inherited(doc, &at));
        let Some(rest) = left.checked_sub(sides.len()) else { break };
        left = rest;
        let pose = reader.pose(&SheetRef::Shape(at));
        let mut path = BezPath::new();
        for line in [0, 1] {
            for (n, band) in sides.iter().enumerate() {
                let Some((side, [outside, inside])) = band.side.as_ref().map(|side| (side, side.stretches())) else { continue };
                let corner = pose.up(side.to_room(if line == 0 { (outside.0, 0.0) } else { (inside.0, band.thickness) }));
                if n == 0 { path.move_to(corner) } else { path.line_to(corner) }
            }
            if !sides.is_empty() {
                path.close_path();
            }
        }
        if !sides.is_empty() {
            out.push(path);
        }
    }
    out
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/floorplan/rooms/tests.rs"]
mod tests;
