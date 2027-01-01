use super::*;

const SQUARE: [P; 4] = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];

#[test]
fn a_point_is_inside_a_polygon_by_the_even_odd_rule() {
    assert!(inside_polygon(&SQUARE, (1.0, 1.0)));
    assert!(!inside_polygon(&SQUARE, (3.0, 1.0)));
    // A diamond: the corner of its box is outside it.
    let diamond = [(1.0, 0.0), (2.0, 1.0), (1.0, 2.0), (0.0, 1.0)];
    assert!(inside_polygon(&diamond, (1.0, 1.0)));
    assert!(!inside_polygon(&diamond, (0.1, 0.1)));
    assert!(!inside_polygon(&SQUARE[..2], (1.0, 0.0)), "two points enclose nothing");
    assert!(!inside_polygon(&SQUARE, (f64::NAN, 1.0)));
}

#[test]
fn distance_to_a_polyline_is_to_its_nearest_segment() {
    let line = [(0.0, 0.0), (4.0, 0.0), (4.0, 3.0)];
    assert!(near_polyline(&line, false, (2.0, 0.05), 0.1));
    assert!(near_polyline(&line, false, (4.05, 2.0), 0.1));
    assert!(!near_polyline(&line, false, (2.0, 1.0), 0.1));
    assert!(!near_polyline(&line, false, (0.0, 3.0), 0.1), "open: the last point is not joined to the first");
    assert!(near_polyline(&line, true, (2.0, 1.5), 1.6), "closed: it is");
    assert!(!near_polyline(&line, false, (f64::INFINITY, 0.0), 1.0e9));
    assert!(near_polyline(&[(1.0, 1.0)], false, (1.0, 1.05), 0.1));
}

#[test]
fn snapping_rounds_to_the_nearest_line_of_the_grid() {
    assert_eq!(snap(1.2, 0.5, 0.0), 1.0);
    assert_eq!(snap(1.3, 0.5, 0.0), 1.5);
    assert_eq!(snap(1.3, 0.5, 0.1), 1.1);
    assert_eq!(snap(1.3, 0.0, 0.0), 1.3, "no pitch: no snap");
    assert!(snap(f64::NAN, 0.5, 0.0).is_nan());
}

#[test]
fn bounds_skip_hostile_points() {
    assert_eq!(bounds_of(&[(1.0, 2.0), (f64::NAN, 0.0), (3.0, -1.0)]), Some(((1.0, -1.0), (3.0, 2.0))));
    assert_eq!(bounds_of(&[]), None);
    assert_eq!(ordered((3.0, 1.0), (1.0, 4.0)), ((1.0, 1.0), (3.0, 4.0)));
    assert!(crate::test_support::edit::box_inside(((1.0, 1.0), (2.0, 2.0)), ((0.0, 0.0), (3.0, 3.0))));
    assert!(!crate::test_support::edit::box_inside(((1.0, 1.0), (4.0, 2.0)), ((0.0, 0.0), (3.0, 3.0))));
}

#[test]
fn an_arc_through_three_points_stays_on_its_circle_and_ends_where_it_should() {
    // A half circle of radius 1 about (1, 0), from the left to the right through the top.
    let points = elliptical_arc((0.0, 0.0), (1.0, 1.0), (2.0, 0.0), 1.0);
    assert_eq!(points.last().copied(), Some((2.0, 0.0)));
    assert!(points.iter().all(|p| (distance(*p, (1.0, 0.0)) - 1.0).abs() < 1e-9), "{points:?}");
    assert!(points.iter().all(|p| p.1 >= -1e-9), "it goes over the top, the way the middle point says: {points:?}");
    // The same through the bottom.
    let under = elliptical_arc((0.0, 0.0), (1.0, -1.0), (2.0, 0.0), 1.0);
    assert!(under.iter().all(|p| p.1 <= 1e-9), "{under:?}");
    // An ellipse twice as wide as tall (x over y is 2): a half-ellipse from (0, 0) to (4, 0) through (2, 1).
    let wide = elliptical_arc((0.0, 0.0), (2.0, 1.0), (4.0, 0.0), 2.0);
    assert!(
        wide.iter().all(|p| ((p.0 - 2.0) / 2.0).powi(2) + p.1.powi(2) - 1.0 < 1e-9 && (((p.0 - 2.0) / 2.0).powi(2) + p.1.powi(2) - 1.0).abs() < 1e-9),
        "{wide:?}"
    );
    // Three points on a line, and hostile numbers: the straight piece.
    assert_eq!(elliptical_arc((0.0, 0.0), (1.0, 0.0), (2.0, 0.0), 1.0), vec![(2.0, 0.0)]);
    assert_eq!(elliptical_arc((0.0, 0.0), (f64::NAN, 1.0), (2.0, 0.0), 1.0), vec![(2.0, 0.0)]);
    assert_eq!(elliptical_arc((0.0, 0.0), (1.0, 1.0), (2.0, 0.0), f64::NAN).len(), 16, "a ratio that is not a number is a circle");
}

