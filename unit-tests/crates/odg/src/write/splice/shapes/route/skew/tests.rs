use super::*;
use crate::paper::{InForce, Scale};
use crate::write::caller_answers::GluedEnd;

/// The room of a style that sets none, in hundredths of a millimetre and in inches.
const ROOM: (f64, f64) = (500.0, 500.0);
const SPACING: (f64, f64) = (0.5 / 2.54, 0.5 / 2.54);
const WAYS: [Way; 4] = [Way::Up, Way::Right, Way::Down, Way::Left];
const A: Rect = [3.0, 4.0, 4.0, 2.0];
const B: Rect = [12.0, 9.0, 4.0, 2.0];

const CASES: [Case; 12] = [
    Case {
        id: "V197",
        a: A,
        b: B,
        points: (1, 3),
        own: Some(&[9.5]),
        wanted: &[(7.0, 5.0), (8.5, 5.0), (8.5, 10.0), (12.0, 10.0)],
        skew: Some(&[-1.0]),
    },
    Case {
        id: "V198",
        a: A,
        b: B,
        points: (1, 1),
        own: Some(&[16.5]),
        wanted: &[(7.0, 5.0), (16.635, 5.0), (16.635, 10.0), (16.0, 10.0)],
        skew: Some(&[0.135]),
    },
    Case {
        id: "V199",
        a: A,
        b: [12.0, 4.0, 4.0, 2.0],
        points: (0, 0),
        own: Some(&[3.5]),
        wanted: &[(5.0, 4.0), (5.0, 3.8), (14.0, 3.8), (14.0, 4.0)],
        skew: Some(&[0.3]),
    },
    Case {
        id: "V200",
        a: A,
        b: B,
        points: (2, 0),
        own: Some(&[7.5]),
        wanted: &[(5.0, 6.0), (5.0, 8.0), (14.0, 8.0), (14.0, 9.0)],
        skew: Some(&[0.5]),
    },
    Case {
        id: "V201",
        a: [3.0, 4.0, 2.0, 3.0],
        b: [6.0, 10.0, 5.0, 1.0],
        points: (3, 3),
        own: Some(&[2.5]),
        wanted: &[(3.0, 5.5), (1.0, 5.5), (1.0, 10.5), (6.0, 10.5)],
        skew: Some(&[-1.5]),
    },
    Case {
        id: "V202",
        a: A,
        b: B,
        points: (1, 2),
        own: Some(&[9.5, 11.5]),
        wanted: &[(7.0, 5.0), (9.0, 5.0), (9.0, 11.635), (14.0, 11.635), (14.0, 11.0)],
        skew: Some(&[-0.5, 0.135]),
    },
    Case {
        id: "V203",
        a: A,
        b: B,
        points: (0, 3),
        own: Some(&[3.5, 9.5]),
        wanted: &[(5.0, 4.0), (5.0, 3.365), (8.0, 3.365), (8.0, 10.0), (12.0, 10.0)],
        skew: Some(&[-0.135, -1.5]),
    },
    Case {
        id: "V204",
        a: A,
        b: B,
        points: (0, 2),
        own: Some(&[3.5, 9.5, 11.5]),
        wanted: &[(5.0, 4.0), (5.0, 3.365), (10.0, 3.365), (10.0, 11.635), (14.0, 11.635), (14.0, 11.0)],
        skew: Some(&[-0.135, 0.5, 0.135]),
    },
    Case {
        id: "V205",
        a: [12.0, 5.0, 4.0, 2.0],
        b: [3.0, 5.0, 4.0, 3.0],
        points: (1, 3),
        own: Some(&[16.5, 4.5, 2.5]),
        wanted: &[(16.0, 6.0), (16.635, 6.0), (16.635, 4.365), (2.365, 4.365), (2.365, 6.5), (3.0, 6.5)],
        skew: Some(&[0.135, -0.135, -0.135]),
    },
    Case {
        id: "V206",
        a: A,
        b: [7.8, 8.0, 4.0, 2.0],
        points: (1, 3),
        own: Some(&[7.5, 7.0, 7.3]),
        wanted: &[(7.0, 5.0), (7.4, 5.0), (7.4, 9.0), (7.8, 9.0)],
        skew: Some(&[-0.1, 0.0, 0.1]),
    },
    Case {
        id: "V207",
        a: A,
        b: B,
        points: (1, 0),
        own: Some(&[]),
        wanted: &[(7.0, 5.0), (9.0, 5.0), (9.0, 7.0), (14.0, 7.0), (14.0, 9.0)],
        skew: None,
    },
    Case {
        id: "V208",
        a: [12.0, 5.0, 4.0, 2.0],
        b: [3.0, 5.0, 4.0, 2.0],
        points: (1, 3),
        own: None,
        wanted: &[(16.0, 6.0), (16.635, 6.0), (16.635, 7.635), (2.365, 7.635), (2.365, 6.0), (3.0, 6.0)],
        skew: None,
    },
];

