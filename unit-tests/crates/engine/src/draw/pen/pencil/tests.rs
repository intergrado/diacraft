use super::*;

/// The stroke along a circle of centre `c` and radius `r` from `from` through `sweep` radians.
fn stroke(c: P, r: f64, from: f64, sweep: f64) -> Vec<P> {
    (0..=24).map(|i| from + sweep * f64::from(i) / 24.0).map(|t| (c.0 + r * t.cos(), c.1 + r * t.sin())).collect()
}

/// The bow of an arc through any two places: its middle is the radius from the centre, on the side of the chord that the stroke went.
#[test]
fn the_middle_of_an_arc_is_the_radius_from_the_centre() {
    for turn in 0..24 {
        for step in 2..23 {
            for way in [1.0, -1.0] {
                let (from, sweep) = (f64::from(turn) * 0.27, way * f64::from(step) * 0.27);
                let (c, r) = ((3.0, -2.0), 1.7);
                let points = stroke(c, r, from, sweep);
                let (a, b) = (points[0], points[24]);
                let chord = dist(a, b);
                let n = ((b.1 - a.1) / chord, -(b.0 - a.0) / chord);
                let halfway = points[12];
                let side = (halfway.0 - a.0) * n.0 + (halfway.1 - a.1) * n.1;
                let bow = bow_of(a, b, c, r, side).unwrap();
                let middle = ((a.0 + b.0) / 2.0 + bow * n.0, (a.1 + b.1) / 2.0 + bow * n.1);
                assert!(dist(middle, halfway) < 1.0e-9, "{turn} {step} {way}: {middle:?} and not {halfway:?}");
            }
        }
    }
}

/// A clean arc is drawn as one with the height it has, wherever on the largest page and whichever way round it is drawn. The circle is worked out from the page's origin, so the height is less exact far from it.
#[test]
fn an_arc_keeps_its_height_anywhere_on_the_largest_page() {
    for (far, near) in [(0.0, 1.0e-9), (10.0, 1.0e-8), (200.0, 1.0e-5), (1_000.0, 1.0e-4), (crate::draw::page_setup::MAX_PAGE_INCHES, 1.0e-2)] {
        for (r, sweep) in [(0.05, 3.0), (0.5, 1.2), (2.0, 5.0), (20.0, 1.0)] {
            for (turn, way) in (0..12).flat_map(|turn| [(turn, 1.0), (turn, -1.0)]) {
                let points = stroke((far, -far), r, f64::from(turn) * 0.53, way * sweep);
                let Some(CRow::EllipticalArc { mid, .. }) = arc_of(&points, points[0], points[24], 0.03) else {
                    panic!("{far} {r} {turn} {way}: no arc")
                };
                assert!(dist((mid.x, mid.y), points[12]) < near * r, "{far} {r} {sweep} {turn} {way}: {mid:?}");
            }
        }
    }
}

#[test]
fn there_is_no_bow_for_a_chord_of_no_length_and_none_for_numbers_that_are_none() {
    let (a, b) = ((1.0, 1.0), (2.0, 1.0));
    assert_eq!(bow_of(a, a, b, 1.0, 1.0), None);
    for (c, r) in [((f64::NAN, 0.0), 1.0), ((0.0, 0.0), f64::NAN), ((0.0, 0.0), f64::INFINITY), ((f64::INFINITY, 0.0), 1.0)] {
        assert!(bow_of(a, b, c, r, 1.0).is_none_or(f64::is_finite), "{c:?} {r}");
    }
    assert_eq!(bow_of((f64::NAN, 0.0), b, a, 1.0, 1.0), None);
}
