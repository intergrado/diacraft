//! PackBits, one header at a time: what a header says by the rule of TIFF 6.0 is what stands in the row.
//!
//! **What follows from it.** The writer puts a header down, then the bytes it is for, and goes on behind those that the header counts. So the row reads back, header by header. A run is at least one byte
//! shorter than its bytes, a stretch is one longer, and a stretch that is neither full nor the last has a run behind it. So a packed row has at most one byte more than the row for its last stretch and one for
//! each full 128 bytes.
//!
//! **Not proved here:** the list that the writer adds to, whose length the solver does not know. A unit test packs and reads back every row of up to eight bytes out of three.

use super::headed;

/// What is behind a header by the rule of the format, whatever the bytes of the `row` are: a header from 0 to 127 stands before one byte more as they are, one from -1 to -127 before a byte that stands once
/// more than that without its sign, and -128 before nothing. Answers the header and how many bytes it is for.
fn check(row: &[u8]) -> (u8, usize) {
    let (header, taken, is_run) = headed(row[0], row);
    let said = i16::from(header.cast_signed());
    assert!(taken >= 1 && taken <= row.len());
    assert!(said != -128 && is_run == (said < 0));
    assert!(taken == usize::from(said.unsigned_abs()) + 1);
    if is_run {
        // Any byte that is counted is the one that stands behind the header.
        let at = kani::any_where(|at: &usize| *at < taken);
        assert!(taken >= 3 && row[at] == row[0]);
    } else {
        let is_before_a_run = taken + 3 <= row.len() && row[taken] == row[taken + 1] && row[taken] == row[taken + 2];
        assert!(taken == row.len() || taken == 128 || is_before_a_run);
    }
    kani::cover!(is_run & (taken < row.len()), "a run with bytes behind it");
    kani::cover!(!is_run & (taken < row.len()), "a stretch with bytes behind it");
    (header, taken)
}

/// Any row of up to six bytes, the least that hold a stretch of three and a run of three.
#[kani::proof]
#[kani::unwind(8)]
fn a_header_says_what_stands_in_a_short_row() {
    let row: [u8; 6] = kani::any();
    let length = kani::any_where(|length: &usize| *length >= 1 && *length <= 6);
    check(&row[..length]);
    kani::cover!(length == 1, "one byte");
}

/// Any row of 131 bytes, which is three more than a header counts: a run and a stretch each end at 128.
#[kani::proof]
#[kani::unwind(133)]
fn a_header_counts_at_most_128_bytes_of_a_long_row() {
    let row: [u8; 131] = kani::any();
    let (header, taken) = check(&row);
    kani::cover!((taken == 128) & (header == 129), "the longest run");
    kani::cover!((taken == 128) & (header == 127), "the longest stretch");
}
