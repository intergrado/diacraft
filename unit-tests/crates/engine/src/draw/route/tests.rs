use super::*;

/// [`super::route`] on a page with no scale and no wider Connector to shape.
fn route(b: P, bdir: Option<Dir>, e: P, edir: Option<Dir>, turn: Option<Turn>) -> Vec<P> {
    super::route(b, bdir, e, edir, turn, &Lengths::new(1.0, (0.125, 0.125)))
}

fn near(a: &[P], b: &[P]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| (p.0 - q.0).abs() < 1e-9 && (p.1 - q.1).abs() < 1e-9)
}

#[test]
fn facing_ends_on_a_line_take_one_straight_leg() {
    let r = route((0.0, 0.0), Some(Dir::Right), (4.0, 0.0), Some(Dir::Left), None);
    assert!(near(&r, &[(0.0, 0.0), (4.0, 0.0)]), "{r:?}");
}

#[test]
fn facing_ends_offset_take_a_z_with_its_cross_leg_in_the_middle() {
    let r = route((0.0, 0.0), Some(Dir::Right), (4.0, 2.0), Some(Dir::Left), None);
    assert!(near(&r, &[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (4.0, 2.0)]), "{r:?}");
    let up = route((0.0, 0.0), Some(Dir::Up), (1.0, 5.0), Some(Dir::Down), None);
    assert!(near(&up, &[(0.0, 0.0), (0.0, 2.5), (1.0, 2.5), (1.0, 5.0)]), "{up:?}");
}

#[test]
fn ends_at_right_angles_take_an_l_when_the_corner_is_ahead_of_both() {
    let r = route((0.0, 0.0), Some(Dir::Right), (3.0, 2.0), Some(Dir::Down), None);
    assert!(near(&r, &[(0.0, 0.0), (3.0, 0.0), (3.0, 2.0)]), "{r:?}");
}

#[test]
fn a_corner_behind_one_end_takes_a_detour_that_leaves_by_the_standoff() {
    let r = route((0.0, 0.0), Some(Dir::Right), (-2.0, 2.0), Some(Dir::Up), None);
    assert!(near(&r, &[(0.0, 0.0), (0.25, 0.0), (0.25, 2.25), (-2.0, 2.25), (-2.0, 2.0)]), "{r:?}");
}

#[test]
fn ends_that_leave_the_same_way_take_a_c() {
    let r = route((0.0, 0.0), Some(Dir::Right), (0.0, 2.0), Some(Dir::Right), None);
    assert!(near(&r, &[(0.0, 0.0), (0.25, 0.0), (0.25, 2.0), (0.0, 2.0)]), "{r:?}");
}

#[test]
fn an_end_behind_a_facing_end_takes_an_s_through_the_middle_height() {
    let r = route((0.0, 0.0), Some(Dir::Right), (-2.0, 1.0), Some(Dir::Left), None);
    assert!(near(&r, &[(0.0, 0.0), (0.25, 0.0), (0.25, 0.5), (-2.25, 0.5), (-2.25, 1.0), (-2.0, 1.0)]), "{r:?}");
}

#[test]
fn a_free_end_arrives_facing_the_other_when_it_is_ahead() {
    let r = route((0.0, 0.0), Some(Dir::Right), (3.0, 2.0), None, None);
    assert!(near(&r, &[(0.0, 0.0), (1.5, 0.0), (1.5, 2.0), (3.0, 2.0)]), "{r:?}");
    let both = route((0.0, 0.0), None, (3.0, 2.0), None, None);
    assert!(near(&both, &[(0.0, 0.0), (1.5, 0.0), (1.5, 2.0), (3.0, 2.0)]), "{both:?}");
    let tall = route((0.0, 0.0), None, (1.0, 5.0), None, None);
    assert!(near(&tall, &[(0.0, 0.0), (0.0, 2.5), (1.0, 2.5), (1.0, 5.0)]), "{tall:?}");
}

#[test]
fn the_ends_meeting_is_a_connector_of_no_length() {
    let r = route((1.0, 1.0), Some(Dir::Right), (1.0, 1.0), Some(Dir::Left), None);
    assert!(near(&r, &[(1.0, 1.0), (1.0, 1.0)]), "{r:?}");
}

#[test]
fn a_direction_is_the_nearest_axis() {
    assert_eq!(Dir::from_vector(0.9, 0.3), Some(Dir::Right));
    assert_eq!(Dir::from_vector(-0.2, 0.7), Some(Dir::Up));
    assert_eq!(Dir::from_vector(-1.0, -1.0), Some(Dir::Left), "a tie goes to x");
    assert_eq!(Dir::from_vector(0.0, 0.0), None);
    assert_eq!(Dir::from_vector(f64::NAN, 1.0), None);
}