#[test]
fn a_polygon_is_cut_into_triangles_that_cover_its_area_once() {
    let area = |poly: &[P], tris: &[[usize; 3]]| -> f64 {
        tris.iter()
            .map(|t| {
                let (a, b, c) = (poly[t[0]], poly[t[1]], poly[t[2]]);
                ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)).abs() / 2.0
            })
            .sum()
    };
    assert_eq!(triangulate(&SQUARE).len(), 2);
    assert!((area(&SQUARE, &triangulate(&SQUARE)) - 4.0).abs() < 1e-9);
    // Clockwise, and with the closing vertex repeated: the same.
    let clockwise: Vec<P> = SQUARE.iter().rev().copied().chain(std::iter::once(SQUARE[3])).collect();
    assert!((area(&clockwise, &triangulate(&clockwise)) - 4.0).abs() < 1e-9);
    // An arrowhead (concave): 3 by 2 with a notch of 1.5 square inches, area 4.5.
    let notched = [(0.0, 0.0), (3.0, 0.0), (3.0, 2.0), (1.5, 1.0), (0.0, 2.0)];
    let tris = triangulate(&notched);
    assert_eq!(tris.len(), 3);
    assert!((area(&notched, &tris) - 4.5).abs() < 1e-9, "the notch is not filled: {tris:?}");
    // Nothing to fill, and hostile points.
    assert!(triangulate(&SQUARE[..2]).is_empty());
    assert!(triangulate(&[(0.0, 0.0), (1.0, f64::NAN), (2.0, 0.0)]).is_empty());
    // A line folded on itself has no area and still ends.
    let _ = triangulate(&[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (1.0, 0.0)]);
}

/// The area a ring encloses, by the shoelace over its corners: its last corner repeats its first, and a hole walked the other way takes from it.
fn ring_area(ring: &[P]) -> f64 {
    ring.windows(2).map(|w| w[0].0 * w[1].1 - w[1].0 * w[0].1).sum::<f64>().abs() / 2.0
}

/// The area the triangles cover, each counted whole: more than the ring's when they spill out of it or lie on one another, less when they leave a gap.
fn covered(ring: &[P], triangles: &[[usize; 3]]) -> f64 {
    triangles
        .iter()
        .map(|t| {
            let (a, b, c) = (ring[t[0]], ring[t[1]], ring[t[2]]);
            ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)).abs() / 2.0
        })
        .sum()
}

#[test]
fn a_ring_with_holes_joined_by_bridges_or_touching_itself_is_filled_once_and_no_further() {
    // A 10 by 10 square with a 4 by 4 hole, joined to the outline by a bridge from its lower left corner and back (a hole shares its outline's member).
    let one_hole =
        [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0), (0.0, 0.0), (3.0, 3.0), (3.0, 7.0), (7.0, 7.0), (7.0, 3.0), (3.0, 3.0), (0.0, 0.0)];
    // Two holes whose bridges start at the same corner.
    let two_holes = [
        (0.0, 0.0),
        (10.0, 0.0),
        (10.0, 10.0),
        (0.0, 10.0),
        (0.0, 0.0),
        (2.0, 6.0),
        (2.0, 8.0),
        (4.0, 8.0),
        (4.0, 6.0),
        (2.0, 6.0),
        (0.0, 0.0),
        (6.0, 2.0),
        (6.0, 4.0),
        (8.0, 4.0),
        (8.0, 2.0),
        (6.0, 2.0),
        (0.0, 0.0),
    ];
    // Two triangles that meet at one point, which the ring passes twice. The four corners left when both are cut off enclose nothing, and one of them is taken out without a triangle.
    let touching = [(0.0, 0.0), (4.0, 0.0), (2.0, 2.0), (4.0, 4.0), (0.0, 4.0), (2.0, 2.0), (0.0, 0.0)];
    // A triangle for every corner but two, and none for a corner that encloses nothing.
    for (name, ring, area, count) in
        [("one hole", &one_hole[..], 84.0, 8), ("two holes", &two_holes[..], 92.0, 14), ("touching", &touching[..], 8.0, 3)]
    {
        assert!((ring_area(ring) - area).abs() < 1e-9, "{name}: the ring itself");
        let triangles = triangulate(ring);
        assert_eq!(triangles.len(), count, "{name}: {triangles:?}");
        let covers = covered(ring, &triangles);
        assert!((covers - area).abs() < 1e-9, "{name}: the triangles cover {covers} of a ring of {area}");
    }
}

