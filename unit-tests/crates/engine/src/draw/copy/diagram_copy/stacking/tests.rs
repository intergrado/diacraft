use super::*;

/// The boxes of the legs of `path`.
fn boxes(path: &BezPath) -> Vec<Rect> {
    let mut out = Vec::new();
    leg_boxes(path, &mut out);
    out
}

/// A curve to (`size`, `size`) by way of (0, `size`), px.
fn bend(size: f64) -> BezPath {
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.quad_to((0.0, size), (size, size));
    path
}

/// A curve of some 1e12 inches, which at half a pixel takes millions of lines.
#[test]
fn a_curve_of_enormous_size_gives_some_thousands_of_boxes_at_most() {
    let quad = boxes(&bend(96e12)).len();
    assert!((1..10_000).contains(&quad), "{quad}");
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.curve_to((0.0, 96e12), (96e12, 96e12), (96e12, 0.0));
    let cubic = boxes(&path).len();
    assert!((1..10_000).contains(&cubic), "{cubic}");
}

#[test]
fn a_curve_of_an_ordinary_size_is_cut_at_half_a_pixel() {
    let path = bend(2_000.0);
    let mut lines = 0;
    flatten(path.iter(), 0.5, |element| lines += usize::from(matches!(element, PathEl::LineTo(_))));
    assert!(lines > 4, "{lines}");
    assert_eq!(boxes(&path).len(), lines);
}

#[test]
fn a_path_whose_numbers_are_not_finite_gives_no_box() {
    assert_eq!(boxes(&bend(f64::INFINITY)), []);
    assert_eq!(boxes(&bend(f64::NAN)), []);
}
