use super::*;

/// The line ahead of a place among lines of any pitch a ruler or a grid has, from a place on a line, a hair to either side of one, and between two.
#[test]
fn the_next_line_is_the_first_ahead_from_on_beside_and_between_lines() {
    let apart = 1.0e-6;
    for pitch in [1.0 / 16.0, 0.1, 0.2, 1.0 / 25.4, 1.0 / 3.0, 0.039_370_078_740_157_48] {
        for origin in [0.0, 0.37, -11.0] {
            let marks = Marks { pitch, origin };
            for n in -200..=200 {
                for off in [0.0, 9.0e-7, -9.0e-7, 1.1e-6, -1.1e-6, pitch / 2.0, -pitch / 3.0] {
                    let from = origin + f64::from(n) * pitch + off;
                    for forward in [true, false] {
                        let line = marks.next_line(from, forward, apart).unwrap();
                        let ahead = if forward { line - from } else { from - line };
                        assert!(ahead > apart && ahead <= pitch + apart + 1.0e-12, "{pitch} {origin} {n} {off} {forward}: {line}");
                    }
                }
            }
        }
    }
}

#[test]
fn there_is_no_next_line_for_a_place_that_is_no_number_and_among_lines_too_close() {
    let marks = Marks { pitch: 0.125, origin: 0.0 };
    for from in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1.0e300] {
        assert_eq!(marks.next_line(from, true, 1.0e-6), None, "{from}");
    }
    assert_eq!(Marks { pitch: 1.0e-6, origin: 0.0 }.next_line(1.0, true, 1.0e-6), None);
}
