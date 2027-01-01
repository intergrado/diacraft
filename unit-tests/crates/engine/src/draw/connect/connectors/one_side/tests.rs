use super::*;

/// The box from `lo` to `hi`.
fn quad(lo: P, hi: P) -> Quad {
    [lo, (hi.0, lo.1), hi, (lo.0, hi.1)]
}

#[test]
fn the_line_leaves_and_comes_back_by_one_side_and_its_far_leg_lies_outside_it() {
    let of = quad((1.0, 1.0), (3.0, 2.0));
    for (way, begin, end, corners) in [
        (Dir::Up, (2.0, 2.0), (6.0, 1.5), [(2.0, 2.25), (6.0, 2.25)]),
        (Dir::Down, (2.0, 1.0), (6.0, 1.5), [(2.0, 0.75), (6.0, 0.75)]),
        (Dir::Right, (3.0, 1.5), (2.5, -2.0), [(3.25, 1.5), (3.25, -2.0)]),
        (Dir::Left, (1.0, 1.5), (1.5, -2.0), [(0.75, 1.5), (0.75, -2.0)]),
    ] {
        assert_eq!(one_side([begin, end], way, &of, 0.25), [begin, corners[0], corners[1], end], "{way:?}");
    }
}

#[test]
fn the_far_leg_is_measured_from_the_side_of_the_box_and_not_from_the_end_on_an_outline_inside_it() {
    let of = quad((1.0, 1.0), (3.0, 2.0));
    assert_eq!(one_side([(2.0, 1.8), (6.0, 1.5)], Dir::Up, &of, 0.25)[1], (2.0, 2.25));
}
