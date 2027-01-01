//! Kani harnesses of the way round two boxes whose gap is too short for a line ([`legs_past`], [`Near::round`]), for boxes with their corners on eighths of an inch.

use super::*;
use crate::draw::connect::slant_glue::kani_proofs::{Eighths, any_box_in_eighths, in_units};
use crate::draw::style::Flow;

/// The far leg of the way round lies outside both boxes: the first and the last leg are longer than nothing, by any side, in any style with corners and on every page of the harnesses, with a color scheme or none. The last
/// is as much shorter than the first as the second box sticks out past the first one, and no leg is shorter than the page's Connector to shape.
macro_rules! the_way_round_goes_outside_both_boxes {
    ($name:ident, $way:expr) => {
        #[kani::proof]
        fn $name() {
            let way: Dir = $way;
            let (a, b) = (any_box_in_eighths(32), any_box_in_eighths(32));
            let page: Spacing = kani::any();
            let (first, last) = legs_past(any_style(), way, (in_units(a), in_units(b)), &page);
            let past = f64::from(side_of(b, way) - side_of(a, way)) / 8.0;
            let least = page.own_leg(way.axis()) - GAP_TOLERANCE;
            assert!(first >= least && last >= least);
            assert!((first - last - past).abs() < 1.0e-9);
            kani::cover!((past < 0.0) & (first < last), "a second box that does not reach as far");
            kani::cover!(past > 0.0, "one that sticks out");
        }
    };
}

the_way_round_goes_outside_both_boxes!(the_way_round_by_the_right_goes_outside_both_boxes, Dir::Right);
the_way_round_goes_outside_both_boxes!(the_way_round_by_the_top_goes_outside_both_boxes, Dir::Up);
the_way_round_goes_outside_both_boxes!(the_way_round_by_the_left_goes_outside_both_boxes, Dir::Left);
the_way_round_goes_outside_both_boxes!(the_way_round_by_the_bottom_goes_outside_both_boxes, Dir::Down);

/// How far the side `way` of a box lies out along it, in eighths.
fn side_of((left, bottom, right, top): Eighths, way: Dir) -> i32 {
    match way {
        Dir::Right => right,
        Dir::Up => top,
        Dir::Left => -left,
        Dir::Down => -bottom,
    }
}

/// A style whose lines have corners between two whole shapes.
fn any_style() -> RouteStyle {
    let flow = if kani::any() { Flow::TopToBottom } else { Flow::LeftToRight };
    match kani::any::<u8>() % 7 {
        0 => RouteStyle::RightAngle,
        1 => RouteStyle::Network,
        2 => RouteStyle::Flowchart(flow),
        3 => RouteStyle::OrgChart(flow),
        4 => RouteStyle::Simple(flow),
        5 => RouteStyle::SimpleLevelFirst,
        _ => RouteStyle::SimpleUprightFirst,
    }
}
