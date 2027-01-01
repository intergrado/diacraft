use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

use super::*;

/// A face whose letters reach 0.9 over the baseline and 0.3 under it.
const TALL: FaceExtent = FaceExtent { ascent: 0.9, descent: 0.3 };

#[track_caller]
fn same(got: LineBox, height: f64, above: f64) {
    let near = |a: f64, b: f64| (a - b).abs() < 1e-12;
    assert!(near(got.height, height) && near(got.above, above) && near(got.below, height - above), "{got:?}: wanted {height} tall, {above} above");
}

#[test]
fn a_line_at_one_height_of_the_font_is_the_ascent_and_the_descent() {
    same(LineBox::by_font(-1.0, TALL), 1.2, 0.9);
    same(LineBox::by_font(0.0, TALL), 1.2, 0.9);
}

#[test]
fn room_beyond_the_height_of_the_font_is_over_the_letters() {
    same(LineBox::by_font(-1.5, TALL), 1.8, 1.5);
    same(LineBox::by_font(2.0, TALL), 2.0, 1.7);
}

#[test]
fn a_tight_line_has_four_fifths_of_its_box_over_the_baseline_and_never_more_than_the_ascent() {
    same(LineBox::by_font(-0.5, TALL), 0.6, 0.48);
    // Four fifths of 1.14 are 0.912, and the ascent is 0.9.
    same(LineBox::by_font(-0.95, TALL), 1.14, 0.9);
}

#[test]
fn a_distance_shorter_than_the_font_keeps_the_descent_under_the_baseline() {
    same(LineBox::by_font(0.5, TALL), 0.5, 0.2);
}

#[test]
fn a_line_by_the_size_has_its_baseline_three_quarters_down() {
    same(LineBox::by_size(1.2), 1.2, 0.9);
}

#[test]
fn the_tallest_of_two_faces_takes_the_ascent_of_one_and_the_descent_of_the_other() {
    assert_eq!(TALL.over(FaceExtent { ascent: 0.5, descent: 0.4 }), FaceExtent { ascent: 0.9, descent: 0.4 });
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 4_000,
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    /// The laws that the proofs of `LineBox::by_font` hold on a grid of exact numbers, for lengths that round.
    #[test]
    fn a_box_by_the_font_keeps_its_laws_for_every_length(
        sp_line in prop_oneof![-1.0..0.0f64, -30.0..-1.0f64, 0.0..30.0f64, Just(0.0), Just(-1.0)],
        ascent in prop_oneof![0.0..2.0f64, 0.0..5_000.0f64, Just(0.0)],
        descent in prop_oneof![0.0..2.0f64, 0.0..5_000.0f64, Just(0.0)],
    ) {
        let own = ascent + descent;
        let line = LineBox::by_font(sp_line, FaceExtent { ascent, descent });
        let near = |a: f64, b: f64| (a - b).abs() <= 1e-12 * (1.0 + own * 30.0);
        prop_assert!(near(line.above + line.below, line.height), "{line:?}");
        let height = if sp_line > 0.0 { sp_line } else if sp_line < 0.0 { own * sp_line.abs() } else { own };
        prop_assert!(near(line.height, height), "{line:?}: wanted {height} tall");
        if sp_line < 0.0 && sp_line > -1.0 {
            prop_assert!(line.above <= ascent && line.above * 5.0 <= line.height * 4.0 + 1e-9 * (1.0 + own), "{line:?}");
            prop_assert!(line.above >= ascent || near(line.above * 5.0, line.height * 4.0), "{line:?}");
        } else {
            prop_assert!(near(line.below, descent), "{line:?}: the descent stands under the baseline");
        }
    }
}
