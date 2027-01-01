use super::*;

#[test]
fn the_number_of_recent_drawings_keeps_the_leading_digits_up_to_50() {
    assert_eq!(parse_recent_count("0"), Ok(0));
    assert_eq!(parse_recent_count(" 50 "), Ok(50));
    assert_eq!(parse_recent_count("12"), Ok(12));
    // 999 stores 9 (observed); 51 gives 5 and 120 gives 12 (ours).
    assert_eq!(parse_recent_count("999"), Ok(9));
    assert_eq!(parse_recent_count("51"), Ok(5));
    assert_eq!(parse_recent_count("120"), Ok(12));
    assert_eq!(parse_recent_count("4294967296"), Ok(42));
    assert_eq!(parse_recent_count("007"), Ok(7));
    for bad in ["-1", "1.5", "", "ten", "12a", "+3"] {
        assert_eq!(parse_recent_count(bad), Err("Type a whole number from 0 to 50.".to_owned()), "{bad:?}");
    }
}
