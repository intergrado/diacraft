use super::*;

#[test]
fn a_whole_number_states_the_stretch_and_nothing_else_does() {
    for stated in ["0", "-0", "-5", " 500", "\t500", "0500", "21600", "99999999999", "", "  "] {
        assert!(whole_number(stated).is_some(), "{stated:?}");
    }
    for stated in ["500.0", "500.5", "+500", "5e2", "500cm", "0x1", "x", "-", "500 ", "5 0"] {
        assert_eq!(whole_number(stated), None, "{stated:?}");
    }
    assert_eq!(whole_number(""), Some(0.0));
}

#[test]
fn a_way_stretches_as_many_times_as_its_side_of_the_frame_is_longer() {
    let wide = Stretch::of(Some("5"), Some("5"), None, (12.0, 4.0));
    assert_eq!(wide.factor, (Some(3.0), Some(1.0)));
    let high = Stretch::of(Some("5"), Some("5"), None, (4.0, 12.0));
    assert_eq!(high.factor, (Some(1.0), Some(3.0)));
    for frame in [(4.0, 4.0), (4.0, 0.0), (0.0, 4.0), (0.0, 0.0)] {
        let none = Stretch::of(Some("5"), Some("5"), None, frame);
        assert!(none.factor.0 == Some(1.0) && none.factor.1.is_some_and(f64::is_finite), "{frame:?}: {:?}", none.factor);
    }
}

#[test]
fn the_number_that_switches_off_stops_a_type_that_stretches() {
    let off = Stretch::of(Some("-2147483648"), None, Some("round-rectangle"), (12.0, 4.0));
    assert_eq!(off.factor, (None, Some(1.0)));
    assert_eq!(off.number, (OFF, OF_THE_TYPE));
    let none = Stretch::of(None, None, Some("non-primitive"), (12.0, 4.0));
    assert_eq!((none.factor, none.number), ((None, None), (OFF, OFF)));
    let across = Stretch::of(None, None, Some("brace-pair"), (12.0, 4.0));
    assert_eq!((across.factor, across.number), ((Some(3.0), None), (OF_THE_TYPE, OFF)));
}

#[test]
fn a_type_stretches_by_its_own_spelling() {
    assert_eq!(ways_of_type("mso-spt195"), (true, true));
    assert_eq!(ways_of_type("bracket-pair"), (true, false));
    for other in ["Round-Rectangle", "ROUND-RECTANGLE", "mso-spt188", "mso-spt0195", "rectangle", ""] {
        assert_eq!(ways_of_type(other), (false, false), "{other}");
    }
}

#[test]
fn right_and_bottom_go_out_with_the_box() {
    let vb = ViewBox { left: 200.0, top: 0.0, width: 1000.0, height: 1000.0 };
    let wide = Stretch::of(Some("1"), Some("1"), None, (12.0, 4.0));
    assert_eq!((wide.right(&vb), wide.bottom(&vb)), (3600.0, 1000.0));
    assert_eq!(wide.right_text(&vb), ("User.ODFViewWidth*1200/1000".to_owned(), true));
    assert_eq!(wide.bottom_text(&vb), ("User.ODFViewHeight".to_owned(), false));
    let none = Stretch::default();
    assert_eq!((none.right(&vb), none.right_text(&vb)), (1200.0, ("1200".to_owned(), false)));
}
