use super::*;
use crate::draw::style::route_style_of;

fn turning(code: u8) -> Turning {
    Turning { style: route_style_of(f64::from(code)), is_curved: false, upright: Axis::Y, avenue: 0.375, per_inch: 1.0 }
}

fn lengths() -> Lengths {
    Lengths::of_turns(1.0, (0.375, 0.375), (0.125, 0.125))
}

/// A box one wide and 0.75 tall whose lower left corner is at (`x`, `y`).
fn at(x: f64, y: f64) -> Quad {
    [(x, y), (x + 1.0, y), (x + 1.0, y + 0.75), (x, y + 0.75)]
}

#[test]
fn a_connector_from_a_shape_to_itself_goes_round_it_and_never_straight_back() {
    let one = at(0.0, 0.0);
    let path = facing((1.0, 0.375), Dir::Right, (0.0, 0.375), [&one, &one], On::Points, &turning(1), &lengths());
    assert_eq!(path, [(1.0, 0.375), (1.1875, 0.375), (1.1875, 0.9375), (-0.1875, 0.9375), (-0.1875, 0.375), (0.0, 0.375)]);
}

#[test]
fn boxes_that_touch_are_joined_straight_back_from_a_turn_before_the_end() {
    // The end's place is on the border of the begin's box.
    let path = facing((1.0, 0.375), Dir::Right, (1.0, 0.625), [&at(0.0, 0.0), &at(1.0, 0.25)], On::Points, &turning(6), &lengths());
    assert_eq!(path, [(1.0, 0.375), (0.8125, 0.375), (0.8125, 0.625), (1.0, 0.625)]);
}

#[test]
fn a_short_line_between_whole_shapes_keeps_its_turn_before_the_end_and_one_between_points_goes_round() {
    // 0.28 in from side to side and 0.5 in apart across.
    let (a, b) = (at(0.0, 1.03), at(1.5, 0.0));
    let line = |on, code| facing((0.5, 1.03), Dir::Down, (2.0, 0.75), [&a, &b], on, &turning(code), &lengths());
    for code in [5, 3] {
        assert_eq!(line(On::Sides, code), [(0.5, 1.03), (0.5, 0.9375), (2.0, 0.9375), (2.0, 0.75)], "{code}");
    }
    assert_eq!(line(On::Points, 5).len(), 6, "a flowchart's goes round");
    assert_eq!(line(On::Points, 3).len(), 4, "an organization chart's does not");
    // A right angle's halves its turn.
    assert_eq!(line(On::Sides, 1)[1], (0.5, 1.03 - 0.09375));
}

/// The middles of the sides of a box, left, bottom, right and top, with the way out of each.
fn sides(quad: &Quad) -> [(P, Dir); 4] {
    let (left, bottom, right, top) = extent(quad);
    let (x, y) = ((left + right) / 2.0, (bottom + top) / 2.0);
    [((left, y), Dir::Left), ((x, bottom), Dir::Down), ((right, y), Dir::Right), ((x, top), Dir::Up)]
}

/// What is wrong with a line from `b` to `e`, if anything: an end that is not its own, a slanted leg, one of no length or that runs back over the line, or more points than a route has.
fn fault(points: &[P], b: P, e: P) -> Option<&'static str> {
    let is_square = |leg: &[P]| (leg[0].0 - leg[1].0).abs() < EPS || (leg[0].1 - leg[1].1).abs() < EPS;
    if points.first() != Some(&b) || points.last() != Some(&e) {
        return Some("does not join its ends");
    }
    if points.len() > super::super::MAX_POINTS {
        return Some("has too many points");
    }
    if !points.windows(2).all(is_square) {
        return Some("has a slanted leg");
    }
    (flaws(points) > 0).then_some("has a leg of no length or runs back over itself")
}

#[test]
fn four_points_join_two_places_at_every_distance_ahead_and_beside() {
    let units = |n: i32| f64::from(n) / 16.0;
    let stands = [None, Some(Stand { room: 0.5, side: 0.75 }), Some(Stand { room: -0.25, side: 0.0 })];
    let mut lines = 0_u32;
    for (avenue, node) in [(0.375, 0.125), (1.0, 0.25)] {
        let page = Lengths::of_turns(1.0, (avenue, avenue), (node, node));
        for (code, way) in [1, 3, 6, 17].into_iter().flat_map(|code| [Dir::Right, Dir::Up, Dir::Left, Dir::Down].map(|way| (code, way))) {
            for (ahead, beside) in (1..=40).flat_map(|ahead| (-17..=17).map(move |beside| (units(ahead), units(beside)))) {
                let b = (0.25, -3.0);
                let v = way.vector();
                let e = (b.0 + ahead * v.0 + beside * v.1, b.1 + ahead * v.1 + beside * v.0);
                for near in [None, Some(ZlegEnd::Begin), Some(ZlegEnd::End)] {
                    for stand in stands {
                        let path = four_points(b, way, e, near, stand, &turning(code), &page);
                        assert_eq!(fault(&path, b, e), None, "{code}, {way:?} to {e:?} near {near:?}: {path:?}");
                        assert_eq!(path.len(), if beside == 0.0 { 2 } else { 4 }, "{code}, {way:?} to {e:?} near {near:?}: {path:?}");
                        assert!(keeps_ways(&path, way, way.opposite()), "{code}, {way:?} to {e:?} near {near:?}: {path:?}");
                        lines += 1;
                    }
                }
            }
        }
    }
    assert!(lines > 100_000, "{lines}");
}

