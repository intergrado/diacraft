use super::*;

/// Every length of whole twips that a length of text may be is read as that many twentieths of a point, so that a length which a copy wrote comes back as it was.
#[test]
fn every_whole_number_of_twips_is_read_as_it_is() {
    for n in 1_i32..=144_000 {
        let (twips, wanted) = (i64::from(n), f64::from(n) / 1_440.0);
        assert_eq!((inches(twips), inches(-twips)), (Some(wanted), Some(-wanted)));
        assert_eq!(space(twips), Some(f64::from(n) / 20.0));
        assert_eq!(line_of(-twips, false), Some(LineSpacing::Points(f64::from(n) / 20.0)));
    }
}

/// A multiple of the line is read as half its number in percent, but for the one that is a single line, which sets nothing.
#[test]
fn every_multiple_of_a_line_is_half_its_number_in_percent() {
    for n in 1_i32..=2_100 {
        let wanted = (n != 240).then(|| LineSpacing::Percent((f64::from(n) / 2.0).min(1_000.0)));
        assert_eq!(line_of(i64::from(n), true), wanted, "{n}");
        assert_eq!(line_of(-i64::from(n), true), None);
    }
}

#[test]
fn the_largest_numbers_there_are_end_at_the_limits() {
    assert_eq!((inches(i64::MAX), inches(i64::MIN)), (Some(MAX_INCHES), Some(-MAX_INCHES)));
    assert_eq!((space(i64::MAX), space(i64::MIN)), (Some(MAX_SPACE_POINTS), None));
    assert_eq!(line_of(i64::MIN, false), Some(LineSpacing::Points(MAX_SPACE_POINTS)));
    assert_eq!((line_of(i64::MAX, true), line_of(i64::MIN, true)), (Some(LineSpacing::Percent(MAX_PERCENT)), None));
}
