//! Kani harnesses of the leg that a line has between a turn to one side and a turn to the other: which shape it stands beside
//! ([`Turning::beside`]), whether it keeps off a shape ([`keeps_off`]), and the place half way between two shapes ([`half_way`]).
//!
//! **Not proved here:** [`beside`](super::beside) itself, which reads a list of points of any length and tries places in it. The unit tests go over lines round two boxes.

use super::{Axis, Stand, Turning, ZlegEnd, half_way, keeps_off};
use crate::draw::route_clear::Quad;
use crate::draw::style::{Flow, RouteStyle};

/// The left, bottom, right and top of a box in sixteenths.
type Sides = (i32, i32, i32, i32);

/// A leg keeps off a box exactly where it stays outside the box grown by the distance, its edge counted as outside. For level and upright legs, boxes and distances in sixteenths, between two of which the
/// tolerance lies. So the leg keeps off with its two ends changed over too, and one that keeps off by a distance keeps off by every smaller one.
#[kani::proof]
#[kani::unwind(6)]
fn a_leg_keeps_off_a_box_where_it_stays_outside_the_box_grown_by_the_distance() {
    let (left, bottom, right, top) = any_box();
    let (x, y, to): (i8, i8, i8) = kani::any();
    let is_level: bool = kani::any();
    let off: (u8, u8) = (kani::any(), kani::any());
    let (x, y, to) = (i32::from(x), i32::from(y), i32::from(to));
    let (a, b) = if is_level { ((x, y), (to, y)) } else { ((x, y), (x, to)) };
    let (across, up) = (i32::from(off.0), i32::from(off.1));
    let is_outside = a.0.max(b.0) <= left - across || a.0.min(b.0) >= right + across || a.1.max(b.1) <= bottom - up || a.1.min(b.1) >= top + up;
    let leg = [a, b].map(|(x, y)| (units(x), units(y)));
    assert!(keeps_off(leg, &in_units((left, bottom, right, top)), (units(across), units(up))) == is_outside);
    kani::cover!(is_outside & (a.0.max(b.0) == left - across) & (a != b), "a leg on the edge of the grown box");
    kani::cover!(!is_outside, "a leg too near");
}

/// The place half way between two boxes stands between them, on neither, and as far off the one as off the other. There is one exactly where the boxes leave room across the leg. The sum of the two edges tells
/// it, so it is the same whichever box comes first. For boxes in sixteenths within 8 of the origin and a leg along either axis.
#[kani::proof]
#[kani::unwind(6)]
fn half_way_is_as_far_off_the_one_box_as_off_the_other() {
    let (a, b) = (any_box(), any_box());
    let leg = any_axis();
    let across = |(left, bottom, right, top): Sides| if leg == Axis::Y { (left, right) } else { (bottom, top) };
    let (first, second) = (across(a), across(b));
    let (low, high) = if first.1 < second.0 { (first.1, second.0) } else { (second.1, first.0) };
    let found = half_way([&in_units(a), &in_units(b)], leg);
    assert!(found.is_some() == (low < high));
    let Some(at) = found else { return };
    assert!(at == f64::from(low + high) / 32.0);
    kani::cover!(high - low == 1, "boxes a sixteenth of an inch apart");
    kani::cover!(second.1 < first.0, "the second box before the first");
}

/// Only a line with one turn on the one side of the leg and two or three on the other, or two or three on both, has a shape for the leg to stand beside, and only in a style that turns near an end. Where it goes
/// round both shapes, and where the two share no more along the leg than the lower edge allows, the shape goes by the leg alone. Else the line drawn the other way round names the other end: but the two simple
/// styles with no flow go by the leg where the line has two turns on the one side.
#[kani::proof]
fn the_shape_beside_a_leg_goes_by_the_turns_before_and_after_it() {
    let turning = Turning { style: any_style(), is_curved: false, upright: any_axis(), avenue: 0.375, per_inch: 1.0 };
    let (leg, stand): (Axis, Stand) = (any_axis(), Stand { room: kani::any(), side: kani::any() });
    let turns: (usize, usize) = kani::any();
    let (found, back) = (turning.beside(leg, stand, turns), turning.beside(leg, stand, (turns.1, turns.0)));
    let has_ends = !matches!(turning.style, RouteStyle::Tree(_) | RouteStyle::Simple(_) | RouteStyle::Straight | RouteStyle::CentreToCentre);
    let (fewer, more) = (turns.0.min(turns.1), turns.0.max(turns.1));
    assert!(found.is_some() == (has_ends && fewer >= 1 && matches!(more, 2 | 3)) && back.is_some() == found.is_some());
    let (Some(found), Some(back)) = (found, back) else { return };
    let by_way = if leg == turning.upright { ZlegEnd::Begin } else { ZlegEnd::End };
    let is_by_way = found == by_way && back == by_way;
    let is_simple = matches!(turning.style, RouteStyle::SimpleLevelFirst | RouteStyle::SimpleUprightFirst);
    assert!(is_by_way || found != back);
    assert!(!(fewer > 1 || is_simple && more == 2) || is_by_way);
    // Two shapes with free room between them go by the leg, and two that share a whole side do not.
    assert!(!(stand.room >= 0.0 && stand.side >= 1.0e-3) || is_by_way);
    assert!(!(stand.room <= -stand.side && stand.side >= 0.0) || fewer > 1 || is_simple || found != back);
    kani::cover!(found != back, "a line that goes by the shape it goes round");
    kani::cover!(is_by_way & (stand.room < 0.0), "two shapes that share a little");
}

/// A box in sixteenths within 8 of the origin, a place of no size too.
fn any_box() -> Sides {
    let (left, bottom, right, top): (i8, i8, i8, i8) = kani::any();
    kani::assume(left <= right && bottom <= top);
    (i32::from(left), i32::from(bottom), i32::from(right), i32::from(top))
}

fn units(v: i32) -> f64 {
    f64::from(v) / 16.0
}

fn in_units((left, bottom, right, top): Sides) -> Quad {
    [(units(left), units(bottom)), (units(right), units(bottom)), (units(right), units(top)), (units(left), units(top))]
}

fn any_axis() -> Axis {
    if kani::any() { Axis::X } else { Axis::Y }
}

fn any_style() -> RouteStyle {
    let flow = if kani::any() { Flow::TopToBottom } else { Flow::LeftToRight };
    match kani::any::<u8>() % 10 {
        0 => RouteStyle::RightAngle,
        1 => RouteStyle::Straight,
        2 => RouteStyle::OrgChart(flow),
        3 => RouteStyle::Flowchart(flow),
        4 => RouteStyle::Tree(flow),
        5 => RouteStyle::Network,
        6 => RouteStyle::CentreToCentre,
        7 => RouteStyle::Simple(flow),
        8 => RouteStyle::SimpleLevelFirst,
        _ => RouteStyle::SimpleUprightFirst,
    }
}