/// A connector between standard points of two boxes, in centimetres, y down.
struct Case {
    id: &'static str,
    a: Rect,
    b: Rect,
    /// The standard points: 0 up, 1 right, 2 down, 3 left.
    points: (usize, usize),
    /// The free legs of LibreOffice's own route; `None` for a tie.
    own: Option<&'static [f64]>,
    /// The corners of the route DiaCraft draws, its ends among them.
    wanted: &'static [Place],
    /// The skew, in centimetres; `None` when none can say the route.
    skew: Option<&'static [f64]>,
}

/// A box on the page in centimetres: its left, top, width and height.
type Rect = [f64; 4];

/// Hundredths of a millimetre.
fn cm(v: f64) -> f64 {
    (v * 1000.0).round()
}

/// The end at the standard point `point` of a box that paints `line` past its frame.
fn at_side([x, y, w, h]: Rect, point: usize, line: f64) -> Stand {
    let at = [(x + w / 2.0, y), (x + w, y + h / 2.0), (x + w / 2.0, y + h), (x, y + h / 2.0)][point];
    let painted = Bounds::round((cm(x), cm(y)), (cm(x + w), cm(y + h))).grown(cm(line));
    Stand { at: (cm(at.0), cm(at.1)), glue: Some(Glue { way: WAYS[point], painted, room: ROOM }) }
}

/// The page turned over left to right, top to bottom, or both.
fn turned_over(stand: Stand, (across, down): (bool, bool)) -> Stand {
    let over = |at: Place| mirrored(at, (across, down));
    let way = |way: Way| match way {
        Way::Right if across => Way::Left,
        Way::Left if across => Way::Right,
        Way::Up if down => Way::Down,
        Way::Down if down => Way::Up,
        way => way,
    };
    let glue = stand.glue.map(|glue| {
        let b = glue.painted;
        Glue { way: way(glue.way), painted: Bounds::round(over((b.left, b.top)), over((b.right, b.bottom))), room: glue.room }
    });
    Stand { at: over(stand.at), glue }
}

fn mirrored((x, y): Place, (across, down): (bool, bool)) -> Place {
    (if across { -x } else { x }, if down { -y } else { y })
}

/// The corners of a route with no corner twice and none in the middle of a straight run.
fn drawn(corners: &[Place]) -> Vec<Place> {
    let mut out: Vec<Place> = Vec::new();
    for at in corners {
        if out.last() == Some(at) {
            continue;
        }
        if let [.., a, b] = out[..]
            && ((a.0 == b.0 && b.0 == at.0 && (b.1 - a.1) * (at.1 - b.1) > 0.0) || (a.1 == b.1 && b.1 == at.1 && (b.0 - a.0) * (at.0 - b.0) > 0.0))
        {
            out.pop();
        }
        out.push(*at);
    }
    out
}

/// The corners LibreOffice draws with `values`: each free leg of its own route moved by its value.
fn moved(own: &OwnRoute, values: &[f64]) -> Vec<Place> {
    let mut corners = own.corners.clone();
    for (i, value) in values.iter().enumerate() {
        for at in &mut corners[i + 1..=i + 2] {
            if own.is_upright == (i % 2 == 1) {
                at.0 += value;
            } else {
                at.1 += value;
            }
        }
    }
    corners
}