#[test]
fn lengths_equal_but_for_their_last_bits_are_equally_long_and_the_way_is_along_x() {
    // A diagonal of 26 mm each way, as a page of another scale makes it: the two lengths differ by the rounding of the arithmetic.
    let short = 1.023_622_047_244_094_4_f64;
    let long = short * (1.0 + 2.0 * f64::EPSILON);
    assert!(long > short);
    for (x_sign, y_sign, want) in [(1.0, 1.0, Dir::Right), (-1.0, 1.0, Dir::Left), (-1.0, -1.0, Dir::Left), (1.0, -1.0, Dir::Right)] {
        assert_eq!(Dir::from_vector(x_sign * short, y_sign * long), Some(want), "upright the longer by a last bit");
        assert_eq!(Dir::from_vector(x_sign * long, y_sign * short), Some(want), "level the longer by a last bit");
    }
    // Two thousandths of a millionth longer is longer.
    assert_eq!(Dir::from_vector(short, short * (1.0 + 2.0e-9)), Some(Dir::Up));
    assert_eq!(Dir::from_vector(-short, -short * (1.0 + 2.0e-9)), Some(Dir::Down));
}

/// The turns a route is asked for: none, and, where its ends face each other and so can take a Z, one out of either end.
fn turns(bd: Option<Dir>, ed: Option<Dir>) -> Vec<Option<Turn>> {
    let mut out = vec![None];
    if bd.is_some_and(|b| Some(b.opposite()) == ed) {
        out.extend([ZlegEnd::Begin, ZlegEnd::End].map(|near| Some(Turn { distance: 0.1875, near })));
    }
    out
}

#[test]
fn a_turn_moves_the_cross_leg_of_a_z_out_of_the_end_it_names() {
    let turned = |near| route((0.0, 0.0), Some(Dir::Up), (1.0, 5.0), Some(Dir::Down), Some(Turn { distance: 0.5, near }));
    let (from_begin, from_end) = (turned(ZlegEnd::Begin), turned(ZlegEnd::End));
    assert!(near(&from_begin, &[(0.0, 0.0), (0.0, 0.5), (1.0, 0.5), (1.0, 5.0)]), "{from_begin:?}");
    assert!(near(&from_end, &[(0.0, 0.0), (0.0, 4.5), (1.0, 4.5), (1.0, 5.0)]), "{from_end:?}");
    // A level Z that runs to the left and one that runs down: the distance is taken toward the other end.
    let left = route((4.0, 0.0), Some(Dir::Left), (0.0, 2.0), Some(Dir::Right), Some(Turn { distance: 0.5, near: ZlegEnd::Begin }));
    assert!(near(&left, &[(4.0, 0.0), (3.5, 0.0), (3.5, 2.0), (0.0, 2.0)]), "{left:?}");
    let down = route((0.0, 5.0), Some(Dir::Down), (1.0, 0.0), Some(Dir::Up), Some(Turn { distance: 0.5, near: ZlegEnd::End }));
    assert!(near(&down, &[(0.0, 5.0), (0.0, 0.5), (1.0, 0.5), (1.0, 0.0)]), "{down:?}");
}

#[test]
fn a_turn_longer_than_half_the_way_or_not_a_length_leaves_the_cross_leg_in_the_middle() {
    let middle = [(0.0, 0.0), (0.0, 0.5), (1.0, 0.5), (1.0, 1.0)];
    for distance in [0.51, 3.0, 0.0, -0.25, f64::NAN, f64::INFINITY] {
        for near_end in [ZlegEnd::Begin, ZlegEnd::End] {
            let r = route((0.0, 0.0), Some(Dir::Up), (1.0, 1.0), Some(Dir::Down), Some(Turn { distance, near: near_end }));
            assert!(near(&r, &middle), "{distance} {near_end:?}: {r:?}");
        }
    }
    // Half the way exactly is the middle from either end.
    let half = route((0.0, 0.0), Some(Dir::Up), (1.0, 1.0), Some(Dir::Down), Some(Turn { distance: 0.5, near: ZlegEnd::End }));
    assert!(near(&half, &middle), "{half:?}");
}

