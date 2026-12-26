use super::*;

/// A box `wide` by `high` points with its lower left corner at `at`.
fn a_box(at: P, wide: f64, high: f64) -> Vec<P> {
    let (x, y) = at;
    vec![(x, y), (x + wide, y), (x + wide, y + high), (x, y + high), (x, y)]
}

#[test]
fn lines_that_stand_free_are_not_crowded_and_a_mesh_is() {
    // One box, and two that stand 10 points apart.
    assert!(crowding(&[a_box((2.0, 2.0), 30.0, 20.0)]) < 0.05);
    assert!(crowding(&[a_box((2.0, 2.0), 30.0, 8.0), a_box((2.0, 20.0), 30.0, 8.0)]) < 0.05);
    // Rules a point apart, which the plain pen would run together.
    let rules: Vec<Vec<P>> = (0..12).map(|n| vec![(2.0, 5.0 + f64::from(n)), (32.0, 5.0 + f64::from(n))]).collect();
    let crowded = crowding(&rules);
    assert!(crowded > 0.4, "{crowded}");
    // The same rules three points apart are told from one another.
    let apart: Vec<Vec<P>> = (0..10).map(|n| vec![(2.0, 3.0 + 3.0 * f64::from(n)), (32.0, 3.0 + 3.0 * f64::from(n))]).collect();
    assert!(crowding(&apart) < 0.05, "{}", crowding(&apart));
}

#[test]
fn a_line_drawn_twice_counts_once_whichever_way_it_runs() {
    let one = a_box((4.0, 4.0), 20.0, 20.0);
    let mut back = one.clone();
    back.reverse();
    assert!(crowding(&[one.clone(), back, one]) < 0.05);
}

#[test]
fn a_figure_of_no_lines_and_one_that_never_ends_are_answered() {
    assert_eq!(crowding(&[]), 0.0);
    assert_eq!(crowding(&[vec![(1.0, 1.0)]]), 0.0);
    // A point repeated has no length.
    assert_eq!(crowding(&[vec![(1.0, 1.0), (1.0, 1.0)]]), 0.0);
    // More line than is looked at one by one, and a place that is no number.
    let long: Vec<P> = (0..400).map(|n| (f64::from(n % 2) * 32.0, f64::from(n) * 0.05)).collect();
    assert_eq!(crowding(&[long]), 1.0);
    assert_eq!(crowding(&[vec![(0.0, 0.0), (f64::NAN, 1.0)]]), 1.0);
}
