//! Kani proofs of the marks and gaps that a line pattern stands for (`joined`, `gaps` and `marks_and_gaps`): a count of lengths that is even, none of them below 0, and together one
//! tile, as much of it marks as the marks of all copies cover.
//!
//! **Bounds.** One harness for each number of marks up to three: a first one, one between, and a last one, which are the kinds there are. A pattern holds 32 marks at the most (`MOST_MARKS`), and each
//! more between the first and the last is one as the second of three is.
//!
//! **Not proved here:** what a mark is (`level`, `filled` and `dot` read paths and measure areas), where white hides the line, and in which order the lengths come. The module's tests hold them.

use super::{NEAR, Stretch, gaps, joined, marks_and_gaps};

/// The parts that a tile is cut into, where the sums are exact.
const PARTS: u8 = 4;

/// `N` marks as `within_a_tile` gives them: each from left to right and more than [`NEAR`] past the one before, and each begins less than a tile after the first. The first begins and the last ends
/// anywhere to a million tiles either way.
fn any_marks<const N: usize>() -> [Stretch; N] {
    let marks: [Stretch; N] = kani::any();
    let first = marks[0].0;
    kani::assume(first >= -1.0e6 && first <= 1.0e6);
    let mut end = first;
    for (at, mark) in marks.iter().enumerate() {
        kani::assume(at == 0 || mark.0 > end + NEAR && mark.0 < first + 1.0);
        kani::assume(mark.0 <= mark.1 && mark.1 <= 2.0e6);
        end = mark.1;
    }
    marks
}

/// `marks_and_gaps` of `N` marks at any places: a mark and a gap at a time, so an even count of lengths, at most one of each for each mark, and none is below 0. Marks that end clear of the next tile
/// have one of each, and there is none at all only where a mark reaches into it. → how many marks there are, each with its gap.
fn list_law<const N: usize>() -> usize {
    let marks = any_marks::<N>();
    list_of(&marks)
}

/// The law of [`list_law`] for `marks`.
fn list_of<const N: usize>(marks: &[Stretch; N]) -> usize {
    // Twice the least gap, for the rounding of a place: far out, a gap that is just wide enough by a sum is not by a difference, and the marks beside it count as one.
    let wide = |from: f64, to: f64| to - from > 2.0 * NEAR;
    let clear = wide(marks[N - 1].1, marks[0].0 + 1.0) && marks.windows(2).all(|pair| wide(pair[0].1, pair[1].0));
    let mut count = 0;
    for [mark, gap] in marks_and_gaps(marks) {
        assert!(mark.is_finite() && mark >= 0.0 && gap.is_finite() && gap > 0.0);
        count += 1;
    }
    assert!(count <= N && (!clear || count == N));
    count
}

#[kani::proof]
#[kani::unwind(4)]
fn one_mark_is_a_mark_and_a_gap_or_no_dash() {
    let count = list_law::<1>();
    kani::cover!(count == 1, "a dash");
    kani::cover!(count == 0, "a line without a gap");
}

#[kani::proof]
#[kani::unwind(6)]
fn two_marks_are_an_even_count_of_lengths_and_none_is_below_0() {
    let count = list_law::<2>();
    kani::cover!(count == 2, "two marks and two gaps");
    kani::cover!(count == 1, "a mark that goes on in the next tile");
    kani::cover!(count == 0, "a line without a gap");
}

#[kani::proof]
#[kani::unwind(8)]
fn three_marks_are_an_even_count_of_lengths_and_none_is_below_0() {
    // At any 32nds of a tile, to four tiles either way, for any numbers take minutes.
    let at = || f64::from(kani::any::<i8>()) / 32.0;
    let marks: [Stretch; 3] = [(at(), at()), (at(), at()), (at(), at())];
    // As `within_a_tile` gives them.
    kani::assume(marks.iter().all(|mark| mark.0 <= mark.1) && marks.windows(2).all(|pair| pair[0].1 < pair[1].0));
    kani::assume(marks[2].0 < marks[0].0 + 1.0);
    let count = list_of(&marks);
    kani::cover!(count == 3, "three marks and three gaps");
    kani::cover!(count == 2, "a mark that goes on in the next tile");
    kani::cover!(count == 1, "a last mark that reaches the second of the next tile");
}

/// `marks_and_gaps` of two marks at any quarters of a tile, the last up to two tiles long: the lengths are together one tile, and the marks as long as what the marks of all copies cover of one, counted
/// quarter by quarter. There is none exactly where they cover all of it.
#[kani::proof]
#[kani::unwind(10)]
fn the_marks_of_a_repeat_are_as_long_as_what_the_marks_of_all_copies_cover() {
    let at = |n: u8| f64::from(n) / f64::from(PARTS);
    let [(a, b), (c, d)]: [(u8, u8); 2] = kani::any();
    // As `within_a_tile` gives them. The first begins at 0: a pattern is the same wherever its line begins.
    kani::assume(a == 0 && b < c && c < PARTS && c <= d && d <= c + 2 * PARTS);
    let (mut count, mut long, mut whole) = (0, 0.0, 0.0);
    for [mark, gap] in marks_and_gaps(&[(at(a), at(b)), (at(c), at(d))]) {
        count += 1;
        long += mark;
        whole += mark + gap;
    }
    // The quarter that begins at `part` lies under the first mark, or under the last one, its own or that of one of the two copies before.
    let is_under = |part: u8| part < b || (0..3).any(|copy| c <= part + copy * PARTS && part + copy * PARTS < d);
    let covered = (0..PARTS).filter(|part| is_under(*part)).count();
    assert!((count == 0) == (covered == usize::from(PARTS)));
    if count > 0 {
        assert!(whole == 1.0);
        assert!(long == covered as f64 / f64::from(PARTS));
    }
    kani::cover!((count > 0) & (d > PARTS + b), "a last mark that goes over the first of the next tile");
    kani::cover!((count == 2) & (d < PARTS), "marks within the tile");
    kani::cover!((count == 0) & (b < PARTS), "a line without a gap");
}

/// `joined` of two stretches at any 64ths of a tile, in either order: what comes out stands from left to right and apart, holds both and ends where the farther one does.
#[kani::proof]
#[kani::unwind(6)]
fn stretches_that_meet_are_made_one_and_stand_from_left_to_right() {
    let at = |n: u8| f64::from(n & 63) / 64.0;
    let any = || {
        let (a, b) = (at(kani::any()), at(kani::any()));
        // `level` gives each from left to right, and `filled` gives a dot and the sides of a box.
        kani::assume(a <= b);
        (a, b)
    };
    let (one, other): (Stretch, Stretch) = (any(), any());
    let out = joined(vec![one, other]);
    let apart = one.1 < other.0 || other.1 < one.0;
    assert!(out.len() == if apart { 2 } else { 1 });
    assert!(out[0].0 == one.0.min(other.0));
    assert!(out[out.len() - 1].1 == one.1.max(other.1));
    if apart {
        let gap = gaps(&out).next();
        assert!(gap == Some((one.1.min(other.1), one.0.max(other.0))));
    }
    kani::cover!(apart & (other.0 < one.0), "two stretches in the wrong order");
    kani::cover!(!apart & (one.0 < other.0) & (other.1 < one.1), "one within the other");
}
