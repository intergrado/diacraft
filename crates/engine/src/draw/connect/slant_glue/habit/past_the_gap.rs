//! Two shapes so near each other that no line of their style goes through the gap between them, and two that touch (`docs/commands/connectors.md`, "Shapes very near
//! each other"). The line then takes one bend where one fits, and else it goes round both shapes, out of the one and into the other by the same side.

use super::{Between, Habit, Join, bend, between, facing};
use crate::draw::connect::slant_glue::{Box2, GAP_TOLERANCE, Joint, PageLengths, Sides, side_middle};
use crate::draw::route::spacing::Spacing;
use crate::draw::route::turn::Stand;
use crate::draw::route::{Axis, Dir, dot, sub};
use crate::draw::style::RouteStyle;

/// Two boxes with a small gap or none, and the line with corners between them.
struct Near<'a> {
    style: RouteStyle,
    habit: Habit,
    x: Between,
    y: Between,
    a: Box2,
    b: Box2,
    page: &'a PageLengths,
    spacing: Spacing,
}

impl Near<'_> {
    /// Whether the boxes touch along a stretch of a side.
    fn touches(&self) -> bool {
        let (near, far) = if self.x.gap > self.y.gap { (self.x.gap, self.y.gap) } else { (self.y.gap, self.x.gap) };
        near.abs() <= GAP_TOLERANCE && far < -GAP_TOLERANCE
    }

    fn is_on_a_slant(&self) -> bool {
        self.x.gap >= -GAP_TOLERANCE && self.y.gap >= -GAP_TOLERANCE
    }

    /// Whether the line that joins `sides` goes through the gap between the boxes. On a page with a color scheme its last leg is there as long as a line asks for past its turn, or longer. On any other
    /// a line between boxes that share a stretch halves its turn twice at the most, but for a flowchart's and an organization chart's.
    fn goes_through(&self, sides: &Sides) -> bool {
        let turning = self.spacing.turning_on_page(self.style);
        let lengths = self.spacing.lengths(Some(&turning));
        let way = sides.begin;
        let (along, across) = if way.horizontal() { (self.x, self.y) } else { (self.y, self.x) };
        let last = match sides.joint {
            Joint::Bend | Joint::Slant | Joint::Round => return true,
            Joint::InLine | Joint::Stretch => return self.page.has_room_for_a_leg(way.axis(), along.gap),
            Joint::FiveLegs if matches!(self.style, RouteStyle::Simple(_)) => lengths.standoff(way),
            Joint::FiveLegs => lengths.standoff(way) * lengths.share_between(across.toward, across.gap),
            Joint::Z => {
                let halves_on = matches!(self.style, RouteStyle::Flowchart(_) | RouteStyle::OrgChart(_)) || self.is_on_a_slant();
                if along.gap <= GAP_TOLERANCE || !(self.spacing.has_scheme() || halves_on || lengths.has_room_halved(way, along.gap)) {
                    return false;
                }
                turning.last_leg(way, along.gap, Stand::between([self.a, self.b], way.axis()), &lengths)
            }
        };
        !self.spacing.has_scheme() || last >= self.page.leg_along(way.axis()) - GAP_TOLERANCE
    }

    /// The sides of a line that does not go through the gap: the one bend that fits, and else, for boxes on a slant, the one that goes across the flow first, and for any others the way round them.
    fn past(&self) -> Sides {
        // Nothing was read of boxes between 9.8 and 15.4 mm apart up and down.
        let is_far_up = self.y.gap >= self.page.pitch.1 - GAP_TOLERANCE;
        if matches!(self.style, RouteStyle::Simple(flow) if flow.way().horizontal()) && self.is_on_a_slant() && is_far_up {
            return facing(self.y, Joint::Z);
        }
        let bends = self.bends();
        self.the_one_that_fits(bends).unwrap_or_else(|| if self.is_on_a_slant() { bends[0] } else { self.round() })
    }

    /// The two ways to join the boxes with one bend, the one that goes across the flow first before the other.
    fn bends(&self) -> [Sides; 2] {
        let (x, y) = (self.x, self.y);
        let is_level_first = match self.habit {
            Habit::Along { flow, .. } => flow == Axis::Y,
            Habit::First(first) => first == Axis::X,
            _ => !(x.toward == Dir::Left && y.toward == Dir::Up),
        };
        if is_level_first { [bend(x, y), bend(y, x)] } else { [bend(y, x), bend(x, y)] }
    }

    /// The one of `bends` whose two legs are both as long as a line asks for past its turn: of two such the shorter one, and of two as long the first.
    fn the_one_that_fits(&self, bends: [Sides; 2]) -> Option<Sides> {
        let fitting = bends.into_iter().filter_map(|sides| {
            let way = sub(side_middle(self.b, sides.end), side_middle(self.a, sides.begin));
            let (first, last) = (dot(way, sides.begin.vector()), dot(way, sides.end.opposite().vector()));
            let fits = |leg: f64, way: Dir| leg >= self.page.leg_along(way.axis()) - GAP_TOLERANCE;
            (fits(first, sides.begin) && fits(last, sides.end)).then_some((first + last, sides))
        });
        fitting.reduce(|one, other| if other.0 < one.0 - GAP_TOLERANCE { other } else { one }).map(|(_, sides)| sides)
    }

    /// Both ends on one side, across the gap. For a line that goes by where the shapes stand and for an organization chart's it is the side with the shorter first leg, and for any other the one where
    /// the first and the last leg together are shorter. Where the two are alike it is the top, or the right.
    fn round(&self) -> Sides {
        let by_first = matches!(self.style, RouteStyle::RightAngle | RouteStyle::OrgChart(_));
        let price = |way: Dir| {
            let (first, last) = legs_past(self.style, way, (self.a, self.b), &self.spacing);
            if by_first { first } else { first + last }
        };
        let (one, other) = if self.x.gap > self.y.gap { (Dir::Up, Dir::Down) } else { (Dir::Right, Dir::Left) };
        let way = if price(one) <= price(other) + GAP_TOLERANCE { one } else { other };
        Sides { begin: way, end: way, joint: Joint::Round }
    }
}

