//! The lines between two shapes side by side that turn once, and those between a shape with connection points and one with none (`docs/commands/connectors.md`,
//! "On a slant or side by side").
//!
//! An end on a shape with no point stands where the line meets the outline that the shape draws, and it slides along the side: to the height of the other end's point, or to the middle of the
//! part of the side that the other box does not cover.

use super::on_outline::{Edge, Work, exit, straight_leg};
use super::share::first_of;
use super::side_by_side::SideBySide;
use super::side_points::{on_side_of, shortest_pair};
use super::{LINED_UP, NEAR, P, PageLengths, Sides, Whole, side_middle};
use crate::draw::read::{ConnectionPoint, Reader};
use crate::draw::route::Dir;

/// How far to each side of a point the leg from it is looked for, in drawing units: past the rounding of a point at the edge of the other box ([`LINED_UP`]), where the line meets a round corner at
/// its foot.
const THIN: f64 = 2.0 * LINED_UP;

/// The two shapes, the begin's first.
pub(super) struct Pair<'a, 'd> {
    pub(super) reader: &'a Reader<'d>,
    pub(super) ends: [Whole<'a>; 2],
    pub(super) points: [&'a [ConnectionPoint]; 2],
    pub(super) edges: [Edge<'a>; 2],
    /// Whether each has a connection point that an end may stand on.
    pub(super) offers: [bool; 2],
    pub(super) beside: SideBySide,
    pub(super) page: PageLengths,
}

impl Pair<'_, '_> {
    /// The places of the two ends of a line that turns once, or goes straight from the point of the one shape into the outline of the other. `None` for every other line, which joins the two
    /// sides that face each other.
    pub(super) fn places(&self) -> Option<(P, P)> {
        match self.offers {
            [false, false] => self.between_outlines(),
            [true, true] => self.between_points(),
            _ => self.to_the_point().or_else(|| self.past_the_edge()),
        }
    }

    /// The straight leg between a shape with points and one with none, from the point of the side that faces the other shape into the outline of that one, as long as a point lies over its box.
    /// `None` for other shapes, where no point does or the outline is not there, and for shapes too near each other for a leg between them.
    pub(super) fn to_the_point(&self) -> Option<(P, P)> {
        if !self.page.has_room_for_a_leg(self.beside.toward.axis(), self.beside.gap()) {
            return None;
        }
        let from = match self.offers {
            [true, false] => 0,
            [false, true] => 1,
            _ => return None,
        };
        let over = self.over_the_other(from);
        if over.is_empty() { None } else { self.level_with(from, &over) }
    }

    /// Two shapes with no point that share too short a stretch: one bend, out of the part of the begin's side that the other box does not cover, where the begin leaves by the side that faces that
    /// box, and else out of the middle of its side. `None` where one box lies whole within the stretch of the other.
    fn between_outlines(&self) -> Option<(P, P)> {
        let beside = self.beside.shares_too_little().then_some(&self.beside)?;
        let free = self.uncovered(0)?;
        beside.bends(&self.page).into_iter().find_map(|sides| {
            let begin = if sides.begin == self.facing(0) { free } else { self.at_the_middle(0, sides.begin)? };
            let end = self.at_the_middle(1, sides.end)?;
            (beside.along((begin, end)) > NEAR).then_some((begin, end))
        })
    }

    /// Two shapes with points: the first bend whose shorter leg is as long as the page asks for, and where neither one has such a leg, the first with a leg at all where the shapes share too short a
    /// stretch. The leg is measured between the middles of the two sides, as if every point stood there: a point by a corner makes no bend between shapes that are level. Where the
    /// shapes share a long enough stretch it has to be as long between the two points too, and else the line that would end short of its point steps back.
    fn between_points(&self) -> Option<(P, P)> {
        let beside = &self.beside;
        let least = self.page.leg_along(beside.aslant.axis()) - LINED_UP;
        let bends = beside.bends(&self.page).map(|sides| {
            let (p, q) = beside.middles(sides);
            shortest_pair([&self.on(0, sides.begin), &self.on(1, sides.end)], [p, q]).map(|pair| (pair, beside.along((p, q))))
        });
        let long = bends.iter().flatten().find(|(pair, leg)| *leg >= least && (beside.shares_too_little() || beside.along(*pair) >= least));
        let short = || bends.iter().flatten().find(|(_, leg)| beside.shares_too_little() && *leg > NEAR);
        long.or_else(short).map(|(pair, _)| *pair)
    }

    /// The points of shape `from` on the side that faces the other shape, those that lie over the other box or at its edge, on the shared axis.
    fn over_the_other(&self, from: usize) -> Vec<P> {
        let (lo, hi) = self.ends[1 - from].in_box;
        let side = self.facing(from);
        let across = |p: P| if side.horizontal() { p.1 } else { p.0 };
        let mut places = self.on(from, side);
        places.retain(|p| across(*p) >= across(lo) - LINED_UP && across(*p) <= across(hi) + LINED_UP);
        places
    }

    /// The straight leg from the one of `over`, points of shape `from`, that is nearest the middle of its side into the outline of the other shape. `None` where the outline is not there.
    fn level_with(&self, from: usize, over: &[P]) -> Option<(P, P)> {
        let (of, into, side) = (self.ends[from].in_box, self.ends[1 - from].in_box, self.facing(from));
        let middle = side_middle(of, side);
        let (at, _) = shortest_pair([over, &[middle]], [middle; 2])?;
        // The leg runs along the middle of the stretch that a box as thin as the point shares with the other one.
        let (lo, hi) = of;
        let thin = if side.horizontal() { ((lo.0, at.1 - THIN), (hi.0, at.1 + THIN)) } else { ((at.0 - THIN, lo.1), (at.0 + THIN, hi.1)) };
        let (_, end) = straight_leg(thin, into, [Edge::Box, self.edges[1 - from]], &mut Work::default())?;
        Some(in_order(from, at, if side.horizontal() { (end.0, at.1) } else { (at.0, end.1) }))
    }

    /// The one bend between a shape with points, of which none on the side that faces the other shape lies over that one, and a shape with none: by the sides that two shapes with points take,
    /// the end on the shape with none in the middle of the part of its side that the other box does not cover. Where the nearest point stands less than the page's least leg past
    /// the edge, the line goes across the page first if its leg at the corner is that long, and else up or down first. `None` where a point does lie over the other shape, and where the corner has
    /// no room for that leg beside a shape that stands whole within the stretch of the other.
    fn past_the_edge(&self) -> Option<(P, P)> {
        let beside = &self.beside;
        let past = self.past(usize::from(!self.offers[0]));
        let least = self.page.leg_along(beside.aslant.axis()) - LINED_UP;
        if past <= LINED_UP || (past < least && beside.is_whole()) {
            return None;
        }
        let placed = |sides: Sides, leg: f64| {
            let (p, q) = beside.middles(sides);
            shortest_pair([&self.on_or_slid(0, sides.begin), &self.on_or_slid(1, sides.end)], [p, q]).filter(|pair| beside.along(*pair) >= leg)
        };
        let bends = beside.bends(&self.page);
        if past < least {
            let [across, up] = if bends[0].begin.horizontal() { bends } else { [bends[1], bends[0]] };
            return placed(across, least).or_else(|| placed(up, NEAR)).or_else(|| placed(across, NEAR));
        }
        bends.into_iter().find_map(|sides| placed(sides, NEAR))
    }

    /// How far past the edge of the other box the nearest point of shape `from` on the side that faces that box stands, on the shared axis: nothing or less for one that lies over it, and no end of
    /// it for a shape with no point there.
    fn past(&self, from: usize) -> f64 {
        let ((lo, hi), side) = (self.ends[1 - from].in_box, self.facing(from));
        let across = |p: P| if side.horizontal() { p.1 } else { p.0 };
        self.on(from, side).into_iter().map(|p| (across(lo) - across(p)).max(across(p) - across(hi))).fold(f64::INFINITY, f64::min)
    }

    /// The connection points of shape `end` on side `side`, or the one place of a shape with none: in the middle of the part of the side that the other box does not cover.
    fn on_or_slid(&self, end: usize, side: Dir) -> Vec<P> {
        if self.offers[end] {
            return self.on(end, side);
        }
        let place = if side == self.facing(end) { self.uncovered(end) } else { self.at_the_middle(end, side) };
        place.into_iter().collect()
    }

    /// The side of shape `end` that faces the other one.
    fn facing(&self, end: usize) -> Dir {
        if end == 0 { self.beside.toward } else { self.beside.toward.opposite() }
    }

    /// The connection points of shape `end` on side `side`.
    fn on(&self, end: usize, side: Dir) -> Vec<P> {
        on_side_of(self.reader, &self.ends[end], first_of(self.points[end]), side)
    }

    /// The place on the outline of shape `end` at the middle of side `side`.
    fn at_the_middle(&self, end: usize, side: Dir) -> Option<P> {
        let of = self.ends[end].in_box;
        exit(self.edges[end], of, (((of.0.0 + of.1.0) / 2.0, (of.0.1 + of.1.1) / 2.0), side_middle(of, side)))
    }

    /// The place on the outline of shape `end` in the middle of the part of the side facing the other shape that the other box does not cover, along the leg that leaves it there. `None` where
    /// one box lies whole within the stretch of the other.
    fn uncovered(&self, end: usize) -> Option<P> {
        let of = self.ends[end].in_box;
        let beside = if end == 0 { self.beside } else { SideBySide::of(of, self.ends[0].in_box)? };
        let at = beside.uncovered()?;
        let middle = ((of.0.0 + of.1.0) / 2.0, (of.0.1 + of.1.1) / 2.0);
        exit(self.edges[end], of, (if beside.toward.horizontal() { (middle.0, at.1) } else { (at.0, middle.1) }, at))
    }
}

/// The begin's place and the end's, of a place on shape `from` and one on the other.
fn in_order(from: usize, on_it: P, on_other: P) -> (P, P) {
    if from == 0 { (on_it, on_other) } else { (on_other, on_it) }
}