/// Three corners on one line, a spike walked out and back, and a corner twice over: when no ear is left, a corner that encloses nothing is taken out, so the notch is not filled.
#[test]
fn a_ring_with_corners_on_a_line_and_a_spike_is_covered_and_no_further() {
    let ring = [(0.0, 0.0), (3.0, 0.0), (6.0, 0.0), (6.0, 6.0), (3.0, 3.0), (0.0, 6.0), (-2.0, 9.0), (0.0, 6.0), (0.0, 6.0), (0.0, 0.0)];
    assert!((ring_area(&ring) - 27.0).abs() < 1e-9, "the ring itself");
    let triangles = triangulate(&ring);
    let covers = covered(&ring, &triangles);
    assert!((covers - 27.0).abs() < 1e-9, "the triangles cover {covers} of a ring of 27: {triangles:?}");
    assert!(triangles.len() < ring.len() - 3, "a corner that encloses nothing has no triangle: {triangles:?}");
}

#[test]
fn a_ring_that_crosses_itself_still_ends_in_a_fan_within_its_work() {
    let crossing = [(0.0, 0.0), (2.0, 2.0), (2.0, 0.0), (0.0, 2.0), (0.0, 0.0)];
    let mut work = 1_000;
    assert_eq!(triangulate_within(&crossing, &mut work).len(), 2);
    assert!(work > 0 && work < 1_000, "it took some of the work and ended: {work} left");
    let mut none = 0;
    assert_eq!(triangulate_within(&crossing, &mut none).len(), 2, "with no work left it is cut as a fan at once");
}

/// A spiral band, a simple polygon whose ears are searched for at length, with its first corner repeated at the end.
fn spiral(corners: usize) -> Vec<P> {
    let half = corners / 2;
    let side = |wide: f64| {
        (0..half).map(move |i| {
            let turn = i as f64 / half as f64 * 12.0 * std::f64::consts::PI;
            let radius = 1.0 + wide + i as f64 / half as f64 * 12.0 * std::f64::consts::PI;
            (radius * turn.cos(), radius * turn.sin())
        })
    };
    let mut ring: Vec<P> = side(0.0).chain(side(3.0).rev()).collect();
    ring.push(ring[0]);
    ring
}

#[test]
fn cutting_ears_stops_at_the_work_it_is_given_and_fans_what_is_left() {
    let ring = spiral(4_000);
    let mut work = 50_000;
    let triangles = triangulate_within(&ring, &mut work);
    assert_eq!(work, 0, "the work ran out");
    assert_eq!(triangles.len(), ring.len() - 1 - 2, "every corner but two has its triangle, ear or fan");
    assert!(triangles.iter().flatten().all(|&n| n < ring.len()));
    // With work to spare the answer is the plain one, and what was not needed is left.
    let mut plenty = 1_000;
    assert_eq!(triangulate_within(&SQUARE, &mut plenty), triangulate(&SQUARE));
    assert!(plenty > 0 && plenty < 1_000);
}

#[test]
fn a_line_takes_a_point_a_gap_away_and_only_while_it_has_room() {
    let mut line = Vec::new();
    push_point(&mut line, (0.0, 0.0), 1.0, 3);
    push_point(&mut line, (0.5, 0.0), 1.0, 3);
    push_point(&mut line, (1.0, 0.0), 1.0, 3);
    push_point(&mut line, (1.0, 0.0), 0.0, 3);
    push_point(&mut line, (9.0, 0.0), 1.0, 3);
    assert_eq!(line, [(0.0, 0.0), (1.0, 0.0), (1.0, 0.0)]);
}

