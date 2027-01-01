use super::{LEAST_GAP, Mode, Widths, by_widths, drawn_share, lines_of, mode_of, near};

/// A number of centimetres in inches.
fn cm(value: f64) -> f64 {
    value / 2.54
}

#[test]
fn a_line_under_its_level_is_the_line_the_level_was_made_for() {
    for left in [-2.0_f64, 0.0, 0.3, 1.2, 5.0] {
        for first in [-3.0_f64, -1.0, -0.9, 0.0, 0.4] {
            for gap in [0.001, 0.25, 0.9, 2.0] {
                let lines = lines_of(Some(cm(left)), Some(cm(first)), Some(cm(gap)));
                let widths = Widths::for_lines(lines);
                let (margin, indent) = widths.paragraph(lines);
                assert!(near(margin, 0.0), "a new level leaves the paragraph no margin: {margin}");
                let read = widths.lines(margin, indent);
                assert!(near(read.left, lines.left), "{left} {first} {gap}: {read:?}");
                // No widths say a bullet left of the edge, or one not at the edge whose hang is more than twice the gap.
                let bullet = lines.left + lines.first;
                let said = bullet.abs() <= 1e-9 || (bullet > 0.0 && lines.first >= -2.0 * lines.gap - 1e-9);
                assert_eq!(widths.serves(lines), said, "{left} {first} {gap}: {read:?}");
            }
        }
    }
}

#[test]
fn a_gap_of_nothing_reaches_the_next_stop_and_a_line_with_no_room_keeps_a_thousandth_of_a_centimetre() {
    assert!(near(lines_of(None, None, None).gap, 0.5));
    assert!(near(lines_of(None, None, Some(0.0)).gap, 0.5));
    assert!(near(lines_of(Some(0.25), Some(-0.25), None).gap, 0.25), "`IndLeft` is a stop");
    let widths = Widths { space: 0.0, width: 0.0, distance: 0.0 };
    assert!(near(widths.lines(0.0, 0.0).gap, LEAST_GAP));
}

#[test]
fn a_size_is_held_to_the_limits_that_are_drawn() {
    assert_eq!(drawn_share(45.0), Some(0.45));
    assert_eq!(drawn_share(100.0), None);
    assert_eq!(drawn_share(10.0), Some(0.25));
    assert_eq!(drawn_share(400.0), Some(4.0));
    assert_eq!(drawn_share(401.0), None);
}

#[test]
fn a_level_is_placed_by_widths_when_it_states_one_or_says_so_or_holds_no_alignment() {
    for (mode, widths, aligned, bare, wanted) in [
        (Mode::Unsaid, false, false, false, true),
        (Mode::Unsaid, false, true, false, false),
        (Mode::Unsaid, false, false, true, false),
        (Mode::Alignment, false, false, false, false),
        (Mode::Alignment, true, true, false, true),
        (Mode::Widths, false, true, false, true),
        (Mode::Widths, false, false, true, true),
    ] {
        assert_eq!(by_widths(mode, widths, aligned, bare), wanted, "{mode:?} {widths} {aligned} {bare}");
    }
    assert_eq!(mode_of(Some("label-alignment")), Mode::Alignment);
    assert_eq!(mode_of(Some("label-width-and-position")), Mode::Widths);
    assert_eq!(mode_of(Some("other")), Mode::Unsaid);
    assert_eq!(mode_of(None), Mode::Unsaid);
}
