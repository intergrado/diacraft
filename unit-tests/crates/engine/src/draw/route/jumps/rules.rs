//! The line jump rules as tables, each row a case: which of two crossing lines jumps, where, how long and how high.

use super::super::*;
use super::{part, settings, unturned};

/// A jump on a line of [`at_angle`]: how far along it starts, how long it is, and the way it bulges, in degrees.
type Found = (f64, f64, f64);

/// A row of the table of the pairs: the page's `LineJumpCode`, `DirX` and `DirY`, the degrees of the first and the second line, and the jump there is (0 the first, 1 the
/// second), with where it starts, how long it is and the way it bulges.
type Pair = (u32, u32, u32, f64, f64, Option<(usize, Found)>);

/// The settings of a page whose chord is `chord` on level and upright legs.
fn chord_of(chord: f64) -> Settings {
    Settings { factor: (chord / 0.2, chord / 0.2), ..settings() }
}

/// The segments of the path of `me` over `others`.
fn path(me: &Part, others: &[&Part], page: &Settings) -> Vec<Seg> {
    let mut work = MAX_WORK;
    path_of(me, others, page, &mut work).unwrap()
}

/// The jumps of `me` over `others`: where each starts and ends on the page.
fn hops(me: &Part, others: &[&Part], page: &Settings) -> Vec<(P, P)> {
    let mut found = Vec::new();
    let mut pen = me.points[0];
    for (i, seg) in path(me, others, page).iter().enumerate() {
        let (to, is_hop) = match seg {
            Seg::Move(to) => (*to, i > 0),
            Seg::Line(to) | Seg::Spline { to, .. } => (*to, false),
            Seg::Arc { to, .. } | Seg::Poly { to, .. } => (*to, true),
        };
        if is_hop {
            found.push((pen, to));
        }
        pen = to;
    }
    found
}

/// Each row: what it shows, the chord, the points of the crossed line, and whether the level line from x 2 to x 6 at y 4 jumps over it.
#[test]
fn a_jump_is_made_only_where_the_crossed_line_goes_on_half_a_chord_past_it() {
    let level = part(1, 0, &[(2.0, 4.0), (6.0, 4.0)], unturned());
    let rows: &[(&str, f64, &[P], bool)] = &[
        ("it ends 0.049 below", 0.1, &[(4.0, 7.0), (4.0, 3.951)], false),
        ("it ends 0.051 below", 0.1, &[(4.0, 7.0), (4.0, 3.949)], true),
        ("it begins 0.049 below", 0.1, &[(4.0, 3.951), (4.0, 7.0)], false),
        ("it begins 0.051 below", 0.1, &[(4.0, 3.949), (4.0, 7.0)], true),
        ("it ends 0.049 above", 0.1, &[(4.0, 1.0), (4.0, 4.049)], false),
        ("chord 0.05, it ends 0.024 below", 0.05, &[(4.0, 7.0), (4.0, 3.976)], false),
        ("chord 0.05, it ends 0.026 below", 0.05, &[(4.0, 7.0), (4.0, 3.974)], true),
        ("chord 0.2, it ends 0.099 below", 0.2, &[(4.0, 7.0), (4.0, 3.901)], false),
        ("chord 0.2, it ends 0.101 below", 0.2, &[(4.0, 7.0), (4.0, 3.899)], true),
        ("a corner 0.03 past the crossing is no end", 0.1, &[(4.0, 1.0), (4.0, 4.03), (5.0, 4.03)], true),
        ("a corner 0.03 past and an end 0.01 after it", 0.1, &[(4.0, 1.0), (4.0, 4.03), (4.01, 4.03)], false),
    ];
    for (what, chord, points, jumps) in rows {
        let crossed = part(2, 1, points, unturned());
        assert_eq!(!hops(&level, &[&crossed], &chord_of(*chord)).is_empty(), *jumps, "{what}");
    }
}