/// The area a ring encloses by the even-odd rule, in horizontal slabs cut at every corner and crossing.
fn even_odd_area(ring: &[P]) -> f64 {
    let n = ring.len() - usize::from(ring.len() > 1 && ring.first() == ring.last());
    let mut heights: Vec<f64> = (0..n).filter_map(|i| ring.get(i)).map(|p| p.1).collect();
    for i in 0..n {
        let (Some(a), Some(b)) = (ring.get(i).copied(), ring.get((i + 1) % n).copied()) else { continue };
        for j in i + 1..n {
            if j == i + 1 || (j + 1) % n == i {
                continue;
            }
            let (Some(c), Some(d)) = (ring.get(j).copied(), ring.get((j + 1) % n).copied()) else { continue };
            let turn = |p: P, q: P, r: P| (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);
            let (o1, o2, o3, o4) = (turn(a, b, c), turn(a, b, d), turn(c, d, a), turn(c, d, b));
            if ((o1 > 0.0 && o2 < 0.0) || (o1 < 0.0 && o2 > 0.0)) && ((o3 > 0.0 && o4 < 0.0) || (o3 < 0.0 && o4 > 0.0)) {
                let den = (b.0 - a.0) * (d.1 - c.1) - (b.1 - a.1) * (d.0 - c.0);
                if den != 0.0 {
                    let t = ((c.0 - a.0) * (d.1 - c.1) - (c.1 - a.1) * (d.0 - c.0)) / den;
                    heights.push(a.1 + t * (b.1 - a.1));
                }
            }
        }
    }
    heights.sort_by(f64::total_cmp);
    heights.dedup_by(|a, b| *a == *b);
    let mut area = 0.0;
    for h in heights.windows(2) {
        let (Some(&y0), Some(&y1)) = (h.first(), h.get(1)) else { continue };
        if y1 <= y0 {
            continue;
        }
        let y = (y0 + y1) / 2.0;
        let mut xs: Vec<f64> = (0..n)
            .filter_map(|i| {
                let (a, b) = (*ring.get(i)?, *ring.get((i + 1) % n)?);
                ((a.1 > y) != (b.1 > y)).then_some(a.0 + (b.0 - a.0) * (y - a.1) / (b.1 - a.1))
            })
            .collect();
        xs.sort_by(f64::total_cmp);
        let (pairs, rest) = xs.as_chunks::<2>();
        if !rest.is_empty() {
            continue;
        }
        for &[a, b] in pairs {
            area += (b - a) * (y1 - y0);
        }
    }
    area
}

/// Whether any triangle covers `p`.
fn covered_point(points: &[P], triangles: &[[usize; 3]], p: P) -> bool {
    triangles.iter().any(|t| {
        let a = points.get(t[0]).copied().unwrap_or(p);
        let b = points.get(t[1]).copied().unwrap_or(p);
        let c = points.get(t[2]).copied().unwrap_or(p);
        let side = |u: P, v: P| (v.0 - u.0) * (p.1 - u.1) - (v.1 - u.1) * (p.0 - u.0);
        let signs = [side(a, b), side(b, c), side(c, a)];
        signs.iter().all(|s| *s >= -1.0e-9) || signs.iter().all(|s| *s <= 1.0e-9)
    })
}

/// A five-pointed star drawn in one stroke: its corners in the order of the stroke, the first repeated to close it.
fn five_pointed_star() -> Vec<P> {
    let mut ring: Vec<P> = (0..5)
        .map(|i| {
            let angle = -std::f64::consts::FRAC_PI_2 + i as f64 * 4.0 * std::f64::consts::PI / 5.0;
            (angle.cos(), angle.sin())
        })
        .collect();
    ring.push(ring[0]);
    ring
}

/// A regular star polygon of `n` corners in steps of `k`, the first repeated to close it.
fn star_polygon(n: usize, k: usize) -> Vec<P> {
    let mut ring: Vec<P> = (0..n)
        .map(|i| {
            let angle = std::f64::consts::TAU * (k * i) as f64 / n as f64;
            (angle.cos(), angle.sin())
        })
        .collect();
    ring.push(ring[0]);
    ring
}

