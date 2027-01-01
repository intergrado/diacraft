//! Kani proof that a text is matched with the reasons of a catalog only within its budget (`together` with [`Budget::take_steps`], as `Catalogs::row_of` asks them).
//!
//! **Not proved here:** how often the words of a row stand in a text (a search of a text for a text), and that the matcher of the shared crate `craft-i18n` tries no more places than are counted. The
//! module's tests hold the first.

use super::super::composed::Budget;
use super::{MAX_REASON_STEPS, together};

/// The steps of three rows for one text: **any** numbers. A sum is put past the limit by a first row, by a later one, and by one that takes it past the largest number; more rows go on as these do.
fn any_rows() -> [usize; 3] {
    kani::any()
}

/// The true sum of the steps of `rows`.
fn sum(rows: &[usize; 3]) -> u128 {
    rows.iter().fold(0, |sum, count| sum + *count as u128)
}

/// `together` gives the true sum of the rows' steps where it is within [`MAX_REASON_STEPS`], and a number past it where the sum is.
#[kani::proof]
#[kani::unwind(5)]
fn the_steps_of_a_text_are_their_true_sum_or_past_the_most() {
    let rows = any_rows();
    let (got, due) = (together(rows.into_iter()), sum(&rows));
    if due <= MAX_REASON_STEPS as u128 {
        assert!(got as u128 == due);
    } else {
        assert!(got > MAX_REASON_STEPS);
    }
    kani::cover!(due == MAX_REASON_STEPS as u128, "the most steps");
    kani::cover!(due > usize::MAX as u128, "a sum past the largest number");
}

/// Two texts looked up one after another within one budget, a sentence and the reason within it: the rows that are matched take at most [`MAX_REASON_STEPS`] together, whatever the texts and the
/// rows. What the first leaves is any number, so two stand for every number of texts.
#[kani::proof]
#[kani::unwind(5)]
fn the_texts_of_one_budget_are_matched_in_no_more_than_the_most_steps() {
    let budget = Budget::new();
    let (first, second) = (any_rows(), any_rows());
    let mut walked = 0_u128;
    let one = budget.take_steps(together(first.into_iter()));
    if one {
        walked += sum(&first);
    }
    let other = budget.take_steps(together(second.into_iter()));
    if other {
        walked += sum(&second);
    }
    assert!(walked <= MAX_REASON_STEPS as u128);
    kani::cover!(one & other & (walked == MAX_REASON_STEPS as u128), "two texts that use the whole budget");
    kani::cover!(one & !other & (sum(&second) <= MAX_REASON_STEPS as u128), "a text refused for what the one before it took");
    kani::cover!(!one & other, "a text matched after one that was refused");
}
