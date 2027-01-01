use Dir::{Down, Left, Right, Up};

use super::*;

/// The box `size` wide and tall whose middle is at `at`.
fn boxed(at: P, size: P) -> Box2 {
    ((at.0 - size.0 / 2.0, at.1 - size.1 / 2.0), (at.0 + size.0 / 2.0, at.1 + size.1 / 2.0))
}

/// `of` with x and y changed over.
fn turned(of: Box2) -> Box2 {
    ((of.0.1, of.0.0), (of.1.1, of.1.0))
}

fn bend(begin: Dir, end: Dir) -> Sides {
    Sides { begin, end, joint: Joint::Bend }
}

#[test]
fn a_stretch_under_a_tenth_of_the_two_shorter_sides_together_is_short() {
    for (first, second) in
        [((1.0, 0.75), (1.0, 0.75)), ((0.5, 0.4), (0.5, 0.4)), ((3.0, 2.0), (3.0, 2.0)), ((3.0, 2.0), (0.5, 0.4)), ((0.75, 2.0), (1.0, 1.0))]
    {
        let limit = (f64::min(first.0, first.1) + f64::min(second.0, second.1)) / 10.0;
        for gap in [0.25, 1.0, 3.0] {
            let a = boxed((5.0, 5.0), first);
            for (stretch, is_short) in [(limit - 0.001, true), (limit, false), (limit + 0.001, false)] {
                // The second to the right and higher; and the same one over the other.
                let b = boxed((5.0 + (first.0 + second.0) / 2.0 + gap, 5.0 + (first.1 + second.1) / 2.0 - stretch), second);
                let what = format!("{first:?} and {second:?}, {gap} in apart, sharing {stretch}");
                assert_eq!(SideBySide::of(a, b).map(|beside| beside.is_short()), Some(is_short), "{what}");
                assert_eq!(SideBySide::of(turned(a), turned(b)).map(|beside| beside.is_short()), Some(is_short), "{what}, one over the other");
            }
        }
    }
}

#[test]
fn a_small_box_whole_beside_a_large_one_shares_enough_and_one_that_sticks_out_does_not() {
    let large = boxed((5.0, 5.0), (4.0, 3.5));
    for (up, is_too_little) in [(0.0, false), (0.3, false), (1.5625, false), (1.57, true), (-1.5625, false), (-1.57, true)] {
        let small = boxed((8.5, 5.0 + up), (0.375, 0.375));
        for (a, b) in [(large, small), (small, large), (turned(large), turned(small)), (turned(small), turned(large))] {
            assert_eq!(SideBySide::of(a, b).map(|beside| beside.shares_too_little()), Some(is_too_little), "{up} in off the middle, {a:?} and {b:?}");
        }
    }
}

/// A page of `per_inch` drawing units to an inch with the spacing of a new US page.
fn page(per_inch: f64) -> PageLengths {
    let leg = (0.125 * per_inch, 0.125 * per_inch);
    PageLengths { per_inch, leg, pitch: (0.625 * per_inch, 0.625 * per_inch), spacing: None }
}

#[test]
fn of_two_bends_the_one_across_the_page_comes_first_but_up_and_to_the_left() {
    let size = (1.0, 0.75);
    let a = boxed((5.0, 5.0), size);
    for (right, up, begin, end) in [(1.0, 1.0, Right, Down), (1.0, -1.0, Right, Up), (-1.0, 1.0, Up, Right), (-1.0, -1.0, Left, Up)] {
        for by in [(2.0, 0.6), (1.25, 0.6), (0.7, 2.0)] {
            let b = boxed((5.0 + by.0 * right, 5.0 + by.1 * up), size);
            let [first, other] = SideBySide::of(a, b).unwrap().bends(&page(1.0));
            assert_eq!(first, bend(begin, end), "{by:?} to {right}, {up}");
            // The other one goes round the other corner.
            assert_eq!(other, bend(end.opposite(), begin.opposite()), "{by:?} to {right}, {up}");
        }
    }
}

#[test]
fn between_boxes_that_share_too_little_the_bend_goes_across_first_where_they_are_far_enough_apart_across() {
    let size = (1.0, 0.75);
    let a = boxed((5.0, 5.0), size);
    // Side by side, 0.47 in and 0.48 in apart across; one over the other; and 0.47 on a page of half the scale, where it is 0.94 in on paper.
    for (by, per_inch, across) in [((1.47, 0.7), 1.0, false), ((1.48, 0.7), 1.0, true), ((0.95, 2.0), 1.0, false), ((1.47, 0.7), 0.5, true)] {
        for (right, up) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            let b = boxed((5.0 + by.0 * right, 5.0 + by.1 * up), size);
            let [first, _] = SideBySide::of(a, b).unwrap().bends(&page(per_inch));
            assert_eq!(first.begin.horizontal(), across, "{by:?} to {right}, {up} on a page of {per_inch} to the inch");
        }
    }
}