#[test]
fn a_turn_plays_no_part_in_a_route_that_is_not_a_z() {
    let turn = Some(Turn { distance: 0.5, near: ZlegEnd::End });
    for (bd, e, ed) in [(Dir::Right, (3.0, 2.0), Dir::Down), (Dir::Right, (0.0, 2.0), Dir::Right), (Dir::Right, (-2.0, 1.0), Dir::Left)] {
        let r = route((0.0, 0.0), Some(bd), e, Some(ed), turn);
        assert_eq!(r, route((0.0, 0.0), Some(bd), e, Some(ed), None), "{bd:?} {ed:?}");
    }
}

/// A box from its left and right sides, one unit tall, it: its corners round it.
fn spanning(low: f64, high: f64) -> Quad {
    [(low, 0.0), (high, 0.0), (high, 1.0), (low, 1.0)]
}

#[test]
fn the_leg_stays_near_the_end_while_the_boxes_nearly_meet_across_and_near_the_begin_otherwise() {
    // The gap between a box from 0 to 2 and one from `2 + s`: s is how far apart they stand, below 0 how much they overlap.
    for (s, want) in [
        (-0.30, ZlegEnd::Begin),
        (-0.25, ZlegEnd::Begin),
        (-0.20, ZlegEnd::End),
        (0.0, ZlegEnd::End),
        (0.25, ZlegEnd::End),
        (0.45, ZlegEnd::Begin),
        (0.50, ZlegEnd::Begin),
    ] {
        let (a, b) = (spanning(0.0, 2.0), spanning(2.0 + s, 4.0 + s));
        assert_eq!(zleg_end(&a, &b, Axis::X), want, "the boxes {s} apart");
        // The gap is the same read from the other box.
        assert_eq!(zleg_end(&b, &a, Axis::X), want, "the boxes {s} apart, the other way round");
        // The same boxes turned a quarter turn, the gap along y.
        let turned = |q: Quad| q.map(|(x, y)| (y, x));
        assert_eq!(zleg_end(&turned(a), &turned(b), Axis::Y), want, "the boxes {s} apart along y");
    }
    // The gap of a vector as the cells give it: 4.6 - 4.35 is not exactly 0.25.
    assert_eq!(zleg_end(&spanning(1.85, 4.35), &spanning(4.6, 7.1), Axis::X), ZlegEnd::End, "0.25 apart");
    assert_eq!(zleg_end(&spanning(2.35, 4.85), &spanning(4.6, 7.1), Axis::X), ZlegEnd::Begin, "overlapping by 0.25");
}

