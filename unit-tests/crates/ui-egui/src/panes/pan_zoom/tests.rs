use super::*;

pub(super) fn area() -> Rect {
    Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0))
}

#[test]
fn dragging_the_rectangle_pans_the_page_the_other_way_by_the_same_inches() {
    let m = Map::new((10.0, 8.0), 240.0, pos2(0.0, 0.0)).unwrap();
    let mut view = View { zoom: 1.0, center: (5.0, 4.0), ..View::default() };
    let before = m.view_rect(&view, area());
    let by = vec2(12.0, -7.0);
    let (dx, dy) = pan_for(&view, &m, by);
    view.pan_by(vec2(dx as f32, dy as f32));
    let after = m.view_rect(&view, area());
    let moved = after.center() - before.center();
    assert!((moved.x - by.x).abs() < 0.05 && (moved.y - by.y).abs() < 0.05, "{moved:?} for {by:?}");
}

/// A rectangle half as wide as the paper shows half the page's width.
#[test]
fn a_rectangle_half_as_wide_as_the_paper_shows_half_the_pages_width() {
    let m = Map::new((10.0, 8.0), 240.0, pos2(0.0, 0.0)).unwrap();
    let paper = (10.0 * m.k) as f32;
    let zoom = zoom_for(&m, area(), vec2(paper / 4.0, 0.0)).unwrap();
    let shown = f64::from(area().width()) / (zoom * POINTS_PER_INCH);
    assert!((shown - 5.0).abs() < 0.01, "{shown} in of 10");
}

#[test]
fn dragging_a_corner_sets_the_zoom_that_shows_the_rectangle() {
    let m = Map::new((10.0, 8.0), 240.0, pos2(0.0, 0.0)).unwrap();
    let view = View { zoom: 1.0, center: (5.0, 4.0), ..View::default() };
    let rect = m.view_rect(&view, area());
    // A corner of the rectangle itself asks for the zoom it already has.
    let asked = zoom_for(&m, area(), rect.right_bottom() - rect.center()).unwrap();
    assert!((asked - 1.0).abs() < 0.01, "{asked}");
    // A corner half as far out asks for twice the zoom.
    let near = zoom_for(&m, area(), (rect.right_bottom() - rect.center()) * 0.5).unwrap();
    assert!((near - 2.0).abs() < 0.02, "{near}");
    // Far out is held to the zoom range; the middle itself and a number that is none ask for nothing.
    assert_eq!(zoom_for(&m, area(), vec2(1.0e6, 1.0e6)), Some(MIN_ZOOM));
    assert_eq!(zoom_for(&m, area(), vec2(0.0, 0.0)), None);
    assert_eq!(zoom_for(&m, area(), vec2(f32::NAN, 1.0)), None);
}

#[test]
fn a_box_is_drawn_from_the_press_in_the_shape_of_the_drawing_area() {
    let from = pos2(100.0, 100.0);
    for (to, far) in [((140.0, 110.0), (140.0, 130.0)), ((60.0, 110.0), (60.0, 130.0)), ((140.0, 70.0), (140.0, 70.0)), ((60.0, 85.0), (60.0, 70.0))]
    {
        let drawn = drawn_box(area(), from, pos2(to.0, to.1));
        let wanted = Rect::from_two_pos(from, pos2(far.0, far.1));
        assert!((drawn.min - wanted.min).length() < 0.01 && (drawn.max - wanted.max).length() < 0.01, "{to:?}: {drawn:?} is not {wanted:?}");
    }
}

/// A box that is drawn has the shape of the drawing area and reaches the pointer, to a hundredth of a point: from presses and to pointers all over a picture, for areas from the least to a
/// large one.
#[test]
fn a_box_drawn_reaches_the_pointer() {
    let places: Vec<Pos2> = (0..=20_u16).flat_map(|x| (0..=20_u16).map(move |y| pos2(f32::from(x) * 11.9 + 0.3, f32::from(y) * 9.7 + 1.1))).collect();
    for (width, height) in [(16.0, 16.0), (16.0, 2_160.0), (3_840.0, 16.0), (933.3, 611.7), (3_840.0, 2_000.0)] {
        let area = Rect::from_min_size(pos2(200.0, 150.0), vec2(width, height));
        for (from, to) in places.iter().step_by(37).flat_map(|from| places.iter().map(move |to| (*from, *to))) {
            let drawn = drawn_box(area, from, to);
            assert!(drawn.expand(0.01).contains(to) && drawn.contains(from), "{from:?} to {to:?} in {width} by {height}: {drawn:?}");
            assert!((drawn.width() * height - drawn.height() * width).abs() <= 1.0e-3 * width * height, "{drawn:?} in {width} by {height}");
        }
    }
}
