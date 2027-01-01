//! The formulas of the block in a file, told from a person's, also where another program spelled them otherwise.

use super::*;

fn formula(text: &str) -> Cell {
    Cell::with_formula(text, Some(Value::from_text("1")))
}

#[test]
fn a_size_that_takes_the_line_says_whether_it_needs_a_frame_that_turns() {
    for (text, needs) in [
        ("Width*1", Some(true)),
        ("Height*1", Some(true)),
        ("SQRT(Width^2+Height^2)", Some(false)),
        ("TEXTWIDTH(TheText)", None),
        ("Width*0.9", None),
    ] {
        assert_eq!(takes_the_line(text), needs, "{text}");
    }
}

#[test]
fn the_sizes_of_a_file_are_known_however_they_are_spelled() {
    for text in
        ["TEXTWIDTH(TheText)", "TEXTHEIGHT(TheText,TxtWidth)", &at_most(1.5), "MIN(TEXTWIDTH(TheText),1.5IN)", "MIN( TEXTWIDTH(TheText), 38.1 mm )"]
    {
        assert!(is_a_size_of_ours(&formula(text), None), "{text}");
    }
    for text in ["Width*1", "MIN(TEXTWIDTH(TheText),Width)", "MAX(TEXTWIDTH(TheText),1.5 in)", "MIN(TEXTWIDTH(TheText),1 in,2 in)"] {
        assert!(!is_a_size_of_ours(&formula(text), None), "{text}");
    }
}

#[test]
fn a_number_is_a_size_of_ours_only_where_it_is_the_one_that_was_written() {
    let number = Cell::constant(Value::from_text("2.5"));
    assert_eq!([Some(2.5), Some(2.6), None].map(|was| is_a_size_of_ours(&number, was)), [true, false, false]);
}

#[test]
fn a_turn_is_known_by_what_stands_round_its_number() {
    for text in [turn(0.0), turn(0.5), turn(-2.0), "IF(FlipX=FlipY,1,-1)*(30DEG-Angle)".to_owned()] {
        assert!(is_a_turn_of_ours(&formula(&text)), "{text}");
    }
    for text in ["-Angle", "IF(FlipX=FlipY,-1,1)*(0 deg-Angle)", "IF(FlipX=FlipY,1,-1)*(0 deg+Angle)", "0 deg"] {
        assert!(!is_a_turn_of_ours(&formula(text)), "{text}");
    }
    assert_eq!(turn(1.0e-9), UPRIGHT, "a label that is upright but for rounding");
}

#[test]
fn the_angle_of_a_frame_says_whether_it_turns_with_the_line() {
    assert!(turns_with_the_line("ATAN2(EndY-BeginY,EndX-BeginX)") && turns_with_the_line("ATAN2(EndY-BeginY, EndX-BeginX)"));
    assert!(!turns_with_the_line("0 deg") && !turns_with_the_line("ATAN2(EndX-BeginX,EndY-BeginY)"));
}
