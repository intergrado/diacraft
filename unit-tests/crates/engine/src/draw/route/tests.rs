use super::*;

/// The turns a route is asked for: half way, and near either end.
const TURNS: [Option<ZlegEnd>; 3] = [None, Some(ZlegEnd::Begin), Some(ZlegEnd::End)];

/// [`super::route`] on a page with no scale: with a quarter inch for every distance where its leg across stands half way, and half of 0.375 in where it stands near an end.
fn route(b: P, bdir: Option<Dir>, e: P, edir: Option<Dir>, near_end: Option<ZlegEnd>) -> Vec<P> {
    let node = (0.125, 0.125);
    let lengths = if near_end.is_some() { Lengths::of_turns(1.0, (0.375, 0.375), node) } else { Lengths::of_quarter_inches(1.0, node) };
    super::route(b, bdir, e, edir, near_end, &lengths)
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

#[test]
fn a_turn_moves_the_cross_leg_of_a_z_out_of_the_end_it_names() {
    // An inch between shapes, so half an inch out of the end.
    let wide = Lengths::of_turns(1.0, (1.0, 1.0), (0.125, 0.125));
    let line = |b, u: Dir, e, near_end| super::route(b, Some(u), e, Some(u.opposite()), Some(near_end), &wide);
    let (from_begin, from_end) = (line((0.0, 0.0), Dir::Up, (1.0, 5.0), ZlegEnd::Begin), line((0.0, 0.0), Dir::Up, (1.0, 5.0), ZlegEnd::End));
    assert!(near(&from_begin, &[(0.0, 0.0), (0.0, 0.5), (1.0, 0.5), (1.0, 5.0)]), "{from_begin:?}");
    assert!(near(&from_end, &[(0.0, 0.0), (0.0, 4.5), (1.0, 4.5), (1.0, 5.0)]), "{from_end:?}");
    // A level Z that runs to the left and one that runs down: the distance is taken toward the other end.
    let left = line((4.0, 0.0), Dir::Left, (0.0, 2.0), ZlegEnd::Begin);
    assert!(near(&left, &[(4.0, 0.0), (3.5, 0.0), (3.5, 2.0), (0.0, 2.0)]), "{left:?}");
    let down = line((0.0, 5.0), Dir::Down, (1.0, 0.0), ZlegEnd::End);
    assert!(near(&down, &[(0.0, 5.0), (0.0, 0.5), (1.0, 0.5), (1.0, 0.0)]), "{down:?}");
}

#[test]
fn a_turn_is_halved_until_it_and_the_connector_to_shape_fit_in_the_line() {
    // Half of 0.375 in, and 0.125 in past it.
    let page = Lengths::of_turns(1.0, (0.375, 0.375), (0.125, 0.125));
    for (length, turn) in
        [(5.0, 0.1875), (0.32, 0.1875), (0.31, 0.09375), (0.16, 0.09375), (0.15, 0.046_875), (0.08, 0.046_875), (0.044, 0.023_437_5)]
    {
        assert_eq!(page.turn(Dir::Right, length), turn, "{length} in");
    }
    // Exactly at the edge it is the half.
    assert_eq!(Lengths::of_turns(1.0, (0.75, 0.75), (0.125, 0.125)).turn(Dir::Up, 0.5), 0.1875);
    assert_eq!(page.turn(Dir::Left, 0.3125), 0.09375);
    // The Connector to shape counts for a third of the space between shapes at the most, and each axis has its own cells.
    assert_eq!(Lengths::of_turns(1.0, (0.375, 0.375), (0.25, 0.25)).turn(Dir::Right, 0.32), 0.1875);
    let two = Lengths::of_turns(1.0, (0.375, 1.0), (0.125, 0.125));
    assert_eq!((two.turn(Dir::Right, 5.0), two.turn(Dir::Up, 5.0), two.changed_over().turn(Dir::Right, 5.0)), (0.1875, 0.5, 0.5));
    // A line shorter than any person draws still has its leg between its ends.
    for length in [1.0e-5, 1.0e-6, 1.0e-9] {
        let turn = page.turn(Dir::Right, length);
        assert!(turn > 0.0 && turn < length, "{length}: {turn}");
    }
}

#[test]
fn a_turn_no_shorter_than_the_way_or_not_a_length_leaves_the_cross_leg_in_the_middle() {
    for distance in [1.0, 1.01, 3.0, 0.0, -0.25, f64::NAN, f64::INFINITY] {
        for near in [ZlegEnd::Begin, ZlegEnd::End] {
            assert_eq!(crossing(0.0, 1.0, Some(Turn { distance, near })), 0.5, "{distance} {near:?}");
        }
    }
    // One past the middle is still out of the end that it names.
    assert_eq!(crossing(0.0, 1.0, Some(Turn { distance: 0.75, near: ZlegEnd::Begin })), 0.75);
    assert_eq!(crossing(1.0, 0.0, Some(Turn { distance: 0.75, near: ZlegEnd::End })), 0.75);
}

#[test]
fn the_leg_stands_between_two_ends_of_any_size_also_for_a_turn_a_hair_shorter_than_the_way() {
    let sizes = [0.0, 5.0e-324, 1.0e-300, 1.0e-9, 1.0 / 3.0, 1.0, 7.1, 1.0e6, 1.0e16, 1.0e300, f64::MAX];
    let ends: Vec<f64> = sizes.iter().flat_map(|v| [*v, v.next_up(), -v, -v.next_up()]).filter(|v| v.is_finite()).collect();
    for (from, to) in ends.iter().flat_map(|from| ends.iter().map(move |to| (*from, *to))) {
        let way = (to - from).abs();
        for distance in [way.next_down(), way * 0.999, way / 3.0, way, way.next_up(), 1.0e-300, f64::INFINITY] {
            for near in [ZlegEnd::Begin, ZlegEnd::End] {
                let at = crossing(from, to, Some(Turn { distance, near }));
                assert!(at >= from.min(to) && at <= from.max(to), "from {from} to {to}, {distance} near the {near:?}: {at}");
            }
        }
    }
}

#[test]
fn a_turn_plays_no_part_in_a_route_that_is_not_a_z() {
    let page = Lengths::of_quarter_inches(1.0, (0.125, 0.125));
    for (bd, e, ed) in [(Dir::Right, (3.0, 2.0), Dir::Down), (Dir::Right, (0.0, 2.0), Dir::Right), (Dir::Right, (-2.0, 1.0), Dir::Left)] {
        let line = |near_end| super::route((0.0, 0.0), Some(bd), e, Some(ed), near_end, &page);
        assert_eq!(line(Some(ZlegEnd::End)), line(None), "{bd:?} {ed:?}");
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
                            for turn in TURNS {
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
                                for turn in TURNS {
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
        // A Z of hostile numbers on a page of hostile lengths.
        for lengths in [Lengths::of_turns(1.0, (bad, bad), (bad, bad)), Lengths::of_turns(bad, (0.375, 0.375), (0.125, 0.125))] {
            for near_end in TURNS {
                for (b, e) in [((0.0, 0.0), (1.0, bad)), ((0.0, 0.0), (1.0, 1.0)), ((0.0, bad), (1.0, -bad))] {
                    assert!(super::route(b, Some(Dir::Up), e, Some(Dir::Down), near_end, &lengths).len() <= MAX_POINTS);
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
    // Two ends of two signs that differ by more than the largest number, and a turn of an infinite distance, which crossed at an infinity.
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
