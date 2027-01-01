use super::*;

const LEG: Leg = Leg { from: 1.0, to: 3.0 };

fn points(places: &[(f64, f64)]) -> Vec<Point> {
    places.iter().map(|p| Point::from(*p)).collect()
}

#[test]
fn a_leg_gives_up_its_gap_at_a_corner_and_at_no_open_end() {
    assert_eq!(LEG.clear_of(0.5), Leg { from: 1.5, to: 2.5 });
    let last = Leg { from: 1.0, to: f64::INFINITY }.clear_of(0.5);
    assert!(last.covers(1.5, 1.0e6) && !last.covers(1.4, 2.0));
    // Shorter than its gaps it holds nothing.
    assert!(!LEG.clear_of(1.5).meets(0.0, 9.0) && LEG.meets(0.0, 1.5) && !LEG.meets(3.5, 4.0));
}

#[test]
fn a_way_is_cut_at_the_legs_ends_and_one_within_them_stays_as_it_is() {
    let inside = points(&[(1.0, 0.0), (2.0, 1.0), (3.0, 0.0)]);
    assert_eq!(LEG.strokes(inside.clone(), true), vec![(inside, true)]);
    // In, out past the far end and in again: two pieces, the slanted one cut where it crosses the end.
    let across = points(&[(0.0, 0.0), (2.0, 0.0), (4.0, 2.0), (2.0, 2.0)]);
    let cut = vec![(points(&[(1.0, 0.0), (2.0, 0.0), (3.0, 1.0)]), false), (points(&[(3.0, 2.0), (2.0, 2.0)]), false)];
    assert_eq!(LEG.strokes(across, false), cut);
    // Outside, and up to an end from outside, there is nothing.
    assert!(LEG.strokes(points(&[(0.0, 0.0), (1.0, 0.0)]), false).is_empty() && LEG.strokes(points(&[(3.5, 0.0), (3.5, 1.0)]), false).is_empty());
    // A way over the whole leg has both its ends cut.
    assert_eq!(LEG.strokes(points(&[(5.0, 4.0), (0.0, -1.0)]), false), vec![(points(&[(3.0, 2.0), (1.0, 0.0)]), false)]);
}

#[test]
fn a_closed_way_that_is_cut_is_one_piece_where_it_began() {
    // A square from 2 to 4 that is walked from its corner on the leg.
    let square = points(&[(2.0, 0.0), (4.0, 0.0), (4.0, 2.0), (2.0, 2.0)]);
    assert_eq!(LEG.strokes(square.clone(), true), vec![(points(&[(3.0, 2.0), (2.0, 2.0), (2.0, 0.0), (3.0, 0.0)]), false)]);
    // Its fill is closed along the leg's end.
    let area = |points: &[Point]| points.iter().zip(points.iter().cycle().skip(1)).map(|(a, b)| a.to_vec2().cross(b.to_vec2()) / 2.0).sum::<f64>();
    let held = LEG.outline(square);
    assert!(held.iter().all(|p| p.x >= 2.0 && p.x <= 3.0) && (area(&held) - 2.0).abs() < 1.0e-12, "{held:?}");
    assert!(LEG.outline(points(&[(4.0, 0.0), (5.0, 0.0), (5.0, 1.0)])).is_empty());
}