#[test]
fn a_line_between_two_boxes_at_every_place_leaves_and_enters_by_its_sides_and_goes_through_neither() {
    let quad = |(x, y): P, (width, height): P| -> Quad { [(x, y), (x + width, y), (x + width, y + height), (x, y + height)] };
    let begin = quad((0.0, 0.0), (1.0, 0.75));
    let quarters = |of: std::ops::RangeInclusive<i32>| of.map(|n| f64::from(n) / 4.0);
    // Round the boxes, straight back into one of them, and in four points or one.
    let (mut round, mut back, mut ahead) = (0_u32, 0_u32, 0_u32);
    let page = lengths();
    for (size, code) in [(1.0, 0.75), (0.5, 1.5), (2.0, 0.25)].into_iter().flat_map(|size| [1, 5, 6].map(|code| (size, code))) {
        for at in quarters(-9..=9).flat_map(|x| quarters(-8..=8).map(move |y| (x, y))) {
            let end = quad(at, size);
            for (i, (b, way)) in sides(&begin).into_iter().enumerate() {
                let (e, out) = sides(&end)[(i + 2) % 4];
                assert_eq!(out, way.opposite());
                if super::super::near(b, e) {
                    continue;
                }
                for on in [On::Points, On::Sides] {
                    let path = facing(b, way, e, [&begin, &end], on, &turning(code), &page);
                    let what = format!("{code}, {on:?}, {way:?} from {b:?} to {e:?} of {end:?}: {path:?}");
                    assert_eq!(fault(&path, b, e), None, "{what}");
                    let is_behind = dot(sub(e, b), way.vector()) <= ON_EDGE;
                    if is_behind && begin != end && (holds(&begin, e) || holds(&end, b)) {
                        // One place lies in the other box: straight back into it, and in by its side unless the two are in line.
                        assert!(path.len() == 2 || dot(sub(path[3], path[2]), way.vector()) > 0.0, "{what}");
                        back += 1;
                        continue;
                    }
                    assert!(keeps_ways(&path, way, out), "{what}");
                    assert!(clear(&path, &obstacles([Some(&begin), Some(&end)], (b, way), (e, out)), 0.0), "goes through a box: {what}");
                    if path.len() == 6 {
                        // The way round: out and in by a turn or more, and no leg between the two nearer to a box than the clearance.
                        let long = |leg: usize| length_of(&path[leg..leg + 2]) >= page.standoff(way) - ON_EDGE;
                        assert!(long(0) && long(4), "{what}");
                        assert!(clear(&path, &[&begin, &end], page.clearance - ON_EDGE), "nearer to a box than the clearance: {what}");
                        round += 1;
                    } else {
                        assert!(!is_behind, "{what}");
                        ahead += 1;
                    }
                }
            }
        }
    }
    assert!(round > 10_000 && back > 1_000 && ahead > 5_000, "{round} round, {back} back, {ahead} ahead");
}

#[test]
fn two_places_that_a_rounding_puts_off_one_line_are_joined_by_one_leg() {
    for off in [1.0e-9, 2.0e-9, -5.0e-7, 0.9e-6] {
        for (on, code) in [On::Points, On::Sides, On::Mixed].into_iter().flat_map(|on| [1, 3, 5, 6, 17].map(|code| (on, code))) {
            let (b, e) = ((1.0, 0.375), (3.0, 0.375 + off));
            let path = facing(b, Dir::Right, e, [&at(0.0, 0.0), &at(3.0, off)], on, &turning(code), &lengths());
            assert_eq!(path, [b, e], "{code}, {on:?}, {off} off, level");
            let (b, e) = ((0.5, 0.75), (0.5 + off, 2.0));
            let path = facing(b, Dir::Up, e, [&at(0.0, 0.0), &at(off, 2.0)], on, &turning(code), &lengths());
            assert_eq!(path, [b, e], "{code}, {on:?}, {off} off, upright");
        }
    }
}
