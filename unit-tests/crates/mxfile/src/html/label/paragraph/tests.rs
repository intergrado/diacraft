use super::*;

/// The measure of a paragraph pasted into a room whose lines are `line` high, with no line height on its runs.
fn pasted(line: LineHeight) -> Measure {
    let room = Room { line, ..Room::root(12.0) };
    Measure { room, before: 0.0, mark: None, largest: 0.0, tallest: 0.0, factor: 0.0 }
}

/// The share that a `SpLine` stands for: 1.2 for none.
fn share_of(line: Option<f64>) -> f64 {
    line.map_or(PLAIN_LINE, |line| -line)
}

/// Every line height in hundredths from 0.01 to 5, for letters of every half px to 100 and of every whole one to 2,000.
#[test]
fn a_line_height_without_a_unit_is_its_own_share_for_letters_of_every_size() {
    for hundredths in 1..=500_u32 {
        let share = f64::from(hundredths) / 100.0;
        for halves in (1..=200).chain((202..=4_000).step_by(2)) {
            let size = f64::from(halves) / 2.0;
            let line = paste_line(pasted(LineHeight::Share(share)), size, 0.0);
            assert_eq!(share_of(line), share, "{share} of letters of {size} px");
            assert_eq!(line.is_none(), hundredths == 120, "{share}: 1.2 alone is the plain one");
        }
    }
}

#[test]
fn the_largest_line_height_of_a_paste_counts() {
    // A run's own share and its own height, over those of the block.
    let of = |factor: f64, tallest: f64| paste_line(Measure { factor, ..pasted(LineHeight::Share(1.5)) }, 16.0, tallest);
    assert_eq!((of(0.0, 0.0), of(2.0, 0.0), of(2.0, 40.0), of(2.0, 20.0)), (Some(-1.5), Some(-2.0), Some(-2.5), Some(-2.0)));
}

#[test]
fn a_line_height_of_no_number_is_none_or_a_share() {
    for size in [0.0, -1.0, f64::NEG_INFINITY] {
        assert_eq!(spline(20.0, size), None, "letters of {size} px");
    }
    for size in [0.5, 16.0, 1.0e7, f64::INFINITY, f64::NAN] {
        for height in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -20.0, 0.0, 1.0e-300, 1.0e300] {
            let line = spline(height, size);
            assert!(line.is_none_or(|line| line.is_finite() && line <= -0.01), "{height} px of letters of {size} px: {line:?}");
        }
    }
}

/// Letters as small as a style may say: the share of a line of 14.4 px is past the largest number, and they take the plain line height.
#[test]
fn letters_of_next_to_no_size_have_a_line_height_that_is_a_number() {
    for size in [1.0e-303, f64::MIN_POSITIVE, 5.0e-324] {
        assert_eq!(spline(14.4, size), None, "letters of {size} px");
    }
}

/// Letters so large that a line of them is higher than the farthest a sum of lengths goes.
#[test]
fn a_line_height_without_a_unit_is_its_own_share_for_the_largest_letters() {
    for size in [6_000.0, 8_000.0, 100_000.0] {
        assert_eq!(paste_line(pasted(LineHeight::Share(1.5)), size, 0.0), Some(-1.5), "letters of {size} px");
    }
}
