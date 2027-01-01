//! The slanted legs of a page's connectors: which of them a box lies on, held to a plain search in whole numbers, and what the question costs on a page of thousands.

use std::collections::BTreeMap;

use diacraft_route::{MAX_QUERY_VISITS, Point, Rect, Wire, Wires, Work};
use proptest::prelude::*;

use crate::support::p;

type Leg = ((i32, i32), (i32, i32));

fn wire(id: u32, legs: &[Leg]) -> Wire {
    let at = |(x, y): (i32, i32)| p(f64::from(x), f64::from(y));
    Wire { id, legs: legs.iter().map(|&(a, b)| (at(a), at(b))).collect(), glued: [None, None] }
}

/// Whether the slanted `leg` shares a point with the box from `(x0, y0)` to `(x1, y1)`: their boxes meet, and the corners of the box are not all on one side of the line.
fn on_it((a, b): Leg, (x0, y0): (i32, i32), (x1, y1): (i32, i32)) -> bool {
    let apart = a.0.max(b.0) < x0 || a.0.min(b.0) > x1 || a.1.max(b.1) < y0 || a.1.min(b.1) > y1;
    let side = |x: i32, y: i32| ((b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0)).signum();
    let sides = [side(x0, y0), side(x1, y0), side(x0, y1), side(x1, y1)];
    !apart && !sides.iter().all(|s| *s > 0) && !sides.iter().all(|s| *s < 0)
}

/// The legs of one connector, of every direction: most of them short and some as long as the page.
fn legs() -> impl Strategy<Value = Vec<Leg>> {
    let long = || prop_oneof![4 => -4i32..=4, 1 => -200i32..=200];
    let leg = (-100i32..100, -100i32..100, long(), long()).prop_map(|(x, y, dx, dy)| ((x, y), (x + dx, y + dy)));
    prop::collection::vec(leg, 0..=4)
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 300, ..ProptestConfig::default() })]

    #[test]
    fn the_slanted_legs_a_box_lies_on_are_those_a_plain_search_finds(
        first in prop::collection::vec(legs(), 0..120),
        later in prop::collection::vec((0u32..150, prop::option::of(legs())), 0..40),
        windows in prop::collection::vec((-150i32..150, -150i32..150, prop_oneof![3 => 0i32..6, 1 => 0i32..300], 0i32..40), 1..8),
    ) {
        let mut page: BTreeMap<u32, Vec<Leg>> = (0u32..).zip(first).collect();
        let mut wires = Wires::new(page.iter().map(|(id, legs)| wire(*id, legs)).collect());
        for (id, legs) in later {
            wires.replace(id, legs.as_ref().map(|legs| wire(id, legs)));
            match legs {
                Some(legs) => page.insert(id, legs),
                None => page.remove(&id),
            };
        }
        let slanted = |leg: &Leg| leg.0.0 != leg.1.0 && leg.0.1 != leg.1.1;
        prop_assert_eq!(wires.slant_count(), page.values().flatten().filter(|leg| slanted(leg)).count());
        for (x, y, w, h) in windows {
            let window = Rect::of(p(f64::from(x), f64::from(y)), p(f64::from(x + w), f64::from(y + h)));
            let there: Vec<u32> =
                page.iter().filter(|(_, legs)| legs.iter().any(|leg| slanted(leg) && on_it(*leg, (x, y), (x + w, y + h)))).map(|(id, _)| *id).collect();
            prop_assert_eq!(wires.slants_meeting(&window, &mut Work::new(1_000_000)), there);
        }
    }
}

/// `n` connectors of one slanted leg each, `leg` of its number.
fn page_of(n: u32, leg: impl Fn(f64) -> (Point, Point)) -> Wires {
    Wires::new((0..n).map(|id| Wire { id, legs: vec![leg(f64::from(id))], glued: [None, None] }).collect())
}

/// The connectors a box of 0.4 by 0.2 with its middle at `at` lies on, and the steps of the question.
fn asked(wires: &Wires, at: Point) -> (Vec<u32>, u64) {
    let mut work = Work::new(1_000_000);
    let on = wires.slants_meeting(&Rect { x0: at.x - 0.2, y0: at.y - 0.1, x1: at.x + 0.2, y1: at.y + 0.1 }, &mut work);
    assert_eq!(work.charged(), work.walked(), "every step is charged");
    (on, work.spent())
}

