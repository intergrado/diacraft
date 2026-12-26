use super::*;

/// A side is as large as the drawing's scale over the page's, and a scale that is no finite number above 0 counts as 1.
#[test]
fn a_side_is_as_large_as_the_scales_make_it() {
    assert_eq!(scaled(11.0, Some(48.0), Some(1.0)), 528.0);
    assert_eq!(scaled(8.5, Some(1.0), Some(0.5)), 17.0);
    for unusable in [None, Some(0.0), Some(-1.0), Some(f64::NAN), Some(f64::INFINITY), Some(f64::NEG_INFINITY)] {
        assert_eq!(scaled(11.0, unusable, Some(0.5)), 22.0, "{unusable:?}");
        assert_eq!(scaled(11.0, Some(2.0), unusable), 22.0, "{unusable:?}");
    }
}

/// Scales whose side would be no finite length above 0 leave the side of the new page.
#[test]
fn scales_that_give_no_length_leave_the_side_as_it_is() {
    assert_eq!(scaled(11.0, Some(f64::MAX), Some(f64::MIN_POSITIVE)), 11.0);
    assert_eq!(scaled(11.0, Some(f64::MIN_POSITIVE), Some(f64::MAX)), 11.0);
}