#[test]
fn fill_of_a_bow_tie_covers_its_halves_and_nothing_between() {
    let ring = [(0.0, 0.0), (2.0, 2.0), (2.0, 0.0), (0.0, 2.0), (0.0, 0.0)];
    let mut work = 1_000_000;
    let (points, triangles) = fill_of(&ring, &mut work);
    assert!((even_odd_area(&ring) - 2.0).abs() < 1.0e-9);
    assert!((covered(&points, &triangles) - 2.0).abs() < 1.0e-9, "the triangles cover {}", covered(&points, &triangles));
    let inside = [(0.1, 1.0), (0.2, 0.9), (0.2, 1.1), (0.4, 1.0), (0.7, 0.9), (1.9, 1.0), (1.8, 0.9), (1.8, 1.1), (1.6, 1.0), (1.3, 1.1)];
    let outside = [(0.8, 0.5), (0.95, 0.9), (1.05, 0.9), (1.2, 0.5), (1.0, 1.5), (0.5, 0.1), (1.5, 0.1), (0.5, 1.9), (1.5, 1.9), (1.0, 1.9)];
    assert!(inside.iter().all(|p| covered_point(&points, &triangles, *p)), "a point inside a half is not covered: {triangles:?}");
    assert!(outside.iter().all(|p| !covered_point(&points, &triangles, *p)), "a point outside the halves is covered: {triangles:?}");
}

#[test]
fn fill_of_a_five_pointed_star_follows_the_even_odd_rule() {
    let ring = five_pointed_star();
    let mut work = 1_000_000;
    let (points, triangles) = fill_of(&ring, &mut work);
    let expected = even_odd_area(&ring);
    assert!(expected > 0.0);
    assert!((covered(&points, &triangles) - expected).abs() < 1.0e-9, "the star covers {} of {expected}", covered(&points, &triangles));
    assert!(!covered_point(&points, &triangles, (0.0, 0.0)), "even-odd leaves the middle of the star open");
    assert!(!inside_polygon(&ring, (0.0, 0.0)));
    let at = ring.first().copied().unwrap_or((0.0, 0.0));
    let tip = (at.0 * 0.8, at.1 * 0.8);
    assert!(covered_point(&points, &triangles, tip), "the tip at {tip:?} is covered");
}

#[test]
fn fill_of_a_loop_with_a_tail_covers_the_loop_and_not_the_tail() {
    let ring = [(0.0, 0.0), (2.0, 0.0), (4.0, 0.0), (4.0, 2.0), (2.0, 2.0), (2.0, 0.0), (0.0, 0.0)];
    let mut work = 1_000_000;
    let (points, triangles) = fill_of(&ring, &mut work);
    assert!((even_odd_area(&ring) - 4.0).abs() < 1.0e-9);
    assert!((covered(&points, &triangles) - 4.0).abs() < 1.0e-9, "the loop and tail cover {}", covered(&points, &triangles));
    assert!(covered_point(&points, &triangles, (3.0, 1.0)));
    assert!(!covered_point(&points, &triangles, (1.0, 0.5)), "the tail is covered");
    assert!(!covered_point(&points, &triangles, (1.0, 1.0)), "the tail is covered");
}

#[test]
fn fill_of_a_ring_that_crosses_itself_many_times_covers_its_even_odd_area() {
    let ring = star_polygon(41, 6);
    let mut work = 10_000_000;
    let (points, triangles) = fill_of(&ring, &mut work);
    let expected = even_odd_area(&ring);
    assert!(expected > 0.0);
    assert!(triangles.iter().flatten().all(|&i| i < points.len()), "a triangle names a point that is not there");
    assert!((covered(&points, &triangles) - expected).abs() < 1.0e-7, "the star covers {} of {expected}", covered(&points, &triangles));
}

#[test]
fn fill_of_leaves_a_ring_that_only_touches_itself_as_ear_cutting_makes_it() {
    let touching = [(0.0, 0.0), (4.0, 0.0), (2.0, 2.0), (4.0, 4.0), (0.0, 4.0), (2.0, 2.0), (0.0, 0.0)];
    let mut work = 1_000_000;
    let (points, triangles) = fill_of(&touching, &mut work);
    assert_eq!(points, touching.to_vec());
    assert_eq!(triangles, triangulate(&touching));
}

#[test]
fn fill_of_gives_no_triangles_when_its_work_runs_out() {
    let ring = star_polygon(41, 6);
    let mut work = 10;
    let (points, triangles) = fill_of(&ring, &mut work);
    assert!(triangles.is_empty(), "a ring past its work still has {} triangles", triangles.len());
    assert_eq!(points, ring.to_vec(), "the outline stays");
}

#[test]
fn fill_of_gives_no_fill_for_a_number_that_is_not_finite() {
    let ring = [(0.0, 0.0), (1.0, f64::NAN), (2.0, 0.0)];
    let mut work = 1_000;
    let (points, triangles) = fill_of(&ring, &mut work);
    assert!(triangles.is_empty());
    assert_eq!(points.len(), ring.len());
    assert!(points.get(1).is_some_and(|p| p.1.is_nan()), "the hostile corner stays with the outline");
}