#[test]
fn a_moved_leg_is_said_from_where_libreoffice_puts_it() {
    for Case { id, a, b, points, own, wanted, skew } in &CASES {
        let ends = (at_side(*a, points.0, 0.0), at_side(*b, points.1, 0.0));
        let wanted: Vec<Place> = wanted.iter().map(|at| (cm(at.0), cm(at.1))).collect();
        let first_is_upright = points.0 % 2 == 0;
        for over in [(false, false), (true, false), (false, true), (true, true)] {
            let (start, end) = (turned_over(ends.0, over), turned_over(ends.1, over));
            let route: Vec<Place> = wanted.iter().map(|at| mirrored(*at, over)).collect();
            // A value of an upright leg runs across the page, one of a level leg down it.
            let on_page = |values: &[f64]| -> Vec<f64> {
                let is_over = |i: usize| if first_is_upright == (i % 2 == 1) { over.0 } else { over.1 };
                values.iter().enumerate().map(|(i, v)| if is_over(i) { -cm(*v) } else { cm(*v) }).collect()
            };
            let made = OwnRoute::between(&start, &end, 0.0);
            assert_eq!(made.as_ref().map(OwnRoute::free_places), own.map(on_page), "{id} {over:?}: the own route");
            let values = skews(&route, &start, &end);
            assert_eq!(values, skew.map(on_page), "{id} {over:?}: the skew");
            if let (Some(made), Some(values)) = (made, values) {
                assert_eq!(drawn(&moved(&made, &values)), route, "{id} {over:?}: what is drawn");
            }
            let back = reversed_line(&route);
            let from_the_end = skew.map(|values| on_page(values).into_iter().rev().collect());
            assert_eq!(skews(&back, &end, &start), from_the_end, "{id} {over:?}: from the end to the start");
        }
    }
}

#[test]
fn a_box_ends_where_its_line_does() {
    let (a, b) = ([0.0, 0.0, 4.0, 2.0], [7.0, 5.0, 4.0, 2.0]);
    let own = |(from, to): (usize, usize), (line_a, line_b): (f64, f64)| {
        OwnRoute::between(&at_side(a, from, line_a), &at_side(b, to, line_b), 0.0).unwrap().corners
    };
    let thin = [(2.0, 0.0), (2.0, -0.55), (11.55, -0.55), (11.55, 6.0), (11.0, 6.0)].map(|at| (cm(at.0), cm(at.1)));
    assert_eq!(own((0, 1), (0.05, 0.05)), thin);
    let thick = [(2.0, 0.0), (2.0, -0.75), (11.55, -0.75), (11.55, 6.0), (11.0, 6.0)].map(|at| (cm(at.0), cm(at.1)));
    assert_eq!(own((0, 1), (0.25, 0.05)), thick);
    assert_eq!(own((1, 3), (0.25, 0.05))[1], (cm(5.6), cm(1.0)));
}

/// The room of a style of its own stands beside each shape and above and below it, for the shape at the start and the one at the end.
#[test]
fn a_route_keeps_the_room_its_style_sets() {
    let own = |points: (usize, usize), rooms: [(f64, f64); 2]| {
        let with = |stand: Stand, room| Stand { glue: stand.glue.map(|glue| Glue { room, ..glue }), ..stand };
        OwnRoute::between(&with(at_side(A, points.0, 0.0), rooms[0]), &with(at_side(B, points.1, 0.0), rooms[1]), 0.0).unwrap().free_places()
    };
    assert_eq!(own((1, 3), [ROOM, ROOM]), [9500.0]);
    assert_eq!(own((1, 3), [(1000.0, 500.0), ROOM]), [9750.0]);
    assert_eq!(own((1, 3), [(500.0, 1000.0), (500.0, 0.0)]), [9500.0]);
    assert_eq!(own((2, 0), [(1000.0, 500.0), (0.0, 1000.0)]), [7250.0]);
    assert_eq!(own((1, 1), [ROOM, (700.0, 500.0)]), [16700.0]);
    assert_eq!(own((0, 1), [(500.0, 800.0), (700.0, 500.0)]), [3200.0, 16700.0]);
}