#[test]
fn a_box_on_one_slanted_line_of_two_thousand_looks_at_a_few_of_them() {
    // The lines of a tree, fifty to a row, each 2 wide and 1.4 high. Catches: a list of slanted lines that every question walks.
    let tree = |k: f64| {
        let (x, y) = ((k % 50.0) * 3.0, (k / 50.0).floor() * 2.5);
        (p(x, y + 1.4), p(x + 2.0, y))
    };
    let steps = [200, 2_000, 8_000].map(|n| {
        let wires = page_of(n, tree);
        let (on, most) = asked(&wires, p(76.0, 5.7));
        assert_eq!(on, [125], "{n} lines: the box is on the middle of line 125");
        let (beside, steps) = asked(&wires, p(75.4, 5.2));
        assert!(beside.is_empty(), "{n} lines: the box is in the box of line 125 and beside the line: {beside:?}");
        most.max(steps)
    });
    println!("steps of a box on one line of 200, 2,000 and 8,000: {steps:?}");
    assert!(steps.iter().all(|&s| s <= 20), "steps of a box on one line of 200, 2,000 and 8,000: {steps:?}");
}

#[test]
fn a_box_on_a_page_of_long_slanted_lines_looks_at_those_that_pass_near_it() {
    // 2,000 lines from one place at the top to places all along the foot: their boxes all hold most of the page's upper half. Catches: a line kept by the buckets of its box.
    let fan = page_of(2_000, |k| (p(50.03, 100.0), p(k * 0.05, 0.0)));
    let (on, steps) = asked(&fan, p(20.0, 1.0));
    assert!((5..=20).contains(&on.len()), "the lines that end within 0.4 of each other: {on:?}");
    assert!(steps <= 1_000, "{steps} steps for a box at the foot of 2,000 lines");
    // One line as long as the page among 2,000 short ones: it is found, and costs the others nothing.
    let mixed = page_of(2_000, |k| if k == 0.0 { (p(0.0, 0.5), p(20_000.0, 90.0)) } else { (p(k * 3.0, 0.0), p(k * 3.0 + 2.0, 1.4)) });
    let (on, steps) = asked(&mixed, p(3_001.0, 0.7));
    assert_eq!(on, [1_000]);
    assert!(steps <= 60, "{steps} steps for a box on a short line beside a long one");
    assert_eq!(asked(&mixed, p(10_000.0, 45.25)).0, [0], "the long line");
}

#[test]
fn a_question_about_the_whole_page_looks_at_each_line_a_few_times_and_stops_with_the_work() {
    let wires = page_of(2_000, |k| (p(k * 0.01, 0.0), p(k * 0.01 + 100.0, 100.0)));
    let page = Rect { x0: -1.0, y0: -1.0, x1: 200.0, y1: 101.0 };
    let mut work = Work::new(1_000_000);
    assert_eq!(wires.slants_meeting(&page, &mut work).len(), 2_000);
    assert!(work.spent() <= 4_000, "{} steps", work.spent());
    let mut work = Work::new(100);
    assert!(wires.slants_meeting(&page, &mut work).is_empty() && work.is_spent(), "a question that cannot be paid for finds nothing and says so");
    let many = page_of(10_000, |k| (p(k * 0.001, 0.0), p(k * 0.001 + 100.0, 100.0)));
    let mut work = Work::new(1_000_000);
    many.slants_meeting(&page, &mut work);
    assert!(work.spent() <= 2 * MAX_QUERY_VISITS as u64, "{} steps: a query of more lines than it may look at is cut", work.spent());
}

#[test]
fn a_leg_that_is_no_slant_or_no_place_is_none_and_a_wire_taken_out_is_found_no_more() {
    let leg = |a: (f64, f64), b: (f64, f64)| (p(a.0, a.1), p(b.0, b.1));
    let legs = vec![
        leg((0.0, 0.0), (5.0, 0.0)),
        leg((5.0, 0.0), (5.0, 5.0)),
        leg((5.0, 5.0), (5.0, 5.0)),
        leg((f64::NAN, 0.0), (1.0, 1.0)),
        leg((0.0, 0.0), (1.0e7, 1.0)),
        leg((5.0, 5.0), (7.0, 6.0)),
    ];
    let mut wires = Wires::new(vec![Wire { id: 3, legs, glued: [None, None] }]);
    assert_eq!((wires.leg_count(), wires.slant_count()), (2, 1));
    let page = Rect { x0: -10.0, y0: -10.0, x1: 10.0, y1: 10.0 };
    let all = |wires: &Wires| wires.slants_meeting(&page, &mut Work::new(1_000));
    assert_eq!(all(&wires), [3]);
    wires.replace(3, None);
    assert_eq!((wires.slant_count(), all(&wires)), (0, Vec::new()));
}
