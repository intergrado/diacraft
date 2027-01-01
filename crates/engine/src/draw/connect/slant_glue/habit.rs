//! The table: which sides of two boxes a line glued to the whole of both takes, and how it runs between them, by its routing style (`docs/commands/connectors.md`, "The
//! sides by routing style"). [`Habit::of`] is the table, a row for each family of styles, and [`Habit::join`] reads it for two boxes. The ends are put there by `glue/whole.rs`, and the
//! route is made by it in `connectors/whole_line.rs`. Where the gap between the two boxes is too short for that, `habit/past_the_gap.rs` has the sides.

mod past_the_gap;

pub(crate) use past_the_gap::{join_by_style, legs_round};

use super::side_by_side::SideBySide;
use super::{Box2, GAP_TOLERANCE, Joint, LINED_UP, NEAR, PageLengths, Sides, gap, share_sides, slant_sides};
use crate::draw::route::{Axis, Dir, P};
use crate::draw::style::{Flow, RouteStyle};

/// A box and a free place, or two free places, nearer each other than this on both axes, in inches on paper, are joined with the upright leg first.
const CLOSE: f64 = 0.25;

/// A box and a free place, or two free places, apart up and down by more than this, in inches on paper, are joined with the upright leg first.
const SIDE_GAP: f64 = 0.375;

/// What the lines of one family of routing styles do between two boxes. The way a flow runs, down or up, right or left, does not count: only its axis does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Habit {
    /// By where the two boxes stand: for boxes on a slant, for boxes side by side.
    ByPlace,
    /// Between the two sides that face each other along the flow, wherever the boxes stand, and between the two that face each other across it where the boxes are not apart along it.
    Along {
        flow: Axis,
        /// The line between the two sides.
        joint: Joint,
        /// Two shapes with no connection point that share a stretch of the flow's axis are joined by one leg through its middle.
        through: bool,
        /// Boxes close together along the flow ([`PageLengths::is_close`]) count as not apart along it.
        by_leg: bool,
        /// The line between boxes that are not apart along the flow and share no stretch of its axis, or too short a one: one bend out along the flow into the near side of the other, five legs
        /// between the two sides that face each other along the flow, or `joint` between the two that face each other across it.
        beside: Joint,
    },
    /// One bend between boxes on a slant, the first leg along this axis.
    First(Axis),
    /// From the corner of each box to the nearest corner of the other.
    Corners,
    /// Along the line between the two middles.
    Centres,
}

/// How a line joins two boxes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Join {
    /// From a side of the one to a side of the other.
    Sides(Sides),
    /// From the corner of the one to the corner of the other that is nearest it.
    Corners,
    /// From middle to middle, cut at the two outlines.
    Centres,
}

/// Two boxes along one axis.
#[derive(Clone, Copy, Debug)]
struct Between {
    /// The gap between them: 0 where they touch, and less where they share a stretch.
    gap: f64,
    /// The way from the middle of the first to the middle of the second.
    toward: Dir,
    /// Whether the two middles are level on this axis.
    lined_up: bool,
}

impl Habit {
    /// The row of the table for `style`.
    pub(crate) fn of(style: RouteStyle) -> Habit {
        let along = |flow: Flow, joint, (through, by_leg), beside| {
            let flow = if flow.way().horizontal() { Axis::X } else { Axis::Y };
            Habit::Along { flow, joint, through, by_leg, beside }
        };
        match style {
            RouteStyle::RightAngle | RouteStyle::Network => Habit::ByPlace,
            RouteStyle::Flowchart(flow) => along(flow, Joint::Z, (true, true), Joint::Bend),
            RouteStyle::OrgChart(flow) => along(flow, Joint::Z, (true, true), Joint::FiveLegs),
            RouteStyle::Tree(flow) => along(flow, Joint::Slant, (false, false), Joint::Slant),
            RouteStyle::Simple(flow) => along(flow, Joint::Z, (false, false), Joint::FiveLegs),
            RouteStyle::SimpleLevelFirst => Habit::First(Axis::X),
            RouteStyle::SimpleUprightFirst => Habit::First(Axis::Y),
            RouteStyle::Straight => Habit::Corners,
            RouteStyle::CentreToCentre => Habit::Centres,
        }
    }

