//! The rows, and the lengths, from dashes made of values.

use super::{HAIRLINE, LEAST, stand_in};
use crate::read::styling::styles::{Dash, Run};

/// The weight of the lines here, in inches (0.05 cm).
const W: f64 = 0.05 / 2.54;

/// A dash of `first` and `second`, each a count and a length in per cent of the weight, with a gap in per cent.
fn percents(first: (u32, f64), second: Option<(u32, f64)>, gap: f64) -> Dash {
    Dash {
        dots1: Some(first.0),
        dots1_length: Some(Run::Percent(first.1)),
        dots2: second.map(|(n, _)| n),
        dots2_length: second.map(|(_, l)| Run::Percent(l)),
        distance: Some(Run::Percent(gap)),
        ..Dash::default()
    }
}

#[test]
fn each_row_of_the_table_is_chosen_by_its_own_lengths() {
    // As seen, in per cent: the mark and the gap of each row, flat.
    for (n, first, second, gap) in [
        (2, (1, 800.0), None, 400.0),
        (3, (1, 100.0), None, 400.0),
        (9, (1, 400.0), None, 200.0),
        (16, (1, 1600.0), None, 800.0),
        (17, (1, 100.0), None, 800.0),
        (23, (1, 200.0), None, 100.0),
        (4, (1, 800.0), Some((1, 100.0)), 400.0),
        (11, (1, 400.0), Some((1, 100.0)), 200.0),
        (18, (1, 1600.0), Some((1, 100.0)), 800.0),
        (5, (1, 800.0), Some((2, 100.0)), 400.0),
        (12, (1, 400.0), Some((2, 100.0)), 200.0),
        (19, (1, 1600.0), Some((2, 100.0)), 800.0),
        (6, (2, 800.0), Some((1, 100.0)), 400.0),
        (13, (2, 400.0), Some((1, 100.0)), 200.0),
        (20, (2, 1600.0), Some((1, 100.0)), 800.0),
        (7, (1, 2000.0), Some((1, 800.0)), 400.0),
        (14, (1, 1000.0), Some((1, 400.0)), 200.0),
        (21, (1, 4000.0), Some((1, 1600.0)), 800.0),
        (8, (1, 2000.0), Some((2, 800.0)), 400.0),
        (15, (1, 1000.0), Some((2, 400.0)), 200.0),
        (22, (1, 4000.0), Some((2, 1600.0)), 800.0),
    ] {
        let dash = percents(first, second, gap);
        assert_eq!(stand_in(Some(&dash), W, false), Some(n), "{dash:?}");
    }
    // 10 is 1 and 2: it is also as near as 23 to equal marks and gaps, and the lower number wins.
    for gap in [200.0, 100.0] {
        assert_eq!(stand_in(Some(&percents((1, 100.0), None, gap)), W, false), Some(10));
    }
}

#[test]
fn counts_of_any_size_and_the_missing_forms_are_read_without_a_fault() {
    let huge = percents((u32::MAX, 800.0), Some((u32::MAX, 100.0)), 400.0);
    assert_eq!(stand_in(Some(&huge), W, false), Some(4));
    assert_eq!(stand_in(Some(&Dash::default()), W, false), None, "no mark of either kind");
    // A count of 0 beside a length is 1, a mark of 0 per cent is one weight and only the second kind draws alone.
    let second_only = Dash { dots2: Some(0), dots2_length: Some(Run::Percent(0.0)), distance: Some(Run::Percent(200.0)), ..Dash::default() };
    assert_eq!(stand_in(Some(&second_only), W, false), Some(10));
    // No dash at all is marks and gaps of the least length: a weight of that length makes them 1 and 1.
    assert_eq!(stand_in(None, LEAST, false), Some(10));
    // A line of no weight is drawn a quarter point wide, and a percentage is a share of the least length there.
    let dash = percents((1, 197.0), None, 197.0);
    assert_eq!(stand_in(Some(&dash), 0.0, false), Some(2));
    assert!((1.97 * LEAST / HAIRLINE - 6.03).abs() < 0.01);
}

#[test]
fn lengths_that_are_no_numbers_give_no_row() {
    let dash = Dash { dots1: Some(1), dots1_length: Some(Run::Inches(f64::MAX)), distance: Some(Run::Inches(f64::MAX)), ..Dash::default() };
    assert_eq!(stand_in(Some(&dash), 1e-300, false), None);
}
