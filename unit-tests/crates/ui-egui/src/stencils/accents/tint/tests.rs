use super::*;

#[test]
fn the_middle_of_a_crescent_is_in_the_crescent() {
    // An L: the middle of its box is outside it.
    let points = [(0.0, 0.0), (10.0, 0.0), (10.0, 1.0), (1.0, 1.0), (1.0, 10.0), (0.0, 10.0), (0.0, 0.0)];
    let triangles = crate::edit::geom::triangulate(&points);
    let at = middle(&points, &triangles).unwrap();
    assert!(inside_polygon(&points, at), "{at:?}");
    assert!(!inside_polygon(&points, (5.0, 5.0)));
    assert_eq!(middle(&points, &[]), None);
    assert_eq!(middle(&points, &[[0, 1, 99]]), None);
}