#[test]
fn a_turned_shape_takes_the_room_it_has_on_the_page() {
    // 4 by 2 turned by 30 degrees about its middle: its box is 4.464 by 3.732.
    let painted = Bounds::round((-232.0, -866.0), (4232.0, 2866.0));
    let start = Stand { at: (1500.0, 134.0), glue: Some(Glue { way: Way::Up, painted, room: ROOM }) };
    let end = at_side([10.0, 6.0, 4.0, 2.0], 1, 0.0);
    let own = OwnRoute::between(&start, &end, 0.0).unwrap();
    assert_eq!(own.corners, [(1500.0, 134.0), (1500.0, -1366.0), (14500.0, -1366.0), (14500.0, 7000.0), (14000.0, 7000.0)]);
    let wanted = [(1500.0, 134.0), (1500.0, -866.0), (14800.0, -866.0), (14800.0, 7000.0), (14000.0, 7000.0)];
    assert_eq!(skews(&wanted, &start, &end), Some(vec![500.0, 300.0]));
}

/// A shape that lists its points, left by the side of its box on the page that is nearest to the point, and not by the angle it lists.
#[test]
fn a_listed_point_is_left_by_the_nearest_side() {
    let turned = Bounds::round((3134.0, 2768.0), (6866.0, 7232.0));
    let upright = Bounds::round((3000.0, 4000.0), (7000.0, 6000.0));
    for (id, at, way, painted, own, by) in [
        ("V211", (6000.0, 3268.0), Way::Up, turned, vec![2267.0, 9434.0], vec![-135.0, -500.0]),
        ("V212", (3000.0, 5000.0), Way::Left, upright, vec![2500.0], vec![-135.0]),
        ("V213", (4400.0, 4600.0), Way::Up, upright, vec![3500.0, 9500.0], vec![-135.0, -500.0]),
    ] {
        let (start, end) = (Stand { at, glue: Some(Glue { way, painted, room: ROOM }) }, at_side(B, 3, 0.0));
        let made = OwnRoute::between(&start, &end, 0.0).unwrap();
        assert_eq!(made.free_places().len(), own.len(), "{id}");
        assert!(made.free_places().iter().zip(&own).all(|(a, b)| (a - b).abs() <= 2.0), "{id}: {:?}", made.free_places());
        let wanted = drawn(&moved(&made, &by));
        assert_eq!(skews(&wanted, &start, &end), Some(by.clone()), "{id}");
        assert_eq!(skews(&reversed_line(&wanted), &end, &start), Some(by.into_iter().rev().collect()), "{id}: from the end to the start");
    }
}

/// The naive route of V212, which leaves the flipped shape by its other side, as the angle says.
#[test]
fn a_route_that_leaves_by_another_side_has_no_skew() {
    let painted = Bounds::round((3000.0, 4000.0), (7000.0, 6000.0));
    let start = Stand { at: (3000.0, 5000.0), glue: Some(Glue { way: Way::Left, painted, room: ROOM }) };
    let end = at_side(B, 3, 0.0);
    let through = [(3000.0, 5000.0), (9500.0, 5000.0), (9500.0, 10000.0), (12000.0, 10000.0)];
    assert_eq!(skews(&through, &start, &end), None);
    assert_eq!(skews(&reversed_line(&through), &end, &start), None);
    let past_the_end = [(3000.0, 5000.0), (2000.0, 5000.0), (2000.0, 7500.0), (17000.0, 7500.0), (17000.0, 10000.0), (12000.0, 10000.0)];
    assert_eq!(skews(&past_the_end, &start, &end), None);
}

