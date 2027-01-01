use super::*;

/// A box from (2, -1) to (4, 1), closed.
const AREA: [P; 5] = [(2.0, -1.0), (4.0, -1.0), (4.0, 1.0), (2.0, 1.0), (2.0, -1.0)];

#[test]
fn a_line_loses_the_stretch_that_an_area_covers() {
    assert_eq!(outside(&[(0.0, 0.0), (6.0, 0.0)], &AREA), [vec![(0.0, 0.0), (2.0, 0.0)], vec![(4.0, 0.0), (6.0, 0.0)]]);
    // One that ends in the area, one that begins there, and one with a corner in it.
    assert_eq!(outside(&[(0.0, 0.0), (3.0, 0.0)], &AREA), [vec![(0.0, 0.0), (2.0, 0.0)]]);
    assert_eq!(outside(&[(3.0, 0.0), (6.0, 0.0)], &AREA), [vec![(4.0, 0.0), (6.0, 0.0)]]);
    assert_eq!(outside(&[(0.0, 0.0), (3.0, 0.0), (3.0, 5.0)], &AREA), [vec![(0.0, 0.0), (2.0, 0.0)], vec![(3.0, 1.0), (3.0, 5.0)]]);
}

#[test]
fn a_line_beside_an_area_is_whole_and_one_inside_it_is_gone() {
    let beside = [(0.0, 3.0), (3.0, 3.0), (6.0, 3.0)];
    assert_eq!(outside(&beside, &AREA), [beside.to_vec()]);
    assert_eq!(outside(&[(2.5, 0.0), (3.5, 0.5)], &AREA), Vec::<Vec<P>>::new());
    // No area at all, and no line.
    assert_eq!(outside(&beside, &[]), [beside.to_vec()]);
    assert_eq!(outside(&[], &AREA), Vec::<Vec<P>>::new());
}
