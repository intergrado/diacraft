//! The booleans a picture's see-through fills spend grow with the pieces they make, not with the layers beneath that only share a box with a fill.
//! The cost is held to a count of booleans (`diacraft_emf::test_support::work`), never to a time.

use diacraft_color::Rgba;
use diacraft_emf::test_support::work;
use diacraft_emf::{EmfTarget, limits};
use diacraft_render::{Paint, Target};
use kurbo::{Cap, Join};

use crate::support::{line, poly, read, target};

fn see_through() -> Paint {
    Paint::Solid(Rgba { r: 9, g: 99, b: 199, a: 128 })
}

/// A writer with `count` see-through squares, each a step down and right of the one before, and the booleans they took.
fn stacked(count: u32) -> (EmfTarget, u64) {
    let mut t = target(4.0, 4.0);
    work::reset();
    for i in 0..count {
        let at = 0.5 + f64::from(i) / f64::from(count);
        t.fill(&poly(&[(at, at), (at + 2.0, at), (at + 2.0, at + 2.0), (at, at + 2.0)], true), &see_through(), false);
    }
    let cuts = work::cuts();
    (t, cuts)
}

#[test]
fn stacked_see_through_shapes_take_booleans_as_their_pieces_grow() {
    let (small, at_eight) = stacked(8);
    let (large, at_sixteen) = stacked(16);
    assert!(at_eight > 0, "the shapes lie over one another");
    assert!(at_sixteen <= 5 * at_eight, "{at_eight} booleans for 8 shapes and {at_sixteen} for 16");
    for t in [small, large] {
        read(&t.finish().unwrap());
    }
}

#[test]
fn slanted_strips_whose_boxes_alone_overlap_take_no_boolean() {
    let mut t = target(8.0, 4.0);
    work::reset();
    for i in 0..12 {
        let x = 0.2 + f64::from(i) * 0.3;
        t.fill(&poly(&[(x, 0.5), (x + 0.1, 0.5), (x + 2.6, 3.0), (x + 2.5, 3.0)], true), &see_through(), false);
    }
    assert_eq!(work::cuts(), 0, "no strip crosses another, though each box covers its neighbours'");
    read(&t.finish().unwrap());
}

#[test]
fn many_see_through_lines_over_see_through_shapes_stay_within_the_caps() {
    let mut t = target(4.0, 4.0);
    work::reset();
    for i in 0..6 {
        let at = 0.3 + 0.4 * f64::from(i);
        t.fill(&poly(&[(at, 0.3), (at + 1.0, 0.3), (at + 0.5, 3.5)], true), &see_through(), false);
    }
    let dashed = line(3.0, Cap::Round, Join::Round).with_dashes(0.0, [0.2, 0.1]);
    for i in 0..24 {
        let y = 0.2 + 0.15 * f64::from(i);
        t.stroke(&poly(&[(0.2, y), (2.0, 3.8 - y), (3.8, y)], false), &dashed, &see_through());
    }
    assert!(work::cuts() <= u64::from(limits::MAX_CUTS), "{} booleans", work::cuts());
    assert!(work::cut_elements() <= limits::MAX_CUT_WORK, "{} elements", work::cut_elements());
    read(&t.finish().unwrap());
}

/// A fuzz target asks for fewer booleans than the format allows, so that one input takes a bounded time: past them a fill is its stopgap.
#[test]
fn a_lower_cap_on_the_booleans_is_kept_and_the_picture_is_still_made() {
    work::cap_cuts(5);
    let (t, cuts) = stacked(16);
    work::cap_cuts(u32::MAX);
    assert_eq!(cuts, 5);
    read(&t.finish().unwrap());
}
