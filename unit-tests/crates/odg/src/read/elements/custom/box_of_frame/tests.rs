use super::*;

fn sides(text: &str, ty: Option<&str>, frame: (f64, f64)) -> Option<(f64, f64, f64, f64)> {
    box_of_shape(text, ty, frame)?.ok().map(|b| (b.left, b.top, b.width, b.height))
}

#[test]
fn a_side_of_no_size_is_the_frames_in_hundredths_of_a_millimetre() {
    let ty = Some("ooxml-non-primitive");
    assert_eq!(sides("0 0 0 0", ty, (1.0, 2.0)), Some((0.0, 0.0, 2540.0, 5080.0)));
    assert_eq!(sides("5 6 0 700", ty, (1.0, 2.0)), Some((5.0, 6.0, 2540.0, 700.0)));
    assert_eq!(sides("5 6 700 0", ty, (1.0, 2.0)), Some((5.0, 6.0, 700.0, 5080.0)));
    assert_eq!(sides("0 0 100 100", ty, (1.0, 2.0)), Some((0.0, 0.0, 100.0, 100.0)), "a box with a size is its own");
}

#[test]
fn a_box_that_is_none_stays_none() {
    for ty in [None, Some("non-primitive"), Some("can"), Some("Ooxml-can")] {
        assert_eq!(box_of_shape("0 0 0 0", ty, (1.0, 1.0)), Some(Err(BoxFault::Empty)), "{ty:?}");
        assert!(!has_box_of_the_frame("0 0 0 0", ty));
    }
    let ty = Some("ooxml-can");
    assert_eq!(box_of_shape("0 0 -1 0", ty, (1.0, 1.0)), Some(Err(BoxFault::Empty)), "a side below 0");
    assert_eq!(box_of_shape("0 0 0", ty, (1.0, 1.0)), None);
    assert!(!has_box_of_the_frame("0 0 0", ty) && !has_box_of_the_frame("0 0 1 1", ty));
}

#[test]
fn a_frame_of_no_size_or_past_every_number_still_gives_a_box() {
    for frame in [(0.0, 0.0), (-1.0, f64::NAN), (f64::MAX, f64::INFINITY)] {
        assert_eq!(sides("0 0 0 0", Some("ooxml-can"), frame), Some((0.0, 0.0, 1.0, 1.0)), "{frame:?}");
    }
}

#[test]
fn a_side_is_the_frames_where_the_box_says_none() {
    let ty = Some("ooxml-can");
    for (text, wanted) in [("0 0 0 0", (true, true)), ("5 6 0 700", (true, false)), ("5 6 700 0", (false, true)), ("0 0 1 1", (false, false))] {
        assert_eq!(sides_of_the_frame(text, ty, None), wanted, "{text}");
        assert_eq!(sides_of_the_frame(text, Some("can"), None), (false, false), "{text}");
    }
    for text in ["", "0 0 0", "0 0 -1 0", "0 0 0 -1"] {
        assert_eq!(sides_of_the_frame(text, ty, None), (false, false), "{text}");
    }
}

#[test]
fn a_sub_view_size_is_whole_numbers_above_zero_in_one_blank() {
    let ty = Some("ooxml-can");
    assert_eq!(sub_view_size("0 0 0 0", ty, Some("21600 21600")), Some((Some(21600.0), Some(21600.0))));
    assert_eq!(sub_view_size("0 0 0 0", ty, Some("21600")), Some((Some(21600.0), None)));
    assert_eq!(sub_view_size("0 0 0 0", ty, Some("21600 10800 21600 10800")), Some((Some(21600.0), Some(10800.0))));
    assert_eq!(sub_view_size("0 0 0 0", ty, Some("21600 21600 10800 10800")), None);
    assert_eq!(sub_view_size("0 0 0 0", ty, Some("21600 10800 21600")), None);
    for bad in
        ["21600.0 21600", "21600,21600", " 21600 21600", "21600 21600 ", "21600  21600", "word 21600", "0 21600", "-21600 21600", "+21600 21600", ""]
    {
        assert_eq!(sub_view_size("0 0 0 0", ty, Some(bad)), None, "{bad:?}");
    }
    assert_eq!(sub_view_size("0 0 0 0", ty, None), None);
    assert_eq!(sub_view_size("0 0 21600 21600", ty, Some("21600 21600")), None, "a box with a size");
    assert_eq!(sub_view_size("0 0 0 0", Some("can"), Some("21600 21600")), None, "another type");
    assert_eq!(sub_view_size("0 0 0 700", ty, Some("21600 21600")), Some((Some(21600.0), Some(21600.0))));
}

#[test]
fn the_sub_view_size_is_the_paths_box_and_leaves_the_places_box() {
    let ty = Some("ooxml-can");
    let places = |text: &str, ty: Option<&str>, frame: (f64, f64)| {
        box_of_shape(text, ty, frame).and_then(|r| r.ok()).map(|b| (b.left, b.top, b.width, b.height))
    };
    let path = |text: &str, ty: Option<&str>, frame: (f64, f64), sub: Option<&str>| {
        box_of_path(text, ty, frame, sub).and_then(|r| r.ok()).map(|b| (b.left, b.top, b.width, b.height))
    };
    assert_eq!(path("0 0 0 0", ty, (1.0, 2.0), Some("21600 10800")), Some((0.0, 0.0, 21600.0, 10800.0)));
    assert_eq!(path("5 6 0 0", ty, (1.0, 2.0), Some("21600")), Some((5.0, 6.0, 21600.0, 5080.0)));
    assert_eq!(path("5 6 0 700", ty, (1.0, 2.0), Some("21600 10800")), Some((5.0, 6.0, 21600.0, 700.0)));
    assert_eq!(path("0 0 0 0", ty, (1.0, 2.0), Some("21600 21600 10800 10800")), Some((0.0, 0.0, 2540.0, 5080.0)));
    assert_eq!(path("0 0 100 100", ty, (1.0, 2.0), Some("21600 21600")), Some((0.0, 0.0, 100.0, 100.0)));
    assert_eq!(places("0 0 0 0", ty, (1.0, 2.0)), Some((0.0, 0.0, 2540.0, 5080.0)));
    assert_eq!(sides_of_the_frame("0 0 0 0", ty, Some("21600 21600")), (false, false));
    assert_eq!(sides_of_the_frame("0 0 0 0", ty, Some("21600")), (false, true));
    assert_eq!(sides_of_the_frame("0 0 0 700", ty, Some("21600 21600")), (false, false));
    assert_eq!(sides_of_the_places("0 0 0 0", ty), (true, true));
}