/// The route round both shapes is not known for a point outside what its own shape paints, or inside what the other does.
#[test]
fn a_route_round_both_shapes_needs_its_points_on_their_shapes() {
    let own = |start: Stand, b: Rect| OwnRoute::between(&start, &at_side(b, 3, 0.0), 0.0).map(|own| own.legs());
    let (from, below) = (at_side(A, 1, 0.0), [2.0, 6.2, 4.0, 3.0]);
    assert_eq!(own(from, below), Some(5));
    assert_eq!(own(Stand { at: (6900.0, 5000.0), ..from }, below), Some(5));
    assert_eq!(own(Stand { at: (7300.0, 5000.0), ..from }, below), None, "outside its own shape");
    assert_eq!(own(from, [6.0, 4.5, 4.0, 4.0]), None, "inside the other shape");
    // A route between the shapes does not look at that.
    assert_eq!(own(Stand { at: (7300.0, 5000.0), ..from }, B), Some(3));
}

#[test]
fn a_leg_of_a_free_end_is_counted_from_the_start_of_the_line() {
    let free = |x: f64, y: f64| Stand { at: (cm(x), cm(y)), glue: None };
    let from = at_side(A, 1, 0.0);
    // Right of the shape: half way from its room to the point.
    let end = free(12.0, 9.0);
    let wanted = [(7000.0, 5000.0), (9000.0, 5000.0), (9000.0, 9000.0), (12000.0, 9000.0)];
    assert_eq!(OwnRoute::between(&from, &end, 0.0).unwrap().free_places(), [9750.0]);
    assert_eq!(skews(&wanted, &from, &end), Some(vec![-750.0]));
    assert_eq!(skews(&reversed_line(&wanted), &end, &from), Some(vec![-750.0]));
    // Behind it: round the nearer side, and round the upper one when both are as near.
    let places = |x: f64, y: f64| OwnRoute::between(&from, &free(x, y), 0.0).unwrap().free_places();
    assert_eq!(places(1.0, 5.5), [7500.0, 6500.0]);
    assert_eq!(places(1.0, 5.0), [7500.0, 3500.0]);
    assert_eq!(places(5.0, 9.0), [7500.0]);
    assert_eq!(places(12.0, 5.0), Vec::<f64>::new());
    let back = OwnRoute::between(&free(1.0, 5.5), &from, 0.0).unwrap();
    assert_eq!((back.free_places(), back.is_upright), (vec![6500.0, 7500.0], true));
    // Both free: half way across the longer distance.
    let both = |to: Stand| OwnRoute::between(&free(1.0, 1.0), &to, 0.0).unwrap();
    assert_eq!((both(free(9.0, 4.0)).free_places(), both(free(9.0, 4.0)).is_upright), (vec![5000.0], false));
    assert_eq!((both(free(4.0, 9.0)).free_places(), both(free(4.0, 9.0)).is_upright), (vec![5000.0], true));
    assert_eq!((both(free(1.0, 9.0)).legs(), both(free(1.0, 9.0)).is_upright), (1, true));
}

fn reversed_line(corners: &[Place]) -> Vec<Place> {
    corners.iter().rev().copied().collect()
}

#[test]
fn a_straight_line_is_said_for_a_route_with_a_leg_between() {
    // Two shapes in line, both ends to the right: LibreOffice goes round the second one.
    let (start, end) = (at_side(A, 1, 0.0), at_side([12.0, 4.0, 4.0, 2.0], 1, 0.0));
    let own = OwnRoute::between(&start, &end, 0.0).unwrap();
    assert_eq!(own.free_places(), [9500.0, 6500.0, 16500.0]);
    let values = skews(&[start.at, end.at], &start, &end).unwrap();
    assert_eq!(values, [0.0, -1500.0, -7000.0]);
    assert_eq!(drawn(&moved(&own, &values)), [start.at, end.at]);
}

