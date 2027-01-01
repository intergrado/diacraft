use super::*;

/// Every length of whole twips that a length of text may be, 100 inches either way, is written as those twips, and in points as the twentieths they are, with no digit more.
#[test]
fn every_whole_number_of_twips_is_written_as_it_is_in_both_units() {
    for n in -144_000_i32..=144_000 {
        let inches = f64::from(n) / 1_440.0;
        assert_eq!(twips(inches), i64::from(n));
        let (sign, whole, hundredths) = (if n < 0 { "-" } else { "" }, n.abs() / 20, n.abs() % 20 * 5);
        let wanted = match hundredths {
            _ if n == 0 => "0".to_owned(),
            0 => format!("{sign}{whole}pt"),
            tenths if tenths % 10 == 0 => format!("{sign}{whole}.{}pt", tenths / 10),
            _ => format!("{sign}{whole}.{hundredths:02}pt"),
        };
        assert_eq!(css_length(inches), wanted, "{n}");
    }
}

#[test]
fn a_length_that_is_no_number_is_none_and_one_too_large_is_the_most() {
    for inches in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!((twips(inches), css_length(inches)), (0, "0".to_owned()));
    }
    assert_eq!((twips(1.0e300), css_length(1.0e300)), (144_000, "7200pt".to_owned()));
    assert_eq!((twips(-101.0), css_length(-101.0)), (-144_000, "-7200pt".to_owned()));
}