/// How a line routed by `style` joins box `a`, its begin's, and box `b`, its end's: as [`Habit::join`] has it, or past a gap that is too short for that. `points` says of each whether its shape has a
/// connection point, and `page` has the lengths of the page. `None` for boxes that overlap or touch at a corner, and for numbers that are not ones.
pub(crate) fn join_by_style(style: RouteStyle, a: Box2, b: Box2, points: [bool; 2], page: &PageLengths) -> Option<Join> {
    let habit = Habit::of(style);
    let joined = habit.join(a, b, points, page);
    let has_corners = !matches!(habit, Habit::Corners | Habit::Centres | Habit::Along { joint: Joint::Slant, .. });
    let Some(spacing) = page.spacing.filter(|_| has_corners) else { return joined };
    let near = Near { style, habit, x: between(a, b, Axis::X)?, y: between(a, b, Axis::Y)?, a, b, page, spacing };
    match joined {
        Some(Join::Sides(sides)) if !near.goes_through(&sides) => Some(Join::Sides(near.past())),
        None if near.touches() => Some(Join::Sides(near.past())),
        joined => joined,
    }
}

/// How long the first and the last leg are of the line routed by `style` that goes round boxes `a` and `b`, out of both by the side `way`, measured from their sides ([`Joint::Round`]): the far leg
/// stands half the space between shapes off the box that sticks out more. With a simple style it stands that far off the second box where that leaves the first leg the page's Connector to shape.
/// `None` for a line that nobody routes.
pub(crate) fn legs_round(style: RouteStyle, way: Dir, (a, b): (Box2, Box2), page: &PageLengths) -> Option<(f64, f64)> {
    page.spacing.map(|spacing| legs_past(style, way, (a, b), &spacing))
}

fn legs_past(style: RouteStyle, way: Dir, (a, b): (Box2, Box2), spacing: &Spacing) -> (f64, f64) {
    let out = spacing.lengths(Some(&spacing.turning_on_page(style))).standoff(way);
    // How far the second box sticks out past the first.
    let past = dot(sub(side_middle(b, way), side_middle(a, way)), way.vector());
    let is_simple = matches!(style, RouteStyle::Simple(_) | RouteStyle::SimpleLevelFirst | RouteStyle::SimpleUprightFirst);
    let first = if is_simple && past + out >= spacing.own_leg(way.axis()) - GAP_TOLERANCE { past + out } else { past.max(0.0) + out };
    (first, first - past)
}

#[cfg(kani)]
#[path = "../../../../../../../kani-tests/crates/engine/src/draw/connect/slant_glue/habit/past_the_gap/kani_proofs.rs"]
mod kani_proofs;