#[test]
fn a_route_near_a_change_of_libreoffices_rule_has_no_skew() {
    let skew = |b: Rect, points: (usize, usize)| {
        let (start, end) = (at_side(A, points.0, 0.0), at_side(b, points.1, 0.0));
        let own = OwnRoute::between(&start, &end, 0.0)?;
        // The first free leg moved by 0.2 cm.
        skews(&drawn(&moved(&own, &[200.0])), &start, &end)
    };
    // The room of the two shapes touches with 1 cm between them: just past it LibreOffice goes another way round.
    assert_eq!(skew([8.02, 9.0, 4.0, 2.0], (1, 3)), Some(vec![200.0]));
    assert_eq!(skew([8.004, 9.0, 4.0, 2.0], (1, 3)), None);
    assert_eq!(skew([7.996, 9.0, 4.0, 2.0], (1, 3)), None);
    assert_eq!(skew([7.98, 9.0, 4.0, 2.0], (1, 3)), Some(vec![200.0, 0.0, 0.0]));
    // Two points with one way out, out of line by a hundredth of a millimetre.
    assert_eq!(skew([4.0, 9.0, 4.0, 2.0], (1, 1)), Some(vec![200.0]));
    let (start, end) = (at_side(A, 1, 0.0), at_side([3.5, 4.001, 4.0, 2.0], 1, 0.0));
    assert_eq!(OwnRoute::between(&start, &end, 0.0), None);
}

#[test]
fn every_leg_moved_anywhere_comes_back() {
    let mut seed = 20_261_224_u64;
    let mut next = |most: u32| {
        seed = diacraft_doc::splitmix64(seed);
        f64::from((seed >> 40) as u32 % most)
    };
    let (mut said, mut fewer, mut astray) = (0, 0, 0);
    for _ in 0..20_000 {
        let mut stand = || {
            let rect = [next(200), next(200), 5.0 + next(60), 5.0 + next(60)].map(|v| v / 10.0);
            at_side(rect, next(4) as usize, 0.0)
        };
        let (start, end) = (stand(), stand());
        let Some(own) = OwnRoute::between(&start, &end, 0.0) else { continue };
        let by: Vec<f64> = own.free_places().iter().map(|_| next(8000) - 4000.0).collect();
        let wanted = drawn(&moved(&own, &by));
        let values = skews(&wanted, &start, &end);
        if wanted.len() > 2 && !(leaves(wanted.iter(), &start) && leaves(wanted.iter().rev(), &end)) {
            astray += 1;
            assert_eq!(values, None, "{start:?} {end:?} {by:?}");
        } else if let Some(values) = values {
            said += 1;
            assert_eq!(drawn(&moved(&own, &values)), wanted, "{start:?} {end:?} {by:?}");
        }
        // The first and the last free leg on one line.
        if let [first, _, last] = own.free_places()[..]
            && let Some(values) = skews(&drawn(&moved(&own, &[0.0, 0.0, first - last])), &start, &end)
        {
            fewer += 1;
            let line = drawn(&moved(&own, &values));
            assert!(line.len() <= 4, "{start:?} {end:?}: {line:?}");
        }
    }
    assert!(said > 5_000 && fewer > 200 && astray > 5_000, "{said} {fewer} {astray}");
}

#[test]
fn a_length_that_is_no_length_has_no_skew() {
    let glued = |at, painted| RouteEnd::Glued(GluedEnd { at, standard_way: Some(Way::Right), own_way: None, painted, room: SPACING });
    let route = |x: f64| [Seg::Move((2.0, 9.0)), Seg::Line((x, 9.0)), Seg::Line((x, 5.0)), Seg::Line((6.0, 5.0))];
    let start = glued((2.0, 9.0), [1.0, 8.5, 2.0, 9.5]);
    assert_eq!(line_skew(&route(4.0), 11.0, &[start, RouteEnd::Free], [None; 2]).as_deref(), Some("-0.25cm"));
    for x in [f64::NAN, f64::INFINITY, 1001.0, -1.0e300] {
        assert_eq!(line_skew(&route(x), 11.0, &[start, RouteEnd::Free], [None; 2]), None, "{x}");
        assert_eq!(line_skew(&route(4.0), 11.0, &[glued((2.0, 9.0), [1.0, 8.5, x, 9.5]), RouteEnd::Free], [None; 2]), None, "{x}");
        assert_eq!(line_skew(&route(4.0), 11.0, &[glued((x, 9.0), [1.0, 8.5, 2.0, 9.5]), RouteEnd::Free], [None; 2]), None, "{x}");
        assert_eq!(line_skew(&route(4.0), x, &[start, RouteEnd::Free], [None; 2]).filter(|_| !x.is_finite()), None, "{x}");
    }
    // A route that does not begin where the end is glued, a slanted leg and a curve.
    assert_eq!(line_skew(&route(4.0), 11.0, &[glued((2.0, 8.9), [1.0, 8.5, 2.0, 9.5]), RouteEnd::Free], [None; 2]), None);
    assert_eq!(line_skew(&[Seg::Move((2.0, 9.0)), Seg::Line((6.0, 5.0))], 11.0, &[start, RouteEnd::Free], [None; 2]), None);
    let bend = Seg::Curve((3.0, 9.0), (6.0, 6.0), (6.0, 5.0));
    assert_eq!(line_skew(&[Seg::Move((2.0, 9.0)), bend], 11.0, &[start, RouteEnd::Free], [None; 2]), None);
}