/// The upright lines across the level line, from y 1 to y 7 at each x of `at`, the higher ones in the drawing order last.
fn uprights(at: &[f64]) -> Vec<Part> {
    at.iter().zip(2..).map(|(x, id)| part(id, usize::try_from(id).unwrap(), &[(*x, 1.0), (*x, 7.0)], unturned())).collect()
}

/// Each row: what it shows, the x of the upright lines across the level line from x 2 to x 6 at y 4, and the jumps of that line, each as where it starts and how long it is.
/// The chord is 0.1.
#[test]
fn crossings_nearer_than_a_chord_make_one_jump_from_half_a_chord_before_the_first_to_half_a_chord_after_the_last() {
    let level = part(1, 0, &[(2.0, 4.0), (6.0, 4.0)], unturned());
    type Chain = (&'static str, &'static [f64], &'static [(f64, f64)]);
    let rows: &[Chain] = &[
        ("one", &[4.0], &[(3.95, 0.1)]),
        ("two 0.05 apart", &[4.0, 4.05], &[(3.95, 0.15)]),
        ("three 0.05 apart", &[4.0, 4.05, 4.1], &[(3.95, 0.2)]),
        ("0.099 apart", &[4.0, 4.099], &[(3.95, 0.199)]),
        ("0.101 apart", &[4.0, 4.101], &[(3.95, 0.1), (4.051, 0.1)]),
        ("a chord apart", &[4.0, 4.1], &[(3.95, 0.1), (4.05, 0.1)]),
        ("the first has no room", &[2.02, 2.1], &[(2.05, 0.1)]),
        ("both have room", &[2.06, 2.14], &[(2.01, 0.18)]),
        ("a chain that begins without room", &[2.02, 2.07, 2.12], &[(2.02, 0.15)]),
        ("a chain that ends without room", &[5.88, 5.93, 5.98], &[(5.83, 0.15)]),
        ("two chains", &[3.0, 3.05, 5.0, 5.05], &[(2.95, 0.15), (4.95, 0.15)]),
    ];
    for (what, at, jumps) in rows {
        let crossed = uprights(at);
        let order: [Vec<&Part>; 2] = [crossed.iter().collect(), crossed.iter().rev().collect()];
        for others in &order {
            let found = hops(&level, others, &chord_of(0.1));
            assert_eq!(found.len(), jumps.len(), "{what}: {found:?}");
            for ((from, to), (x, long)) in found.iter().zip(jumps.iter()) {
                assert!((from.0 - x).abs() < 1.0e-9 && (to.0 - from.0 - long).abs() < 1.0e-9, "{what}: from {x}, {long} long: {found:?}");
            }
        }
    }
    // Two legs of one connector, a U, cross the level line 0.05 apart: one jump over both.
    let u_turn = part(2, 1, &[(4.0, 7.0), (4.0, 1.0), (4.05, 1.0), (4.05, 7.0)], unturned());
    let found = hops(&level, &[&u_turn], &chord_of(0.1));
    assert_eq!(found.len(), 1, "a U: {found:?}");
    assert!((found[0].0.0 - 3.95).abs() < 1.0e-9 && (found[0].1.0 - 4.1).abs() < 1.0e-9, "a U: {found:?}");
    // A connector's own legs that cross each other are no crossing of two connectors.
    let knot = part(1, 0, &[(2.0, 4.0), (6.0, 4.0), (6.0, 6.0), (4.0, 6.0), (4.0, 2.0)], unturned());
    assert!(hops(&knot, &[&knot], &chord_of(0.1)).is_empty());
}

/// A jump over two crossings 0.05 apart is 0.15 long and 0.075 high in every look.
#[test]
fn every_look_of_a_long_jump_grows_with_it() {
    let level = part(1, 0, &[(2.0, 4.0), (6.0, 4.0)], unturned());
    let crossed = uprights(&[4.0, 4.05]);
    let others: Vec<&Part> = crossed.iter().collect();
    let jump = |style: u32| {
        let segs = path(&level, &others, &Settings { style, ..chord_of(0.1) });
        assert_eq!(segs.len(), 4, "style {style}: {segs:?}");
        segs[2].clone()
    };
    let near = |a: &[P], b: &[P]| a.len() == b.len() && a.iter().zip(b).all(|(p, q)| (p.0 - q.0).hypot(p.1 - q.1) < 1.0e-9);
    let Seg::Arc { to, bow } = jump(0) else { panic!("an arc") };
    assert!(near(&[to], &[(4.1, 4.0)]) && (bow + 0.075).abs() < 1.0e-9, "{to:?} {bow}");
    let Seg::Move(to) = jump(2) else { panic!("a gap") };
    assert!(near(&[to], &[(4.1, 4.0)]), "{to:?}");
    let Seg::Poly { via, .. } = jump(3) else { panic!("a square") };
    assert!(near(&via, &[(3.95, 4.075), (4.1, 4.075)]), "{via:?}");
    let Seg::Poly { via, .. } = jump(4) else { panic!("two sides") };
    assert!(near(&via, &[(4.025, 4.075)]), "{via:?}");
}

/// Lines a chord apart make jumps that touch, and there a rounding would put the second a little behind the end of the first; one that has just half a chord to the start of its
/// leg could begin a little before the leg. A route that steps back is not read as legs and jumps, so its jumps would stay for good.
#[test]
fn a_jump_never_begins_before_the_end_of_the_one_before_it_or_before_its_leg() {
    let level = part(1, 0, &[(2.0, 4.0), (6.0, 4.0)], unturned());
    for (at, jumps) in [(&[2.22, 2.32][..], 2), (&[2.47, 2.57], 2), (&[2.05 - 1.0e-12], 1)] {
        let crossed = uprights(at);
        let found = hops(&level, &crossed.iter().collect::<Vec<_>>(), &chord_of(0.1));
        assert_eq!(found.len(), jumps, "{at:?}: {found:?}");
        let mut reached = 2.0;
        for (from, to) in &found {
            assert!(from.0 >= reached, "{at:?}: {found:?}");
            reached = to.0;
        }
    }
}

/// A line 4 inches long at `degrees` to the level, its middle at (4, 4).
fn at_angle(id: u32, stack: usize, degrees: f64) -> Part {
    let (sin, cos) = degrees.to_radians().sin_cos();
    part(id, stack, &[(4.0 - 2.0 * cos, 4.0 - 2.0 * sin), (4.0 + 2.0 * cos, 4.0 + 2.0 * sin)], unturned())
}

/// The jumps of `me` over `other`, each as [`Found`].
fn found_on(me: &Part, other: &Part, page: &Settings) -> Vec<Found> {
    let mut pen = me.points[0];
    let mut found = Vec::new();
    for seg in path(me, &[other], page) {
        let to = match seg {
            Seg::Move(to) | Seg::Line(to) | Seg::Poly { to, .. } | Seg::Spline { to, .. } => to,
            Seg::Arc { to, bow } => {
                let (dx, dy) = (to.0 - pen.0, to.1 - pen.1);
                let long = dx.hypot(dy);
                // A negative `A` bulges to the left of the way the leg runs.
                let side = if bow < 0.0 { (-dy, dx) } else { (dy, -dx) };
                let start = (pen.0 - me.points[0].0).hypot(pen.1 - me.points[0].1);
                found.push((start, long, side.1.atan2(side.0).to_degrees().rem_euclid(360.0)));
                to
            }
        };
        pen = to;
    }
    found
}

/// Asserts each row of `rows`, the chord 0.06 on a level leg and 0.12 on an upright one.
fn pairs_hold(rows: &[Pair]) {
    for (code, dir_x, dir_y, first, second, jump) in rows {
        let page = Settings { code: *code, style: 0, factor: (0.48, 0.96), spacing: (0.125, 0.125), dir: (*dir_x, *dir_y) };
        let lines = [at_angle(1, 0, *first), at_angle(2, 1, *second)];
        let got = [found_on(&lines[0], &lines[1], &page), found_on(&lines[1], &lines[0], &page)];
        let what = format!("code {code}, dir ({dir_x}, {dir_y}), {first} and {second} degrees");
        let Some((who, (from, long, side))) = jump else {
            assert!(got.iter().all(Vec::is_empty), "{what}: none: {got:?}");
            continue;
        };
        assert!(got[1 - *who].is_empty() && got[*who].len() == 1, "{what}: line {who} jumps: {got:?}");
        let (start, length, bulge) = got[*who][0];
        let turn = (bulge - side + 180.0).rem_euclid(360.0) - 180.0;
        assert!(
            (start - from).abs() < 1.0e-6 && (length - long).abs() < 1.0e-6 && turn.abs() < 1.0e-6,
            "{what}: {:?}, not {:?}",
            got[*who][0],
            (from, long, side)
        );
    }
}

/// A line at more than 45 degrees to the level takes the chord and the side of an upright one.
#[test]
fn a_line_at_more_than_45_degrees_takes_the_upright_chord_and_side() {
    pairs_hold(&[
        (1, 0, 0, 90.0, 80.0, Some((1, (1.94, 0.12, 170.0)))),
        (1, 0, 0, 0.0, 60.0, Some((0, (1.97, 0.06, 90.0)))),
        (2, 0, 0, 0.0, 60.0, Some((1, (1.94, 0.12, 150.0)))),
        (2, 0, 0, 20.0, 70.0, Some((1, (1.94, 0.12, 160.0)))),
        (2, 0, 0, 40.0, 130.0, Some((1, (1.94, 0.12, 40.0)))),
        // Page code 4: the second, higher in the drawing order, jumps.
        (4, 0, 2, 123.0, 46.0, Some((1, (1.94, 0.12, 316.0)))),
        (4, 0, 2, 168.0, 91.0, Some((1, (1.94, 0.12, 1.0)))),
        (4, 0, 1, 172.0, 95.0, Some((1, (1.94, 0.12, 5.0)))),
        (4, 0, 1, 171.0, 94.0, Some((1, (1.94, 0.12, 184.0)))),
        (4, 2, 0, 121.0, 44.0, Some((1, (1.97, 0.06, 314.0)))),
        // 45 degrees is level still; the side of an upright line is not its.
        (4, 0, 2, 0.0, 45.0, Some((1, (1.97, 0.06, 135.0)))),
        // Nearly upright (run less than 0.08 of the rise) jumps to the left, any other to the side that looks up.
        (4, 0, 1, 0.0, 94.5, Some((1, (1.94, 0.12, 184.5)))),
        (4, 0, 1, 0.0, 94.6, Some((1, (1.94, 0.12, 4.6)))),
    ]);
}

/// Each row: the own code of the level line, drawn first, and of the upright one, and the line that jumps under each of the page's codes 0 to 5.
#[test]
fn a_connector_whose_own_code_is_2_jumps_whatever_the_page_says_and_two_of_them_leave_it_to_the_page() {
    let (all_first, all_second, none) = ([Some(0); 6], [Some(1); 6], [None; 6]);
    let rows: &[(u32, u32, [Option<usize>; 6])] = &[
        (2, 0, all_first),
        (0, 2, all_second),
        (2, 2, [None, Some(0), Some(1), Some(1), Some(1), Some(0)]),
        (2, 1, all_first),
        (1, 2, all_second),
        (2, 3, all_first),
        (3, 2, all_second),
        (2, 4, none),
        (4, 2, none),
    ];
    for (first, second, jumps) in rows {
        for (code, jumper) in (0..).zip(jumps) {
            let page = Settings { code, ..chord_of(0.1) };
            let level = Part { code: *first, ..part(1, 0, &[(2.0, 4.0), (6.0, 4.0)], unturned()) };
            let upright = Part { code: *second, ..part(2, 1, &[(4.0, 2.0), (4.0, 6.0)], unturned()) };
            let got = [!hops(&level, &[&upright], &page).is_empty(), !hops(&upright, &[&level], &page).is_empty()];
            let wanted = [*jumper == Some(0), *jumper == Some(1)];
            assert_eq!(got, wanted, "own codes {first} and {second}, page code {code}");
        }
    }
}

/// Two lines at one slant to the level: neither jumps under page codes 1 and 2; codes 3 to 5 go by the order as they did.
#[test]
fn equally_steep_lines_make_no_jump_where_the_page_goes_by_steepness() {
    let rows: &[(u32, f64, f64)] = &[(1, 30.0, 150.0), (2, 30.0, 150.0), (1, 45.0, 135.0), (2, 45.0, 135.0), (1, 150.0, 30.0)];
    pairs_hold(&rows.iter().map(|(code, a, b)| (*code, 0, 0, *a, *b, None)).collect::<Vec<_>>());
    for (code, first, second, who) in [(3, 30.0, 150.0, 1), (4, 45.0, 135.0, 1), (5, 30.0, 150.0, 0)] {
        let page = Settings { code, ..chord_of(0.1) };
        let lines = [at_angle(1, 0, first), at_angle(2, 1, second)];
        let got = [!hops(&lines[0], &[&lines[1]], &page).is_empty(), !hops(&lines[1], &[&lines[0]], &page).is_empty()];
        assert_eq!(got, [who == 0, who == 1], "code {code}, {first} and {second} degrees");
    }
}

/// Each look from 3 to 9 is a polyline: its points are shares of the jump, along the leg from where it starts and off the leg, on the side of the jump.
#[test]
fn the_looks_3_to_9_are_polylines_in_shares_of_the_jump() {
    let looks: &[(u32, &[(f64, f64)])] = &[
        (3, &[(0.0, 0.5), (1.0, 0.5)]),
        (4, &[(0.5, 0.5)]),
        (5, &[(0.25, 0.43), (0.75, 0.43)]),
        (6, &[(0.15, 0.35), (0.5, 0.5), (0.85, 0.35)]),
        (7, &[(0.1, 0.29), (0.35, 0.48), (0.65, 0.48), (0.9, 0.29)]),
        (8, &[(0.07, 0.25), (0.25, 0.43), (0.5, 0.5), (0.75, 0.43), (0.93, 0.25)]),
        (9, &[(0.05, 0.22), (0.19, 0.39), (0.39, 0.49), (0.61, 0.49), (0.81, 0.39), (0.95, 0.22)]),
    ];
    let level = part(1, 0, &[(2.0, 4.0), (6.0, 4.0)], unturned());
    for (style, shares) in looks {
        // One crossing, and two 0.05 apart: the jump is 0.1 and 0.15 long.
        for (at, long) in [(&[4.0][..], 0.1), (&[4.0, 4.05][..], 0.15)] {
            let crossed = uprights(at);
            let segs = path(&level, &crossed.iter().collect::<Vec<_>>(), &Settings { style: *style, ..chord_of(0.1) });
            assert_eq!(segs.len(), 4, "style {style}: {segs:?}");
            let Seg::Poly { to, via } = &segs[2] else { panic!("style {style}: a polyline: {segs:?}") };
            assert!((to.0 - (3.95 + long)).abs() < 1.0e-9 && (to.1 - 4.0).abs() < 1.0e-9, "style {style}: {to:?}");
            assert_eq!(via.len(), shares.len(), "style {style}: {via:?}");
            for (point, (along, off)) in via.iter().zip(shares.iter()) {
                let wanted = (3.95 + along * long, 4.0 + off * long);
                assert!((point.0 - wanted.0).hypot(point.1 - wanted.1) < 1.0e-9, "style {style}, {long} long: {point:?}, not {wanted:?}");
            }
        }
    }
}
