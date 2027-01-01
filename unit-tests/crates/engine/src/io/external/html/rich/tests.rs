use super::*;

/// The indent at the start of the one paragraph of `html`, in twips.
fn indent_of(html: &str) -> Option<f64> {
    let made = rich_words(html, 10_000, false).unwrap().unwrap().unwrap();
    made.spans.iter().find_map(|span| span.format.ind_left).map(|inches| inches * 1_440.0)
}

/// A length in points that a copy writes for whole twips, a twentieth of a point each, is read as those twips.
#[test]
fn a_length_in_points_that_a_copy_wrote_is_read_as_the_same_twips() {
    for n in (1..=144_000).step_by(113).chain([1, 19, 20, 21, 143_999, 144_000]) {
        let html = format!("<p style=\"margin-left:{}.{:02}pt\">x</p>", n / 20, n % 20 * 5);
        let twips = indent_of(&html).unwrap();
        assert!((twips - f64::from(n)).abs() < 1.0e-6, "{html}: {twips}");
    }
}

#[test]
fn a_length_of_px_that_is_no_number_is_none_and_one_too_large_is_the_most() {
    for px in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0] {
        assert_eq!((inches(px), space(px)), (None, None), "{px}");
    }
    assert_eq!((inches(f64::MIN), space(f64::MIN)), (Some(-MAX_INCHES), None));
    assert_eq!((inches(f64::MAX), space(f64::MAX)), (Some(MAX_INCHES), Some(MAX_SPACE_POINTS)));
}