#[test]
fn a_skew_is_said_in_centimetres_with_no_zero_that_says_nothing() {
    assert_eq!(text(&[-1000.0]).as_deref(), Some("-1cm"));
    assert_eq!(text(&[-135.0, 500.0, 0.0]).as_deref(), Some("-0.135cm 0.5cm"));
    assert_eq!(text(&[0.0, 0.0, 1.0]).as_deref(), Some("0cm 0cm 0.001cm"));
    assert_eq!(text(&[0.0, 0.0]), None);
    assert_eq!(text(&[]), None);
}

/// A point the connector names by an id past the four standard ones is one of the shape's own, with a way out of its own.
#[test]
fn a_point_is_left_by_the_way_of_the_id_the_connector_names() {
    let start = GluedEnd { at: (2.0, 9.0), standard_way: Some(Way::Right), own_way: Some(Way::Up), painted: [1.0, 8.5, 2.0, 9.5], room: SPACING };
    let route = [Seg::Move((2.0, 9.0)), Seg::Line((4.0, 9.0)), Seg::Line((4.0, 5.0)), Seg::Line((6.0, 5.0))];
    let skew = |start: GluedEnd, named: Option<u32>| line_skew(&route, 11.0, &[RouteEnd::Glued(start), RouteEnd::Free], [named, None]);
    assert_eq!(skew(start, None).as_deref(), Some("-0.25cm"));
    assert_eq!(skew(start, Some(3)).as_deref(), Some("-0.25cm"));
    assert_eq!(skew(start, Some(4)), None);
    assert_eq!(skew(GluedEnd { own_way: start.standard_way, ..start }, Some(4)).as_deref(), Some("-0.25cm"));
    assert_eq!(skew(GluedEnd { own_way: None, ..start }, Some(4)), None);
    assert_eq!(skew(GluedEnd { standard_way: None, ..start }, Some(1)), None);
}

/// The file is put on paper after the save has written it, so the skew is written in the lengths of the drawing.
#[test]
fn a_skew_of_a_drawing_with_a_scale_is_the_one_on_paper() {
    let ends = |k: f64| {
        let glued = GluedEnd { at: (2.0, 9.0), standard_way: Some(Way::Right), own_way: None, painted: [1.0, 8.5, 2.0, 9.5], room: SPACING };
        let route = [(2.0, 9.0), (4.0, 9.0), (4.0, 5.0), (6.0, 5.0)].map(|(x, y)| (x * k, y * k));
        let [first, rest @ ..] = route;
        let segs: Vec<Seg> = std::iter::once(Seg::Move(first)).chain(rest.map(Seg::Line)).collect();
        line_skew(&segs, 11.0 * k, &[RouteEnd::Glued(glued), RouteEnd::Free], [None; 2])
    };
    for (paper, drawing, want) in [(1.0, 50.0, "-12.5cm"), (1.0, 48.0, "-12cm"), (20.0, 1.0, "-0.0125cm"), (4.0, 1.0, "-0.0625cm")] {
        let scale = Scale::of(paper, drawing);
        assert!(scale.is_some());
        let _scales = InForce::new(None, scale);
        assert_eq!(ends(drawing / paper).as_deref(), Some(want), "{paper} to {drawing}");
    }
}
