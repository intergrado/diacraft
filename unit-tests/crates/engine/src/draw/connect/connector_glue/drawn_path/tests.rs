use kurbo::BezPath;

use super::*;

fn path(points: &[P]) -> DrawnPath {
    DrawnPath::from_pieces(vec![points.to_vec()]).unwrap()
}

#[test]
fn the_two_sides_of_a_gap_keep_their_places_along_the_path() {
    let mut bez = BezPath::new();
    bez.move_to((0.0, 0.0));
    bez.line_to((1.0, 0.0));
    bez.move_to((10.0, 0.0));
    bez.line_to((11.0, 0.0));
    let mut gap = DrawnPath::from_pieces(vec![vec![(0.0, 0.0), (1.0, 0.0)], vec![(10.0, 0.0), (11.0, 0.0)]]).unwrap();
    gap.paths = vec![bez];
    for place in [(1.0, 0.0), (10.0, 0.0)] {
        let (found, _, piece) = gap.nearest(place).unwrap();
        assert!((found.0 - place.0).abs() < 1.0e-12 && (found.1 - place.1).abs() < 1.0e-12, "{found:?} for {place:?}");
        let (share, piece_of_share) = gap.share(place).unwrap();
        assert_eq!(piece_of_share, piece, "{place:?}");
        assert_eq!(gap.at(share * gap.length(), piece), Some(place), "{place:?}");
    }
}

#[test]
fn the_nearest_place_of_a_bent_path_and_its_share_of_the_length() {
    // 1.25 across, 1 up, 1.25 across: 3.5 long.
    let bent = path(&[(2.75, 6.0), (4.0, 6.0), (4.0, 7.0), (5.25, 7.0)]);
    assert!((bent.length() - 3.5).abs() < 1.0e-12);
    let (place, along, _) = bent.nearest((3.0, 6.02)).unwrap();
    assert!((place.0 - 3.0).abs() < 1.0e-12 && (place.1 - 6.0).abs() < 1.0e-12, "{place:?}");
    assert!((along - 0.25).abs() < 1.0e-12);
    let (share, _) = bent.share((3.0, 6.02)).unwrap();
    assert!((share - 0.25 / 3.5).abs() < 1.0e-12);
    let (x, y) = bent.at(0.35, None::<usize>).unwrap();
    assert!((x - 3.1).abs() < 1.0e-12 && (y - 6.0).abs() < 1.0e-12);
    assert_eq!(bent.at(-1.0, None::<usize>), Some((2.75, 6.0)), "held at the begin");
    assert_eq!(bent.at(1.0e9, None::<usize>), Some((5.25, 7.0)), "held at the end");
    assert_eq!(bent.at(f64::NAN, None::<usize>), Some((2.75, 6.0)));
}

#[test]
fn a_path_of_no_length_has_one_place_and_the_share_zero() {
    let still = path(&[(1.0, 1.0), (1.0, 1.0)]);
    assert_eq!(still.length(), 0.0);
    assert_eq!(still.nearest((5.0, 5.0)).map(|n| n.0), Some((1.0, 1.0)));
    assert_eq!(still.share((5.0, 5.0)).map(|share| share.0), Some(0.0));
    assert_eq!(still.at(3.0, None::<usize>), Some((1.0, 1.0)));
}

#[test]
fn a_path_with_a_place_that_is_not_a_number_is_not_read() {
    assert_eq!(DrawnPath::from_pieces(vec![vec![(0.0, 0.0), (f64::NAN, 1.0)]]), None);
    assert_eq!(DrawnPath::from_pieces(vec![vec![(0.0, 0.0)]]), None, "a point is no path");
    assert_eq!(DrawnPath::from_pieces(Vec::new()), None);
}

#[test]
fn a_pen_lift_leaves_a_gap_that_is_not_walked() {
    let hopped = DrawnPath::from_pieces(vec![vec![(0.0, 0.0), (1.0, 0.0)], vec![(2.0, 0.0), (3.0, 0.0)]]).unwrap();
    assert!((hopped.length() - 2.0).abs() < 1.0e-12);
    assert_eq!(hopped.at(1.5, None::<usize>), Some((2.5, 0.0)));
}