#[test]
fn the_middle_of_what_the_other_box_does_not_cover_is_told_on_each_of_the_four_sides() {
    // Two boxes of 1 by 0.75 that share 0.05 of the height: the second 2 to the right or to the left, and higher or lower.
    let a = boxed((3.0, 5.0), (1.0, 0.75));
    for (at, toward, aslant, want) in [
        ((6.0, 5.7), Right, Up, (3.5, 4.975)),
        ((6.0, 4.3), Right, Down, (3.5, 5.025)),
        ((0.0, 5.7), Left, Up, (2.5, 4.975)),
        ((0.0, 4.3), Left, Down, (2.5, 5.025)),
    ] {
        let b = boxed(at, (1.0, 0.75));
        let beside = SideBySide::of(a, b).unwrap();
        let got = beside.uncovered().unwrap();
        assert_eq!((beside.toward, beside.aslant), (toward, aslant), "{at:?}");
        assert!((got.0 - want.0).abs() < 1.0e-12 && (got.1 - want.1).abs() < 1.0e-12, "{at:?}: {got:?}");
        assert_eq!(SideBySide::of(turned(a), turned(b)).unwrap().uncovered(), Some((got.1, got.0)), "{at:?}, one over the other");
    }
    // A box less than a tenth as tall, level with the middle and with the foot of the first, leaves no such part, and nor does it have one.
    for at in [(6.0, 5.0), (6.0, 4.65)] {
        let flat = boxed(at, (1.0, 0.05));
        assert_eq!(SideBySide::of(a, flat).unwrap().uncovered(), None, "{at:?}");
        assert_eq!(SideBySide::of(flat, a).unwrap().uncovered(), None, "{at:?} first");
    }
}

#[test]
fn boxes_that_share_nothing_or_overlap_are_not_side_by_side() {
    let a = boxed((3.0, 5.0), (1.0, 0.75));
    for b in [boxed((6.0, 5.75), (1.0, 0.75)), boxed((6.0, 7.0), (1.0, 0.75)), boxed((3.2, 5.7), (1.0, 0.75)), ((f64::NAN, 5.3), (7.0, 6.0))] {
        assert_eq!(SideBySide::of(a, b), None, "{b:?}");
        assert_eq!(SideBySide::of(b, a), None, "{b:?} first");
    }
}

#[test]
fn boxes_of_hostile_numbers_have_two_bends_or_are_not_side_by_side() {
    let numbers = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, f64::MAX, f64::MIN, 1.0e300, -1.0e300, 5.0e-324, 0.0, 1.0, 4.0];
    let mut found = 0_u32;
    // Each two corners of the two boxes are any of the numbers, the others those of a box of 1 by 1 and one beside it.
    for at in 0..8 {
        for other in 0..8 {
            for (first, second) in numbers.iter().flat_map(|first| numbers.iter().map(move |second| (*first, *second))) {
                let mut v = [0.0, 0.0, 1.0, 1.0, 3.0, 0.5, 4.0, 1.5];
                v[at] = first;
                v[other] = second;
                let (a, b) = (((v[0], v[1]), (v[2], v[3])), ((v[4], v[5]), (v[6], v[7])));
                let beside = SideBySide::of(a, b);
                assert!(beside.is_none() || v.iter().all(|v| v.is_finite()), "{v:?}");
                let Some(beside) = beside else { continue };
                for per_inch in [1.0, 1.0e300, 1.0e-300] {
                    let [one, two] = beside.bends(&page(per_inch));
                    assert!(one.begin == two.end.opposite() && one.begin.horizontal() != two.begin.horizontal(), "{v:?}");
                }
                let _ = (beside.is_in_line(), beside.uncovered());
                found += 1;
            }
        }
    }
    assert!(found > 1_000, "{found}");
}

#[test]
fn boxes_that_touch_along_a_side_stand_as_boxes_a_little_apart_do() {
    let size = (1.0, 0.75);
    let a = boxed((5.0, 5.0), size);
    for (across, up) in [(1.0, 0.3), (-1.0, 0.3), (1.0, -0.3), (0.4, 0.75), (-0.4, -0.75), (1.0, 0.0)] {
        let touching = SideBySide::touching(a, boxed((5.0 + across, 5.0 + up), size)).unwrap();
        // The same two boxes 0.01 in apart on the axis they touch on.
        let by = |along: f64| if along.abs() < 0.7 { along } else { along + 0.01_f64.copysign(along) };
        let apart = SideBySide::of(a, boxed((5.0 + by(across), 5.0 + by(up)), size)).unwrap();
        assert_eq!((touching.toward, touching.aslant, touching.is_short()), (apart.toward, apart.aslant, apart.is_short()), "{across}, {up}");
        assert!(touching.gap().abs() < 1.0e-9 && (apart.gap() - 0.01).abs() < 1.0e-9, "{across}, {up}: {}, {}", touching.gap(), apart.gap());
    }
    // Apart, overlapping, and touching at a corner alone.
    for (across, up) in [(1.01, 0.3), (0.99, 0.3), (1.0, 0.75), (f64::NAN, 0.3)] {
        assert_eq!(SideBySide::touching(a, boxed((5.0 + across, 5.0 + up), size)), None, "{across}, {up}");
    }
}