    /// How a line joins box `a`, its begin's, and box `b`, its end's. `points` says of each whether its shape has a connection point, and `page` has the lengths
    /// of the page. `None` for boxes that overlap or touch at a corner, which keep the nearest places, and for numbers that are not ones.
    pub(crate) fn join(self, a: Box2, b: Box2, points: [bool; 2], page: &PageLengths) -> Option<Join> {
        let (x, y) = (between(a, b, Axis::X)?, between(a, b, Axis::Y)?);
        if x.gap <= NEAR && y.gap <= NEAR {
            return None;
        }
        // Apart on both axes, or apart on one and touching on the other.
        let on_a_slant = x.gap >= -NEAR && y.gap >= -NEAR;
        // The axis they are apart on and the other one, for boxes that share a stretch.
        let (apart, shared) = if x.gap > NEAR { (x, y) } else { (y, x) };
        // Whether the boxes share too short a stretch for a line that does not turn.
        let is_short = SideBySide::of(a, b).is_some_and(|beside| beside.shares_too_little());
        let sides = match self {
            Habit::Centres => return Some(Join::Centres),
            Habit::Corners if on_a_slant => return Some(Join::Corners),
            Habit::Corners if points == [false, false] => facing(apart, Joint::Stretch),
            Habit::Corners => facing(apart, in_line_or(shared, Joint::Slant)),
            Habit::ByPlace => slant_sides(a, b, page).or_else(|| share_sides(a, b, points))?,
            Habit::First(axis) if on_a_slant || is_short => {
                if axis == Axis::X {
                    bend(x, y)
                } else {
                    bend(y, x)
                }
            }
            Habit::First(_) => facing(apart, in_line_or(shared, Joint::Z)),
            Habit::Along { flow, joint, through, by_leg, beside } => {
                let (along, across) = if flow == Axis::X { (x, y) } else { (y, x) };
                let shares = |axis: Between| axis.gap < -NEAR && !is_short;
                let is_apart = if by_leg { !page.is_close(flow, along.gap) } else { along.gap > NEAR };
                if shares(across) || is_apart {
                    facing(along, in_line_or(across, joint))
                } else if shares(along) {
                    facing(across, if through && points == [false, false] { Joint::Stretch } else { in_line_or(along, joint) })
                } else {
                    match beside {
                        Joint::Bend => bend(along, across),
                        Joint::FiveLegs if across.gap > NEAR => facing(along, Joint::FiveLegs),
                        Joint::FiveLegs => facing(along, joint),
                        _ => facing(across, in_line_or(along, joint)),
                    }
                }
            }
        };
        Some(Join::Sides(sides))
    }

    /// Whether an end on a shape with no connection point slides to the height of the other end's point, where the two shapes share a stretch and are apart along `apart`: across the flow of a
    /// flowchart or an organization chart (`pair.rs`).
    pub(super) fn slides_to_a_point(self, apart: Axis) -> bool {
        matches!(self, Habit::Along { flow, through: true, .. } if flow != apart)
    }

    /// The side of box `of` that an end glued to the whole of it is on where the other end is free at `place`, a box of no size: told by the way out of it. `is_begin` says which
    /// end is on the box, and `per_inch` how many drawing units an inch on paper is. The line of a style that has a flow goes along it. The line of any other has one bend, its upright leg
    /// first where the place is far enough up or down ([`is_upright_first`]) or the style says so. Where the place stands beside the box or over or under it, the side faces the place. `None`
    /// for a style of one leg, a place in the box or at a corner of it, and numbers that are not ones.
    pub(crate) fn toward(self, of: Box2, place: P, is_begin: bool, per_inch: f64) -> Option<Dir> {
        let to = (place, place);
        let (x, y) = (between(of, to, Axis::X)?, between(of, to, Axis::Y)?);
        // The two legs of one bend, the first along `first`: the box is left along that one, and entered along the other.
        let by_bend = |first: Between, then: Between| if is_begin { first.toward } else { then.toward };
        match self {
            Habit::Centres | Habit::Corners => None,
            _ if x.gap <= NEAR && y.gap <= NEAR => None,
            Habit::Along { flow, .. } => {
                let (along, across) = if flow == Axis::X { (x, y) } else { (y, x) };
                Some(if along.gap > NEAR { along.toward } else { across.toward })
            }
            _ if y.gap <= NEAR => Some(x.toward),
            _ if x.gap <= NEAR => Some(y.toward),
            Habit::First(first) => Some(if first == Axis::X { by_bend(x, y) } else { by_bend(y, x) }),
            Habit::ByPlace => Some(if is_upright_first(x.gap, y.gap, per_inch) { by_bend(y, x) } else { by_bend(x, y) }),
        }
    }
}

/// Whether the one bend between two places, or a box and a place, apart by `level` across the page and by `upright` up and down has its upright leg first:
/// where they are apart up and down by more than three eighths of an inch on paper, or close together both ways.
pub(crate) fn is_upright_first(level: f64, upright: f64, per_inch: f64) -> bool {
    let close = CLOSE * per_inch - GAP_TOLERANCE;
    upright > SIDE_GAP * per_inch + GAP_TOLERANCE || (level < close && upright < close)
}

/// The boxes `a` and `b` along `axis`: `None` where a number is not one.
fn between(a: Box2, b: Box2, axis: Axis) -> Option<Between> {
    let of = |(lo, hi): Box2| if axis == Axis::X { (lo.0, hi.0) } else { (lo.1, hi.1) };
    let (a, b) = (of(a), of(b));
    let way = (b.0 + b.1) / 2.0 - (a.0 + a.1) / 2.0;
    let toward = match axis {
        Axis::X if way > 0.0 => Dir::Right,
        Axis::X => Dir::Left,
        Axis::Y if way > 0.0 => Dir::Up,
        Axis::Y => Dir::Down,
    };
    way.is_finite().then(|| Between { gap: gap(a, b), toward, lined_up: way.abs() <= LINED_UP })
}

/// The two sides that face each other across the gap `along`, joined by `joint`.
fn facing(along: Between, joint: Joint) -> Sides {
    Sides { begin: along.toward, end: along.toward.opposite(), joint }
}

/// One bend: out of the first box along `first`, and into the side of the second that faces the first along `then`.
fn bend(first: Between, then: Between) -> Sides {
    Sides { begin: first.toward, end: then.toward.opposite(), joint: Joint::Bend }
}

/// The straight leg where the two middles line up on the axis across the line, and `joint` where they do not.
fn in_line_or(across: Between, joint: Joint) -> Joint {
    if across.lined_up { Joint::InLine } else { joint }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/slant_glue/habit/tests.rs"]
mod tests;
