//! The line of a connector whose two ends are on the whole of two shapes, by its routing style (`docs/commands/connectors.md`, "The sides by routing style").

use diacraft_doc::ShapeRef;

use super::EndFacts;
use super::five_legs::five_legs;
use super::one_side::one_side;
use crate::draw::glue::{AT_POINT, from_odg};
use crate::draw::read::Reader;
use crate::draw::route::step_back::step_back;
use crate::draw::route::{Dir, Lengths, P, dot, sub};
use crate::draw::route_clear::Quad;
use crate::draw::slant_glue::{
    Box2, Habit, Join, Joint, PageLengths, Sides, bends_between, join_by_style, legs_round, side_at, side_middle, square_box,
};
use crate::draw::style::RouteStyle;

/// The line between two ends that stand on the sides their style takes.
#[derive(Clone, Copy, Debug)]
pub(super) struct WholeLine {
    /// The ways out of the two shapes in the frame of the connector's parent.
    pub(super) ways: [Dir; 2],
    pub(super) joint: Joint,
    /// The line turns once between two shapes side by side of which one has connection points: before a last leg that would be too short it steps back (`route/step_back.rs`).
    steps_back: bool,
    /// The leg between the two shapes of a line of five legs stands in the middle of the room between them.
    is_half_way: bool,
    /// How long the first leg is of a line that goes round the two shapes.
    out: f64,
}

impl WholeLine {
    /// The corners of the line from `begin` to `end`, whose shapes have the boxes `quads`, where it is one that its two ends and the ways out of them do not tell: one that steps back, one of five legs,
    /// and one that goes round the two shapes. `None` for every other line.
    pub(super) fn corners(&self, ends: [P; 2], quads: [Option<&Quad>; 2], lengths: &Lengths) -> Option<Vec<P>> {
        match self.joint {
            Joint::Bend if self.steps_back => step_back(ends, self.ways, quads, lengths),
            Joint::FiveLegs => five_legs(ends, self.ways[0], [quads[0]?, quads[1]?], self.is_half_way, lengths),
            Joint::Round => Some(one_side(ends, self.ways[0], quads[0]?, self.out)),
            _ => None,
        }
    }
}

/// The line of connector `at` of a page with the lengths `page`, routed by `route`, whose begin and end are `ends`, each its place (in the frame of its parent) and what the route knows of it. `None` where an end is not on
/// the whole of a shape or does not stand where the table puts it, for boxes the table says nothing of, and for a connector of an `.odg` drawing: its route then goes by its two ends alone.
pub(super) fn whole_line(
    reader: &Reader<'_>,
    page: &PageLengths,
    (at, route): (&ShapeRef, RouteStyle),
    ends: [(P, &EndFacts); 2],
) -> Option<WholeLine> {
    let [(begin, from), (end, to)] = ends;
    if !(from.whole && to.whole) || from_odg(reader, at) {
        return None;
    }
    let in_group = at.path.len() > 1;
    let on_page = |p: P| if in_group { reader.parent_to_page(at, p) } else { p };
    let square = |facts: &EndFacts| facts.quad.and_then(|quad| square_box(quad.map(on_page)));
    let (a, b) = (square(from)?, square(to)?);
    let habit = Habit::of(route);
    let by_place = habit == Habit::ByPlace;
    let is_taken = |sides: &Sides| {
        let in_the_middle = by_place && sides.joint != Joint::Round;
        stands(on_page(begin), (a, sides.begin), from.has_points, in_the_middle) && stands(on_page(end), (b, sides.end), to.has_points, in_the_middle)
    };
    let points = [from.has_points, to.has_points];
    let sides_of = |join| if let Some(Join::Sides(sides)) = join { Some(sides) } else { None };
    // By place two shapes side by side are joined by the sides that face each other or by one bend, which the ends tell. A line whose ends stand as if the gap had room for it goes through the gap.
    let bends = if by_place { bends_between(a, b, page) } else { None };
    let is_bend = |sides: &Sides| bends.is_some_and(|bends| bends.contains(sides));
    let tried = [
        sides_of(join_by_style(route, a, b, points, page)),
        bends.map(|bends| bends[0]),
        bends.map(|bends| bends[1]),
        sides_of(habit.join(a, b, points, page)),
    ];
    let sides = tried.into_iter().flatten().find(is_taken)?;
    let ways = [sides.begin, sides.end].map(|way| if in_group { way.in_frame(|v| reader.vector_from_page(at, v)) } else { way });
    Some(WholeLine {
        ways,
        joint: sides.joint,
        steps_back: is_bend(&sides) && points != [false, false],
        is_half_way: matches!(route, RouteStyle::Simple(_)),
        out: legs_round(route, sides.begin, (a, b), page).map_or(0.0, |(first, _)| first),
    })
}

/// Whether an end at `at` stands where the table puts it on side `side` of box `of`: on that side of a shape with points ([`side_at`]); on one with none at the middle of the side, or, for a
/// line whose style names the sides itself, on the way from the middle of the box to it, where the outline may lie inside the box: `in_the_middle` says which.
fn stands(at: P, (of, side): (Box2, Dir), has_points: bool, in_the_middle: bool) -> bool {
    let middle = side_middle(of, side);
    let off = sub(at, middle);
    let (along, across) = if side.horizontal() { (off.0.abs(), off.1.abs()) } else { (off.1.abs(), off.0.abs()) };
    let (on_side, on_axis) = (along < AT_POINT, across < AT_POINT);
    if has_points {
        return side_at(of, at) == Some(side);
    }
    if in_the_middle {
        on_side && on_axis
    } else {
        on_axis && dot(sub(at, side_middle(of, side.opposite())), side.vector()) > dot(sub(middle, at), side.vector())
    }
}
