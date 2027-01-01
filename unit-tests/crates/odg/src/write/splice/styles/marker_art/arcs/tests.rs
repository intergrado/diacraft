//! The markers of the seven numbers whose outlines have arcs: the points of the table lie on the path, the solid ones are curves and the ones drawn
//! with a band keep their holes.

use std::f64::consts::PI;

use super::super::{Built, build};

/// The pieces of a path of `M`, `L`, `C` and `Z` as segments, a curve as 64 lines.
fn segments(d: &str) -> Vec<((f64, f64), (f64, f64))> {
    let tokens: Vec<&str> = d.split(' ').collect();
    let num = |k: usize| -> f64 { tokens[k].parse().unwrap() };
    let (mut out, mut at, mut start, mut pen) = (Vec::new(), 0, (0.0, 0.0), (0.0, 0.0));
    while at < tokens.len() {
        match tokens[at] {
            "M" => {
                (start, pen) = ((num(at + 1), num(at + 2)), (num(at + 1), num(at + 2)));
                at += 3;
            }
            "L" => {
                let to = (num(at + 1), num(at + 2));
                out.push((pen, to));
                pen = to;
                at += 3;
            }
            "C" => {
                let p = [pen, (num(at + 1), num(at + 2)), (num(at + 3), num(at + 4)), (num(at + 5), num(at + 6))];
                for s in 1..=64 {
                    let t = f64::from(s) / 64.0;
                    let u = 1.0 - t;
                    let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
                    let to = (0..4).fold((0.0, 0.0), |a, i| (a.0 + w[i] * p[i].0, a.1 + w[i] * p[i].1));
                    out.push((pen, to));
                    pen = to;
                }
                at += 7;
            }
            "Z" => {
                out.push((pen, start));
                pen = start;
                at += 1;
            }
            other => panic!("token {other} in {d}"),
        }
    }
    out
}

