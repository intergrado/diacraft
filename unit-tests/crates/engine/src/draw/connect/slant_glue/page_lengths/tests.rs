use super::*;

/// The box `size` wide and tall `across` to the right of the box of `first` with its middle at 0, 0, and `up` above it.
fn boxes(first: P, second: P, (across, up): P) -> (Box2, Box2) {
    let a = ((-first.0 / 2.0, -first.1 / 2.0), (first.0 / 2.0, first.1 / 2.0));
    let lo = (a.1.0 + across, a.1.1 + up);
    (a, (lo, (lo.0 + second.0, lo.1 + second.1)))
}

/// A page with an average shape size of `size` and 0.375 in between shapes.
fn page(size: f64) -> PageLengths {
    PageLengths { per_inch: 1.0, leg: (0.125, 0.125), pitch: (size + 0.375, size + 0.375), spacing: None }
}

#[test]
fn how_far_apart_boxes_stand_for_a_bend_across_first_goes_by_the_page_and_by_their_shorter_sides() {
    let small = (1.0, 0.75);
    for (size, first, second, limit) in [
        (0.25, small, small, 0.475),
        (0.5, small, small, 0.725),
        (0.25, (2.0, 1.5), (2.0, 1.5), 0.325),
        (0.25, (1.0, 1.0), (1.0, 1.0), 0.425),
        (0.25, (2.0, 0.75), (2.0, 0.75), 0.475),
        (0.25, small, (2.0, 1.5), 0.4),
    ] {
        let is_across = |gaps: P| {
            let (a, b) = boxes(first, second, gaps);
            assert_eq!(page(size).is_across_first(a, b), page(size).is_across_first(b, a), "from either one");
            page(size).is_across_first(a, b)
        };
        let what = format!("{first:?} and {second:?}, shapes of {size}");
        assert_eq!([limit - 0.0025, limit, limit + 0.0025].map(|across| is_across((across, 0.1))), [false, true, true], "{what}, across");
        assert_eq!([limit - 0.0025, limit, limit + 0.0025].map(|up| is_across((3.0, up))), [true, false, false], "{what}, up");
    }
}

#[test]
fn boxes_are_close_along_a_flow_up_to_twice_the_least_leg() {
    let page = PageLengths { per_inch: 1.0, leg: (0.125, 0.0625), pitch: (0.625, 0.625), spacing: None };
    assert_eq!([0.24, 0.25, 0.26].map(|gap| page.is_close(Axis::X, gap)), [true, true, false]);
    assert_eq!([0.12, 0.125, 0.13].map(|gap| page.is_close(Axis::Y, gap)), [true, true, false]);
}
