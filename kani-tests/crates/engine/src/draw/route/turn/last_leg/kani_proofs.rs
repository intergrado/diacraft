//! Kani harnesses of how long the last leg is of the line between two whole shapes whose middle leg lies across their gap ([`Turning::last_leg`]).
//!
//! The page's lengths are plain numbers, as in the proofs of the turn itself (`route/lengths`), so that all 64 halves are walked for a line of any length. That the leg which is drawn is as long is a proof
//! of `route/facing`.

use super::{Dir, Lengths, Stand, Turning};
use crate::draw::route::Axis;
use crate::draw::route::lengths::LEAST_STEP;
use crate::draw::style::{Flow, RouteStyle};

/// A line of a billionth of a unit or longer, in any style, frame and way, between two shapes that stand anywhere, no number too: its last leg is longer than nothing and never longer than the line.
macro_rules! a_last_leg_is_never_longer_than_its_line {
    ($name:ident, $per_inch:expr, $avenue:expr, $node:expr, $least:expr) => {
        #[kani::proof]
        #[kani::unwind(66)]
        fn $name() {
            let (per_inch, avenue, node, least): (f64, f64, f64, f64) = ($per_inch, $avenue, $node, $least);
            let lengths = Lengths::of_turns(per_inch, (avenue, avenue), (node, node)).no_less_than(least * per_inch);
            let upright = if kani::any() { Axis::X } else { Axis::Y };
            let turning = Turning { style: any_style(), is_curved: false, upright, avenue, per_inch };
            let length: f64 = kani::any();
            kani::assume(length >= 1.0e-9 && length.is_finite());
            let last = turning.last_leg(any_way(), length, Stand { room: kani::any(), side: kani::any() }, &lengths);
            assert!(last > 0.0 && last <= length);
            kani::cover!(last == length / 2.0, "half way");
            kani::cover!((last == (avenue / 2.0).max(least * per_inch)) & (length < 2.0 * last), "a line that keeps its turn before its end");
            kani::cover!((length < 1.0e-6) & (last < length / 4.0), "a line shorter than an edge is wide");
        }
    };
}

a_last_leg_is_never_longer_than_its_line!(a_last_leg_on_a_blank_page_is_never_longer_than_its_line, 1.0, 0.375, 0.125, 0.0);
a_last_leg_is_never_longer_than_its_line!(a_last_leg_on_a_flowchart_page_is_never_longer_than_its_line, 1.0, 0.25, 0.125, LEAST_STEP);
a_last_leg_is_never_longer_than_its_line!(a_last_leg_on_a_plan_of_a_quarter_inch_to_the_foot_is_never_longer_than_its_line, 48.0, 18.0, 6.0, 0.0);

fn any_way() -> Dir {
    match kani::any::<u8>() % 4 {
        0 => Dir::Right,
        1 => Dir::Up,
        2 => Dir::Left,
        _ => Dir::Down,
    }
}

/// One style of each row of the table of the near end, along either axis where it has a flow.
fn any_style() -> RouteStyle {
    let flow = if kani::any() { Flow::TopToBottom } else { Flow::LeftToRight };
    match kani::any::<u8>() % 5 {
        0 => RouteStyle::RightAngle,
        1 => RouteStyle::Flowchart(flow),
        2 => RouteStyle::OrgChart(flow),
        3 => RouteStyle::Simple(flow),
        _ => RouteStyle::SimpleLevelFirst,
    }
}