fn distance(b: &Built, p: (f64, f64)) -> f64 {
    let one = |(a, c): ((f64, f64), (f64, f64))| {
        let (dx, dy) = (c.0 - a.0, c.1 - a.1);
        let len2 = dx * dx + dy * dy;
        let t = if len2 > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
        (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
    };
    segments(&b.d).into_iter().map(one).fold(f64::MAX, f64::min)
}

/// The points of the table of `number`, as (back from the tip, across) in `S`: the corners, the middle of each arc, one point more on an arc.
fn table(number: u32) -> Vec<(f64, f64)> {
    let root5 = 5.0_f64.sqrt();
    let half = |a: f64, b: f64| a + (b - a) / 2.0;
    // About (4, 0), a quarter of the way down the back of 5, 8 and 19.
    let angle = half(f64::atan2(1.0, -2.0), PI);
    let back = (4.0 + root5 * angle.cos(), root5 * angle.sin());
    let angle = f64::atan2(1.0, 2.0) / 2.0;
    let bulge = (root5 * angle.cos(), root5 * angle.sin());
    let angle = -PI / 2.0 + (f64::atan2(-1.5, 2.0) + PI / 2.0) / 4.0;
    let side = (2.5 * angle.cos(), 2.5 + 2.5 * angle.sin());
    let mirror = |q: (f64, f64)| (q.0, -q.1);
    let corners = [(0.0, 0.0), (2.0, 1.0), (2.0, -1.0)];
    let more = match number {
        5 | 17 => vec![(1.764, 0.0), back, mirror(back), (1.0, 0.5)],
        6 | 18 => vec![(2.236, 0.0), bulge, mirror(bulge), (1.0, 0.5)],
        7 => vec![(1.118, 0.264), (1.118, -0.264), side, mirror(side)],
        8 => vec![(1.103, 0.294), (1.103, -0.294), (1.764, 0.0), back, mirror(back)],
        19 => vec![(1.118, 0.264), (1.118, -0.264), (1.764, 0.0), side, back],
        other => panic!("number {other}"),
    };
    corners.into_iter().chain(more).collect()
}

/// The point of the table in the marker's view box: across from the left edge, back from the tip at the top, in thousandths of `S`.
fn at((back, across): (f64, f64)) -> (f64, f64) {
    (1000.0 + across * 1000.0, back * 1000.0)
}

#[test]
fn odg_styles_the_solid_marks_with_arcs_are_curves_through_the_points_of_the_table() {
    for number in [5, 6, 8] {
        let b = build(number, 0, &mut 0).expect("built");
        assert!(b.d.contains(" C "), "{number}: {}", b.d);
        assert_eq!(b.view_box, if number == 6 { "0 0 2000 2236" } else { "0 0 2000 2000" }, "{number}");
        for p in table(number) {
            assert!(distance(&b, at(p)) < 1.5, "{number}: {p:?} is {} off {}", distance(&b, at(p)), b.d);
        }
    }
}

#[test]
fn odg_styles_the_banded_marks_with_arcs_have_the_points_of_the_table_on_their_outlines() {
    for number in [7, 17, 18, 19] {
        for band in [1, 10, 23, 45] {
            let b = build(number, band, &mut 0).unwrap_or_else(|| panic!("{number} at {band}"));
            for p in table(number) {
                // The corners and the sides of the outline are the outer edge; a middle point of 7's and 19's side is on it too.
                assert!(distance(&b, at(p)) < 1.5, "{number} band {band}: {p:?} is {} off {}", distance(&b, at(p)), b.d);
            }
        }
    }
}

#[test]
fn odg_styles_5_and_8_and_17_and_19_differ() {
    assert_ne!(build(5, 0, &mut 0).unwrap().d, build(8, 0, &mut 0).unwrap().d);
    assert_ne!(build(17, 23, &mut 0).unwrap().d, build(19, 23, &mut 0).unwrap().d);
}

/// Whether the point (thousandths, in the view box) is filled, which must be the same by the even-odd and the nonzero rule.
fn filled(b: &Built, (x, y): (f64, f64)) -> bool {
    let (mut crossings, mut winding) = (0_i32, 0_i32);
    for (a, c) in segments(&b.d) {
        if (a.1 <= y) != (c.1 <= y) && a.0 + (y - a.1) / (c.1 - a.1) * (c.0 - a.0) > x {
            crossings += 1;
            winding += if c.1 > a.1 { 1 } else { -1 };
        }
    }
    assert_eq!(crossings % 2 != 0, winding != 0, "({x}, {y}) is filled by one rule only: {}", b.d);
    winding != 0
}

fn check(number: u32, band: u32, view_box: &str, inked: &[(f64, f64)], bare: &[(f64, f64)]) {
    let b = build(number, band, &mut 0).unwrap_or_else(|| panic!("{number} at {band}"));
    assert_eq!(b.view_box, view_box, "{number} at {band}");
    for &p in inked {
        assert!(filled(&b, p), "{number} at {band}: {p:?} is not filled: {}", b.d);
    }
    for &p in bare {
        assert!(!filled(&b, p), "{number} at {band}: {p:?} is filled: {}", b.d);
    }
}

/// (8 and 19) and V127 (5, 6, 7, 17 and 18), at `EndArrowSize` 2 and 0.75 point: band class 23.
#[test]
fn odg_styles_the_markers_of_v40_and_v127_are_filled_where_the_vectors_say() {
    check(8, 0, "0 0 2000 2000", &[(1000.0, 1700.0), (1200.0, 1000.0)], &[(1000.0, 1800.0), (1300.0, 1000.0)]);
    check(19, 23, "0 0 2000 2000", &[(1000.0, 1650.0), (1000.0, 1000.0), (1000.0, 300.0)], &[(1000.0, 1300.0)]);
    check(5, 0, "0 0 2000 2000", &[(1300.0, 1000.0), (1500.0, 1800.0)], &[(1500.0, 1850.0)]);
    check(6, 0, "0 0 2000 2236", &[(1500.0, 2150.0)], &[(1500.0, 2200.0)]);
    check(7, 23, "0 0 2000 2000", &[(1300.0, 1400.0), (1600.0, 1800.0), (1000.0, 1800.0)], &[(1300.0, 1800.0), (1400.0, 1000.0), (1550.0, 1000.0)]);
    check(17, 23, "0 0 2000 2000", &[(1300.0, 1000.0), (1000.0, 1650.0)], &[(1000.0, 1000.0)]);
    check(18, 23, "0 0 2000 2236", &[(1000.0, 2100.0)], &[(1000.0, 1950.0)]);
}

/// The corners and the middles of the backs of the holes that give lie on the markers' paths.
#[test]
fn odg_styles_the_holes_of_v40_and_v127_have_the_corners_the_vectors_give() {
    let holes = [
        (19, "19", [(1000.0, 1097.0), (750.0, 1547.0), (1250.0, 1547.0), (1000.0, 1534.0)]),
        (17, "17", [(1000.0, 514.0), (460.0, 1594.0), (1540.0, 1594.0), (1000.0, 1534.0)]),
        (18, "18", [(314.0, 1885.0), (1686.0, 1885.0), (1000.0, 2006.0), (1000.0, 2006.0)]),
    ];
    for (number, name, points) in holes {
        let b = build(number, 23, &mut 0).expect("built");
        for p in points {
            assert!(distance(&b, p) < 1.5, "{name}: {p:?} is {} off {}", distance(&b, p), b.d);
        }
    }
}

/// The hole of a ring is gone where its moved tip has reached the middle of its moved back, and the gap between the band and the spine of 7 where the
/// moved side meets the back within half a band of the axis.
#[test]
fn odg_styles_the_holes_of_17_18_and_19_are_gone_past_their_band_classes_and_the_gap_of_7_past_50() {
    let contours = |number: u32, band: u32| build(number, band, &mut 0).expect("built").d.matches('M').count();
    for (number, last) in [(17, 54), (18, 69), (19, 36)] {
        assert_eq!((contours(number, last), contours(number, last + 1)), (2, 1), "{number} at {last}");
    }
    // A line of 2 points at size 2 is class 44: 17 keeps its hole, from 984 to 1324 on the axis, and 19 has none.
    check(17, 44, "0 0 2000 2000", &[], &[(1000.0, 1200.0)]);
    check(19, 44, "0 0 2000 2000", &[(1000.0, 1500.0)], &[]);
    // Between the spine (to 1250) and the moved side (1264 at the back).
    check(7, 50, "0 0 2000 2000", &[], &[(1257.0, 1999.0)]);
    check(7, 51, "0 0 2000 2000", &[(1252.0, 1990.0), (1000.0, 1999.0)], &[]);
}