#[test]
fn boxes_of_hostile_numbers_keep_the_leg_near_the_begin() {
    let good = spanning(0.0, 1.0);
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let broken = [(bad, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        assert_eq!(zleg_end(&broken, &good, Axis::X), ZlegEnd::Begin, "{bad}");
        assert_eq!(zleg_end(&good, &broken, Axis::X), ZlegEnd::Begin, "{bad}");
        assert_eq!(zleg_end(&[(bad, bad); 4], &[(bad, bad); 4], Axis::Y), ZlegEnd::Begin, "{bad}");
    }
    for huge in [1.0e308, -1.0e308] {
        // Finite but far past any page: one end or the other, and no panic.
        let _ = zleg_end(&spanning(-huge, huge), &spanning(huge, -huge), Axis::X);
    }
}

#[test]
fn every_route_is_made_of_horizontal_and_vertical_legs_between_the_ends() {
    let dirs = [None, Some(Dir::Right), Some(Dir::Up), Some(Dir::Left), Some(Dir::Down)];
    let coords = [-3.0, -0.5, 0.0, 0.25, 1.0, 2.5];
    for bd in dirs {
        for ed in dirs {
            for &bx in &coords {
                for &by in &coords {
                    for &ex in &coords {
                        for &ey in &coords {
                            for turn in turns(bd, ed) {
                                let r = route((bx, by), bd, (ex, ey), ed, turn);
                                assert!((2..=MAX_POINTS).contains(&r.len()), "{bd:?} {ed:?} {turn:?}: {r:?}");
                                assert_eq!(r.first(), Some(&(bx, by)));
                                assert_eq!(r.last(), Some(&(ex, ey)));
                                for w in r.windows(2) {
                                    let straight = (w[0].0 - w[1].0).abs() < 1e-9 || (w[0].1 - w[1].1).abs() < 1e-9;
                                    assert!(straight, "a slanted leg in {bd:?} {ed:?} {turn:?} ({bx},{by}) to ({ex},{ey}): {r:?}");
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// What is wrong with a route, if anything: a repeated vertex or a zero-length leg, a leg that doubles back on the one before it, or two
/// legs on one line that overlap.
fn flaw(points: &[P]) -> Option<String> {
    let len = |a: P, b: P| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
    for w in points.windows(2) {
        if len(w[0], w[1]) < 1e-9 {
            return Some(format!("a zero-length leg at {:?}", w[0]));
        }
    }
    for w in points.windows(3) {
        let (a, b) = (sub(w[1], w[0]), sub(w[2], w[1]));
        if (a.0 * b.1 - a.1 * b.0).abs() < 1e-9 && dot(a, b) < 0.0 {
            return Some(format!("doubles back at {:?}", w[1]));
        }
    }
    let legs: Vec<(P, P)> = points.windows(2).map(|w| (w[0], w[1])).collect();
    for (i, a) in legs.iter().enumerate() {
        for b in legs.iter().skip(i + 2) {
            let overlap = |lo1: f64, hi1: f64, lo2: f64, hi2: f64| lo1.max(lo2) < hi1.min(hi2) - 1e-9;
            let same_y = (a.0.1 - a.1.1).abs() < 1e-9 && (b.0.1 - b.1.1).abs() < 1e-9 && (a.0.1 - b.0.1).abs() < 1e-9;
            let same_x = (a.0.0 - a.1.0).abs() < 1e-9 && (b.0.0 - b.1.0).abs() < 1e-9 && (a.0.0 - b.0.0).abs() < 1e-9;
            if same_y && overlap(a.0.0.min(a.1.0), a.0.0.max(a.1.0), b.0.0.min(b.1.0), b.0.0.max(b.1.0)) {
                return Some(format!("overlapping legs on y {}", a.0.1));
            }
            if same_x && overlap(a.0.1.min(a.1.1), a.0.1.max(a.1.1), b.0.1.min(b.1.1), b.0.1.max(b.1.1)) {
                return Some(format!("overlapping legs on x {}", a.0.0));
            }
        }
    }
    None
}

#[test]
fn no_route_repeats_a_vertex_doubles_back_or_runs_over_itself() {
    let dirs = [None, Some(Dir::Right), Some(Dir::Up), Some(Dir::Left), Some(Dir::Down)];
    let mut failures: Vec<String> = Vec::new();
    let mut total = 0_u32;
    // Quarter steps, so that the standoff of 0.25 lands exactly on the other end's coordinates and legs line up; eighths, so that ends are
    // closer than a standoff; tenths and twentieths, which land on nothing.
    for step in [0.25, 0.125, 0.1, 0.05] {
        let coords: Vec<f64> = (-4..=6).map(|i| f64::from(i) * step).collect();
        for bd in dirs {
            for ed in dirs {
                for &bx in &coords {
                    for &by in &coords {
                        for &ex in &coords {
                            for &ey in &coords {
                                if bx == ex && by == ey {
                                    continue;
                                }
                                for turn in turns(bd, ed) {
                                    total += 1;
                                    let r = route((bx, by), bd, (ex, ey), ed, turn);
                                    if let Some(why) = flaw(&r) {
                                        failures.push(format!("{bd:?} ({bx},{by}) -> {ed:?} ({ex},{ey}) {turn:?}: {why}: {r:?}"));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let shown: Vec<String> = failures.iter().take(12).cloned().collect();
    assert!(failures.is_empty(), "{} of {total} routes are flawed, for example:\n{}", failures.len(), shown.join("\n"));
}

#[test]
fn a_detour_around_ends_that_line_up_leaves_and_arrives_along_the_ends_directions() {
    // Two right edges at one height, one ahead of the other: the route that went out and straight back is a hook above them.
    let r = route((0.0, 0.0), Some(Dir::Right), (2.0, 0.0), Some(Dir::Right), None);
    assert!(flaw(&r).is_none(), "{r:?}");
    assert_eq!(r.first(), Some(&(0.0, 0.0)));
    assert_eq!(r.last(), Some(&(2.0, 0.0)));
    assert!(r[1].0 > 0.0 && r[1].1 == 0.0, "it leaves to the right: {r:?}");
    let n = r.len();
    assert!(r[n - 2].0 > 2.0 && r[n - 2].1 == 0.0, "and arrives from the right: {r:?}");
    // Facing ends at one height, the target behind: an S with a jog, not a line that goes out and back through both.
    let s = route((0.0, 0.0), Some(Dir::Right), (-2.0, 0.0), Some(Dir::Left), None);
    assert!(flaw(&s).is_none(), "{s:?}");
    assert_eq!((s[1], s[s.len() - 2]), ((0.25, 0.0), (-2.25, 0.0)));
    // Ends that meet are a connector of no length, the one route with a repeated vertex.
    assert_eq!(route((1.0, 1.0), Some(Dir::Right), (1.0, 1.0), Some(Dir::Right), None), vec![(1.0, 1.0), (1.0, 1.0)]);
}

#[test]
fn hostile_numbers_do_not_panic_or_grow() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1.0e300, -1.0e300] {
        let r = route((bad, 0.0), Some(Dir::Right), (0.0, bad), Some(Dir::Up), None);
        assert!(r.len() <= MAX_POINTS);
        // A turn of hostile numbers on a Z of hostile numbers.
        for distance in [bad, 0.1875] {
            for near in [ZlegEnd::Begin, ZlegEnd::End] {
                let turn = Some(Turn { distance, near });
                for (b, e) in [((0.0, 0.0), (1.0, bad)), ((0.0, 0.0), (1.0, 1.0)), ((0.0, bad), (1.0, -bad))] {
                    assert!(route(b, Some(Dir::Up), e, Some(Dir::Down), turn).len() <= MAX_POINTS);
                }
            }
        }
    }
}

#[test]
fn ends_further_out_than_half_the_largest_number_cross_between_them() {
    // Kani's counterexample: two ends of one sign that add up past the largest number, and a turn that does not fit. Half way was -inf.
    let (from, to) = (-1.783_649e308, -1.404_448e306);
    for turn in [None, Some(Turn { distance: -1.25e263, near: ZlegEnd::Begin })] {
        let at = crossing(from, to, turn);
        assert!(at.is_finite() && at >= from && at <= to, "{at}");
        assert_eq!(at, from / 2.0 + to / 2.0);
    }
    // Two ends of two signs that differ by more than the largest number fit a turn of an infinite distance, which crossed at an infinity.
    for near in [ZlegEnd::Begin, ZlegEnd::End] {
        assert_eq!(crossing(-f64::MAX, f64::MAX, Some(Turn { distance: f64::INFINITY, near })), 0.0);
    }
    // Ends a drawing has cross where they did, bit for bit.
    assert_eq!(crossing(1.0, 4.0, None).to_bits(), 2.5f64.to_bits());
    assert_eq!(crossing(0.1, 0.3, None).to_bits(), ((0.1f64 + 0.3) / 2.0).to_bits());
    assert_eq!(crossing(0.0, 10.0, Some(Turn { distance: 1.0, near: ZlegEnd::End })), 9.0);
}

/// A way of the page is told in the frame of a group by the group's turn and mirror, in each of the eight poses of the quarter turns: what the frame calls Right, Up, Left
/// and Down for the page's four ways.
#[test]
fn a_way_of_the_page_is_told_in_the_frame_of_each_quarter_turned_or_mirrored_group() {
    use crate::draw::read::Pose;
    use Dir::{Down, Left, Right, Up};
    // By quarter turns counterclockwise and whether the group is mirrored (`FlipX`, which comes before the turn).
    let cases: [(u8, bool, [Dir; 4]); 8] = [
        (0, false, [Right, Up, Left, Down]),
        (1, false, [Down, Right, Up, Left]),
        (2, false, [Left, Down, Right, Up]),
        (3, false, [Up, Left, Down, Right]),
        (0, true, [Left, Up, Right, Down]),
        (1, true, [Down, Left, Up, Right]),
        (2, true, [Right, Down, Left, Up]),
        (3, true, [Up, Right, Down, Left]),
    ];
    for (quarters, mirrored, want) in cases {
        let angle = f64::from(quarters) * std::f64::consts::FRAC_PI_2;
        let pose = Pose { pin: (7.0, 3.0), loc: (1.0, 2.0), angle, flip_x: mirrored, flip_y: false };
        let got = [Right, Up, Left, Down].map(|way| way.in_frame(|v| pose.down_vector(v)));
        assert_eq!(got, want, "{quarters} quarter turns, mirrored {mirrored}");
    }
}

/// A group turned by other than a quarter turn has the way of the frame nearest the page's.
#[test]
fn a_way_of_the_page_in_a_group_turned_by_30_or_60_degrees_is_the_nearest_of_the_frames_four() {
    use crate::draw::read::Pose;
    let turned = |degrees: f64| Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle: degrees.to_radians(), flip_x: false, flip_y: false };
    assert_eq!(Dir::Right.in_frame(|v| turned(30.0).down_vector(v)), Dir::Right);
    assert_eq!(Dir::Right.in_frame(|v| turned(60.0).down_vector(v)), Dir::Down);
    assert_eq!(Dir::Up.in_frame(|v| turned(-60.0).down_vector(v)), Dir::Left);
}
