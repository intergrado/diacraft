use super::*;

#[test]
fn v10_the_cells_are_clamped() {
    let c = Cells::clamped(40.0, 2.0, -0.5, 3.0, 7.0);
    assert_eq!((c.amount, c.line_change, c.fill_change, c.seed), (25, 0.1414, 0.1414, 7));
    assert!((c.line_weight - 50.0 / 72.0).abs() < 1.0e-12, "a stored 3 is 216 pt and draws 50 pt: {}", c.line_weight);
    assert!((Cells::clamped(5.0, 0.14, 0.1, 3.0 / 72.0, 0.0).line_weight - 3.0 / 72.0).abs() < 1.0e-12);
    let kept = Cells::clamped(5.0, 0.0, 1.0, 0.0, 0.0);
    assert_eq!((kept.line_change, kept.fill_change), (0.0, 1.0), "0 and 1 are inside");
}

#[test]
fn the_amount_counts_as_its_whole_part_and_25_past_the_range() {
    for (held, want) in [(0.0, 0), (2.4, 2), (2.7, 2), (25.0, 25), (25.9, 25), (26.0, 25), (-1.0, 25), (-3.0, 25), (-0.5, 0), (1.0e300, 25)] {
        assert_eq!(Cells::clamped(held, 0.14, 0.1, 0.0, 0.0).amount, want, "amount {held}");
    }
}

#[test]
fn the_seed_counts_as_its_whole_part_modulo_65536_and_as_0_past_the_largest_whole_number() {
    let cases = [
        (65_535.0, 65_535),
        (65_536.0, 0),
        (65_537.9, 1),
        (-1.0, 65_535),
        (-65_536.0, 0),
        (2_147_483_647.0, 65_535),
        (2_147_483_648.0, 0),
        (1.0e300, 0),
        (-1.0e300, 0),
    ];
    for (seed, want) in cases {
        assert_eq!(Cells::clamped(5.0, 0.2, 0.2, 0.0, seed).seed, want, "seed {seed}");
    }
}

#[test]
fn a_cell_that_holds_no_finite_number_draws_as_5_for_the_amount_and_0_for_the_rest() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let c = Cells::clamped(bad, bad, bad, bad, bad);
        assert_eq!(c, Cells { amount: 5, line_change: 0.0, fill_change: 0.0, line_weight: 0.0, seed: 0 }, "{bad}");
    }
}
