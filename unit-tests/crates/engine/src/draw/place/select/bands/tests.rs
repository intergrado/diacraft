use super::*;

/// A star of `points` corners round (0, 0): edges that lie across many bands and edges that lie in one.
fn star(points: u32) -> Vec<P> {
    (0..points)
        .map(|i| {
            let angle = f64::from(i) / f64::from(points) * std::f64::consts::TAU;
            let far = if i % 2 == 0 { 5.0 } else { 2.0 };
            (far * angle.cos(), far * angle.sin())
        })
        .collect()
}

/// The plain tests, every edge looked at: what the bands must say.
fn every_edge(poly: &[P], p: P) -> bool {
    let mut odd = false;
    for (a, b) in edges(poly) {
        if on_segment(a, b, p) {
            return true;
        }
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
            odd = !odd;
        }
    }
    odd
}

#[test]
fn a_point_and_a_segment_are_told_as_they_are_against_every_edge() {
    let poly = star(400);
    let bands = Bands::of(&poly);
    for i in 0..61 {
        for j in 0..61 {
            let p = (f64::from(i) * 0.2 - 6.0, f64::from(j) * 0.2 - 6.0);
            assert_eq!(bands.contains(p), every_edge(&poly, p), "{p:?}");
            let q = (p.0 + 0.35, p.1 - 0.15);
            assert_eq!(bands.crosses(p, q), edges(&poly).any(|(c, d)| meet(p, q, c, d)), "{p:?} {q:?}");
        }
    }
    // A corner is on the loop, a point a hair above one edge's end is told by the edges at its height.
    assert!(poly.iter().all(|p| bands.contains(*p)), "every corner is on the loop");
}

#[test]
fn a_point_is_tried_against_the_edges_level_with_it_alone() {
    // A round loop of 2,000 short edges, as a lasso is.
    let poly: Vec<P> = (0..2_000_u32)
        .map(|i| {
            let angle = f64::from(i) / 2_000.0 * std::f64::consts::TAU;
            (5.0 * angle.cos(), 5.0 * angle.sin())
        })
        .collect();
    let bands = Bands::of(&poly);
    let most = (0..100).map(|i| bands.tests_at(f64::from(i) * 0.1 - 5.0)).max().unwrap();
    assert!(most < poly.len() / 4, "{most} of {} edges", poly.len());
}

#[test]
fn a_loop_of_no_height_is_one_band() {
    let line = [(0.0, 1.0), (1.0, 1.0), (2.0, 1.0)];
    let bands = Bands::of(&line);
    assert_eq!(bands.tests_at(1.0), 3);
    assert!(bands.contains((0.5, 1.0)));
    assert!(!bands.contains((0.5, 2.0)));
}

/// A point on an edge finds that edge in its band, whatever the size of the loop, how far it lies from the page's origin and however many edges it has: at both ends of the edge, between them, and
/// as far past an end as a point still counts as on it.
#[test]
fn a_point_on_an_edge_meets_the_edge_in_its_band() {
    let mut points = 0;
    for corners in [3, 4, 7, 40, 200, 1_000] {
        for scale in [1.0e-12, 1.0e-9, 1.0e-6, 1.0e-3, 1.0, 100.0, 1.0e5] {
            for far in [0.0, 1.0, 1.0e4, 1.0e6] {
                let poly: Vec<P> = star(corners).iter().map(|p| (far + scale * p.0, scale * p.1 - far)).collect();
                let bands = Bands::of(&poly);
                for (a, b) in edges(&poly) {
                    let (low, high) = if a.1 <= b.1 { (a, b) } else { (b, a) };
                    let on = [0.0, 0.25, 1.0 / 3.0, 0.5, 1.0].map(|t| (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1)));
                    for p in on.into_iter().chain([(low.0, low.1 - NEAR), (high.0, high.1 + NEAR)]).filter(|p| on_segment(a, b, *p)) {
                        assert!(bands.level_with(p.1).contains(&(a, b)), "{corners} corners at {scale:e} from {far:e}: {p:?} on {a:?} to {b:?}");
                        assert!(bands.contains(p), "{p:?}");
                        points += 1;
                    }
                }
            }
        }
    }
    assert!(points > 150_000, "{points}");
}

/// Heights and loops of numbers that are none end no program: each height is in one of the bands.
#[test]
fn a_height_that_is_no_number_is_in_one_of_the_bands() {
    let odd = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, f64::MAX, f64::MIN, 0.0, 5.0e-324];
    for (x, y) in odd.iter().flat_map(|x| odd.map(|y| (*x, y))) {
        let bands = Bands::of(&[(0.0, x), (1.0, y), (2.0, 0.0), (3.0, 1.0)]);
        assert!(odd.iter().all(|height| bands.band_of(*height) < bands.bands.len()), "{x} {y}");
        assert!(odd.iter().all(|height| !bands.contains((*height, f64::NAN))), "{x} {y}");
    }
}
