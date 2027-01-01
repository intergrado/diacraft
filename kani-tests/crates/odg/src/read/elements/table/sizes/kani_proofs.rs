//! Kani proofs of the sizes of a table's rows: no row ends under what its words need, a table that is laid out again stays as it is, what a cell over several rows can lack, and what
//! holds of a table with a new size.
//!
//! The loop of R7 ends after as many passes as there are tracks and one, since each pass but the last takes a track out for good: [`lay`] unwinds here to one pass more, and Kani shows that it never asks for it.
//! So the 100 passes are enough for 99 rows. In a longer table a row can end under its need, as in LibreOffice, which has the same limit.
//!
//! A new size ([`lay_resized`]) is proved in two steps: what one pass of [`shared`] does ([`is_a_pass`]), and what the loop leaves after any such passes. When no cell goes over several rows, it ends as that of [`lay`] does.
//! With such a cell the 100 passes can run out, so those proofs take any sizes that a pass can leave.
//!
//! The width of a table with a new size ([`frame_that_fits`]) is proved for any answers to the question which widths fit. That the columns have their least widths in a width that fits is a test.
//!
//! **Not proved here:** the division in [`portion`] (128 bits: the proofs take any numbers that the shares can be), how high a table with cells over several rows gets, and tables of more rows. The property tests of
//! this module hold them.

use std::sync::atomic::{AtomicI64, Ordering::Relaxed};

use super::*;

macro_rules! merged_cell {
    ($name:ident, $row:expr, $rows:expr) => {
        #[kani::proof]
        #[kani::unwind(6)] // one more than the cells
        fn $name() {
            a_merged_cell($row, $rows);
        }
    };
}

macro_rules! new_size {
    ($name:ident, $row:expr, $rows:expr) => {
        #[kani::proof]
        #[kani::stub(shared, any_last_pass)]
        #[kani::unwind(6)] // one more than the cells
        fn $name() {
            a_new_size($row, $rows);
        }
    };
}

/// The tracks under proof: a first, a last and one between.
const TRACKS: usize = 3;

/// What [`portion_of_one_pass`] has been asked and has given: its calls, their parts and their shares.
static PASS: [AtomicI64; 3] = [const { AtomicI64::new(0) }; 3];

/// What the looks of [`frame_that_fits`] were at: what the last one had to share, whether it could not, what the last one that fitted had to share, the number of looks, and what the first had to share and whether it
/// fitted.
static LOOKS: [AtomicI64; 6] = [const { AtomicI64::new(0) }; 6];

/// The passes that [`any_shrinking_pass`] has made, the frame, and the sizes at which the first of them began.
static SHRINKING: [AtomicI64; 5] = [const { AtomicI64::new(0) }; 5];

/// Sizes of any tracks, up to 40 km.
fn any_sizes() -> [i64; TRACKS] {
    let sizes: [u32; TRACKS] = kani::any();
    sizes.map(i64::from)
}

/// The size of each track before the frame is looked at (step 1).
fn first_sizes(stated: &[i64; TRACKS], least: &[i64; TRACKS]) -> [i64; TRACKS] {
    [stated[0].max(least[0]), stated[1].max(least[1]), stated[2].max(least[2])]
}

/// Any part of the amount in place of the true one: the proof asks no more of a share.
#[expect(dead_code, reason = "the stub's stand-in for `portion`: only `kani::stub` names it")]
fn any_portion(amount: i64, part: i64, whole: i64) -> i64 {
    assert!((part >= 0) & (part <= whole) & (whole > 0));
    let share = kani::any();
    kani::assume((share >= amount.min(0)) & (share <= amount.max(0))); // a share is a part of the amount, as a property test holds
    share
}

/// Any shares of one pass over the tracks: together they are no more than the amount.
#[expect(dead_code, reason = "the stub's stand-in for `portion`: only `kani::stub` names it")]
fn portion_of_one_pass(amount: i64, part: i64, whole: i64) -> i64 {
    let [calls, parts, given] = &PASS;
    assert!(calls.fetch_add(1, Relaxed) < 2); // the last track takes the rest, and there is no second pass
    assert!((amount >= 0) & (part >= 0) & (parts.fetch_add(part, Relaxed) + part <= whole));
    let share = kani::any();
    kani::assume((share >= 0) & (share <= amount - given.load(Relaxed))); // the shares of the parts of one whole are no more than the amount, as a property test holds
    given.fetch_add(share, Relaxed);
    share
}

/// [`lay`] for three tracks of **every** size in a frame that is no larger than they are, and with **any** way to share: no track is under its least size, and laid out again with the frame around them they stay.
#[kani::proof]
#[kani::stub(portion, any_portion)]
#[kani::unwind(6)] // one pass for each track, the last one and the end of the loop
fn tracks_that_shrink_keep_their_least_sizes_and_stay_when_laid_again() {
    let (stated, least) = (any_sizes(), any_sizes());
    let first = first_sizes(&stated, &least);
    let frame = i64::from(kani::any::<u32>());
    kani::assume(frame <= first[0] + first[1] + first[2]); // the other tables are those of the next proof
    let laid = lay(&stated, &least, Some(frame));
    assert!((laid[0] >= least[0]) & (laid[1] >= least[1]) & (laid[2] >= least[2]));
    let whole = laid[0] + laid[1] + laid[2];
    let again = lay(&laid, &least, Some(whole));
    assert!((again[0] == laid[0]) & (again[1] == laid[1]) & (again[2] == laid[2]));
    kani::cover!(frame == first[0] + first[1] + first[2], "a frame of just their size");
    kani::cover!(
        (laid[0] == least[0]) & (laid[1] == least[1]) & (laid[2] > least[2]) & (first[0] > least[0]) & (first[1] > least[1]),
        "two tracks go down to their least sizes"
    );
    kani::cover!((first[0] > laid[0]) & (first[1] > laid[1]) & (first[2] > laid[2]), "all tracks shrink");
}

/// [`lay`] for three tracks of **every** size in every larger frame, and with **any** way to share: they fill it to the point, none is smaller than before, and laid out again they stay.
#[kani::proof]
#[kani::stub(portion, portion_of_one_pass)]
#[kani::unwind(6)]
fn tracks_in_a_larger_frame_fill_it() {
    let (stated, least) = (any_sizes(), any_sizes());
    let first = first_sizes(&stated, &least);
    let frame = i64::from(kani::any::<u32>());
    let whole = first[0] + first[1] + first[2];
    kani::assume((whole > 0) & (whole <= frame)); // tracks with no size at all have no share to take, and a smaller frame is that of the proof before
    let laid = lay(&stated, &least, Some(frame));
    assert!(laid[0] + laid[1] + laid[2] == frame);
    assert!((laid[0] >= first[0]) & (laid[1] >= first[1]) & (laid[2] >= first[2]));
    let again = lay(&laid, &least, Some(frame));
    assert!((again[0] == laid[0]) & (again[1] == laid[1]) & (again[2] == laid[2]));
    kani::cover!((laid[0] > first[0]) & (laid[1] > first[1]) & (laid[2] > first[2]), "all tracks grow");
    kani::cover!((laid[0] == first[0]) & (laid[1] == first[1]) & (laid[2] > first[2]), "what cutting leaves goes to the last track");
}

/// What the cells of three rows ask, one cell in each row and one over `rows` rows from `row` on, and **any** heights of the rows that give them what they ask: each cell of one row has what it needs, and the other
/// lacks no more than the rows before its last one shrank by.
fn a_merged_cell(row: usize, rows: usize) {
    let (stated, needs) = (any_sizes(), any_sizes());
    let need = i64::from(kani::any::<u32>());
    let one = |at: usize| CellWidth { column: at, columns: 1, least: needs[at] };
    let mut cells = [CellWidth { column: row, columns: rows, least: need }, one(0), one(1), one(2)];
    let asked = least_widths(&stated, &mut cells, false);
    let laid = any_sizes();
    kani::assume((laid[0] >= asked[0]) & (laid[1] >= asked[1]) & (laid[2] >= asked[2])); // what the two proofs of `lay` say
    let last = row + rows - 1;
    let (mut were, mut are) = (0, 0); // the rows before the last, before and after the frame is looked at
    for at in 0..TRACKS {
        assert!(laid[at] >= needs[at]);
        if (at >= row) & (at < last) {
            were += stated[at].max(asked[at]);
            are += laid[at];
        }
    }
    let lacks = need - are - laid[last];
    assert!(lacks <= were - are);
    kani::cover!(lacks > 0, "a cell lower than its words");
    kani::cover!((lacks <= 0) & (were > are), "a cell with room though a row shrank");
}

merged_cell!(a_cell_over_the_first_two_rows_lacks_what_the_first_shrank_by, 0, 2);
merged_cell!(a_cell_over_the_last_two_rows_lacks_what_the_one_before_shrank_by, 1, 2);
merged_cell!(a_cell_over_three_rows_lacks_what_the_two_before_shrank_by, 0, 3);

/// Any shares of the parts of one whole, of either sign: together they are no more than the amount, all of them lose less than one each by cutting, and the parts of a whole that is shared by itself stay.
#[expect(dead_code, reason = "the stub's stand-in for `portion`: only `kani::stub` names it")]
fn portion_of_parts(amount: i64, part: i64, whole: i64) -> i64 {
    let [calls, parts, given] = &PASS;
    if whole == 0 {
        return 0;
    }
    if amount == whole {
        return part;
    }
    let (count, had) = (calls.fetch_add(1, Relaxed) + 1, given.load(Relaxed));
    let seen = parts.fetch_add(part, Relaxed) + part;
    assert!((part >= 0) & (seen <= whole)); // the parts of one whole
    let share: i64 = kani::any();
    kani::assume((share >= (amount - had).min(0)) & (share <= (amount - had).max(0))); // as a property test holds, and so the next
    kani::assume((seen < whole) | ((amount - had - share).abs() < count));
    given.fetch_add(share, Relaxed);
    share
}

/// A new whole for [`portion_of_parts`].
fn new_whole() {
    for number in &PASS {
        number.store(0, Relaxed);
    }
}

/// What one pass does to the tracks `was` in a frame of `frame`: only the tracks that take part change, towards it. They fill it when the last track is one of them, and else are above it by less than one hundredth
/// each.
fn is_a_pass(was: &[i64; TRACKS], now: &[i64; TRACKS], least: &[i64], frame: i64) -> bool {
    let grows = frame > was[0] + was[1] + was[2];
    let (mut right, mut parts) = (true, 0);
    for at in 0..TRACKS {
        let takes = grows | (was[at] > least[at]);
        right &= if !takes {
            now[at] == was[at]
        } else if grows {
            now[at] >= was[at]
        } else {
            now[at] <= was[at]
        };
        parts += i64::from(takes);
    }
    let whole = now[0] + now[1] + now[2];
    right & if grows | (was[2] > least[2]) { whole == frame } else { (whole >= frame) & (whole - frame < parts) }
}

/// Whether [`shared`] has anything to share and a track to share it by.
fn can_share(size: &[i64], least: &[i64], extra: i64) -> bool {
    if extra > 0 {
        (size[0] > 0) | (size[1] > 0) | (size[2] > 0)
    } else {
        (extra < 0) & ((size[0] > least[0]) | (size[1] > least[1]) | (size[2] > least[2]))
    }
}

/// Any pass that makes tracks smaller in place of [`shared`], as the proof of it says. The next pass begins as this one did, from sizes of which none is below its least and which fill the frame, but nearer to the end:
/// no track is larger, and one more is at its least size. So what holds at the end of one pass from **any** such sizes holds at the end of the loop, and three tracks need four passes at most.
#[expect(dead_code, reason = "the stub's stand-in for `shared`: only `kani::stub` names it")]
fn any_shrinking_pass(size: &mut [i64], least: &[i64], extra: i64) -> bool {
    let [calls, frame, first, second, third] = &SHRINKING;
    let now = [size[0], size[1], size[2]];
    let at_least = |size: &[i64; TRACKS]| u8::from(size[0] == least[0]) + u8::from(size[1] == least[1]) + u8::from(size[2] == least[2]);
    let whole = now[0] + now[1] + now[2];
    assert!((extra == frame.load(Relaxed) - whole) & (whole >= frame.load(Relaxed)));
    assert!((now[0] >= least[0]) & (now[1] >= least[1]) & (now[2] >= least[2]));
    if calls.fetch_add(1, Relaxed) == 1 {
        let was = [first.load(Relaxed), second.load(Relaxed), third.load(Relaxed)];
        assert!((now[0] <= was[0]) & (now[1] <= was[1]) & (now[2] <= was[2]) & (at_least(&now) > at_least(&was)));
        kani::cover!(true, "another pass");
        kani::assume(false); // a pass like the first
    }
    first.store(now[0], Relaxed);
    second.store(now[1], Relaxed);
    third.store(now[2], Relaxed);
    if !can_share(size, least, extra) {
        return false;
    }
    let then: [i64; TRACKS] = kani::any();
    kani::assume(then.iter().all(|size| size.unsigned_abs() < 1 << 40)); // 11,000 km: so the sums stay in range
    kani::assume(is_a_pass(&now, &then, least, frame.load(Relaxed))); // what `one_pass_shrinks_the_tracks_to_the_frame_but_for_the_cut_hundredths` says
    size.copy_from_slice(&then);
    true
}

/// Any sizes that the last pass can leave, in place of [`shared`]: they add up to the frame at least. The passes before it need no look, since this one leaves any such sizes whatever they were.
#[expect(dead_code, reason = "the stub's stand-in for `shared`: only `kani::stub` names it")]
fn any_last_pass(size: &mut [i64], least: &[i64], extra: i64) -> bool {
    if can_share(size, least, extra) {
        let frame = size[0] + size[1] + size[2] + extra;
        let now: [i64; TRACKS] = kani::any();
        kani::assume(now.iter().all(|size| size.unsigned_abs() < 1 << 40)); // 11,000 km: so the sums stay in range
        kani::assume(now[0] + now[1] + now[2] >= frame); // a pass gives all of `extra`, or takes no more than it
        size.copy_from_slice(&now);
    }
    false
}

/// One pass over three tracks of **every** size in the frame `frame`, with **any** way to cut the shares: whether anything was shared, and the sizes after it.
fn one_pass(was: [i64; TRACKS], least: [i64; TRACKS], frame: i64) -> (bool, [i64; TRACKS]) {
    let extra = frame - (was[0] + was[1] + was[2]);
    let mut now = was;
    let any = shared(&mut now, &least, extra);
    assert!(any == can_share(&was, &least, extra));
    assert!(if any { is_a_pass(&was, &now, &least, frame) } else { (now[0] == was[0]) & (now[1] == was[1]) & (now[2] == was[2]) });
    let whole = now[0] + now[1] + now[2];
    kani::cover!(any & (whole == frame), "the tracks fill the frame");
    kani::cover!(!any, "nothing is shared");
    (any, now)
}

/// One pass in **every** frame that is no larger than the tracks: they shrink to it but for the cut hundredths.
#[kani::proof]
#[kani::stub(portion, portion_of_parts)]
#[kani::unwind(4)] // one more than the tracks
fn one_pass_shrinks_the_tracks_to_the_frame_but_for_the_cut_hundredths() {
    let (was, least) = (any_sizes(), any_sizes());
    let frame: i64 = kani::any();
    kani::assume((frame <= was[0] + was[1] + was[2]) & (frame > -(1 << 40))); // 11,000 km: so the sums stay in range
    let (any, now) = one_pass(was, least, frame);
    kani::cover!(any & (now[0] + now[1] + now[2] == frame + 1), "a hundredth is lost by cutting");
    kani::cover!(any & (now[1] < 0), "a track shrinks by more than it has");
    kani::cover!(!any & (was[0] + was[1] + was[2] > frame), "all tracks are at their least size");
}

/// One pass in **every** larger frame: the tracks grow to it.
#[kani::proof]
#[kani::stub(portion, portion_of_parts)]
#[kani::unwind(4)]
fn one_pass_grows_the_tracks_to_the_frame() {
    let (was, least) = (any_sizes(), any_sizes());
    let frame: i64 = kani::any();
    kani::assume((frame > was[0] + was[1] + was[2]) & (frame < 1 << 40));
    one_pass(was, least, frame);
}

/// [`lay_resized`] for three rows of **every** height with a cell in each, in **every** frame that is no larger than they are and with **any** way to share: each row has what its words need, and none grows. The rows add up
/// to the frame, or to a hundredth more, or each has just what its words need; so a table is higher than asked only for its words.
#[kani::proof]
#[kani::stub(shared, any_shrinking_pass)]
#[kani::unwind(6)]
fn rows_with_a_smaller_size_shrink_as_far_as_their_words_leave_room() {
    let (stated, needs) = (any_sizes(), any_sizes());
    let mut cells = [0, 1, 2].map(|at| CellWidth { column: at, columns: 1, least: needs[at] });
    let first = first_sizes(&stated, &needs);
    let frame = i64::from(kani::any::<u32>());
    kani::assume(frame <= first[0] + first[1] + first[2]); // a larger one is that of the next proof
    SHRINKING[1].store(frame, Relaxed);
    let laid = lay_resized(&stated, &mut cells, frame);
    assert!((laid[0] >= needs[0]) & (laid[1] >= needs[1]) & (laid[2] >= needs[2]));
    assert!((laid[0] <= first[0]) & (laid[1] <= first[1]) & (laid[2] <= first[2]));
    let whole = laid[0] + laid[1] + laid[2];
    let least = (laid[0] == needs[0]) & (laid[1] == needs[1]) & (laid[2] == needs[2]);
    assert!((whole >= frame) & ((whole <= frame + 1) | least));
    kani::cover!(
        (whole == frame) & (laid[0] == needs[0]) & (laid[1] == needs[1]) & (first[0] > needs[0]) & (first[1] > needs[1]) & (laid[2] < first[2]),
        "one row gives what the others cannot"
    );
    kani::cover!((whole == frame + 1) & !least, "a hundredth more than the frame");
    kani::cover!((whole > frame + 1) & (laid[0] > 0), "a table as low as its words allow");
}

/// [`lay_resized`] for three rows of **every** height with a cell in each, in **every** larger frame and with **any** way to share: they fill it to the point, and none shrinks.
#[kani::proof]
#[kani::stub(portion, portion_of_one_pass)]
#[kani::unwind(6)]
fn rows_with_a_larger_size_fill_it() {
    let (stated, needs) = (any_sizes(), any_sizes());
    let mut cells = [0, 1, 2].map(|at| CellWidth { column: at, columns: 1, least: needs[at] });
    let first = first_sizes(&stated, &needs);
    let frame = i64::from(kani::any::<u32>());
    let whole = first[0] + first[1] + first[2];
    kani::assume((whole > 0) & (whole <= frame)); // rows with no height at all have no share to take, and a smaller frame is that of the proof before
    let laid = lay_resized(&stated, &mut cells, frame);
    assert!(laid[0] + laid[1] + laid[2] == frame);
    assert!((laid[0] >= first[0]) & (laid[1] >= first[1]) & (laid[2] >= first[2]));
    kani::cover!((laid[0] > first[0]) & (laid[1] > first[1]) & (laid[2] > first[2]), "all rows grow");
}

/// [`lay_resized`] for three rows with one cell in each and one over `rows` rows from `row` on, in **every** frame and after **any** passes: each cell has the height that its words need, and the rows fill the frame.
fn a_new_size(row: usize, rows: usize) {
    let (stated, needs) = (any_sizes(), any_sizes());
    let need = i64::from(kani::any::<u32>());
    let one = |at: usize| CellWidth { column: at, columns: 1, least: needs[at] };
    let mut cells = [CellWidth { column: row, columns: rows, least: need }, one(0), one(1), one(2)];
    let frame = i64::from(kani::any::<u32>());
    let laid = lay_resized(&stated, &mut cells, frame);
    let (mut whole, mut over) = (0, 0);
    for at in 0..TRACKS {
        assert!(laid[at] >= needs[at]);
        whole += laid[at];
        over += if (at >= row) & (at < row + rows) { laid[at] } else { 0 };
    }
    assert!(over >= need);
    assert!((whole >= frame) | (whole == 0));
    kani::cover!((over == need) & (whole > frame) & (laid[row] > needs[row]), "the words of the cell over several rows make the table higher");
    kani::cover!((whole == frame) & (over > need) & (need > 0), "the rows add up to the frame");
}

new_size!(a_new_size_leaves_a_cell_over_the_first_two_rows_its_height, 0, 2);
new_size!(a_new_size_leaves_a_cell_over_the_last_two_rows_its_height, 1, 2);
new_size!(a_new_size_leaves_a_cell_over_three_rows_its_height, 0, 3);

/// [`Joined`] for three rows of **every** height, of which the second and the third begin a cell or not: the joined rows add up to the rows, **any** heights of them are shared back whole, and their own heights give the
/// rows back as they were.
#[kani::proof]
#[kani::stub(portion, portion_of_parts)]
#[kani::unwind(5)] // one more than the ways to begin cells
fn rows_joined_and_shared_back_keep_their_sum() {
    for (second, third) in [(false, false), (false, true), (true, false), (true, true)] {
        let stated = any_sizes();
        let at = |column: usize| CellWidth { column, columns: 1, least: 0 };
        let cells = [at(0), at(if second { 1 } else { 0 }), at(if third { 2 } else { 0 })];
        let joined = Joined::of(&stated, &cells);
        let groups = 1 + usize::from(second) + usize::from(third);
        assert!(joined.sizes.len() == groups);
        let given = any_sizes();
        let (mut were, mut whole) = (0, 0);
        for group in 0..groups {
            were += joined.sizes[group];
            whole += given[group];
        }
        assert!(were == stated[0] + stated[1] + stated[2]);
        new_whole();
        let back = joined.back(&stated, &given[..groups]);
        assert!(back[0] + back[1] + back[2] == whole);
        assert!((back[0] >= 0) & (back[1] >= 0) & (back[2] >= 0));
        new_whole();
        let same = joined.back(&stated, &joined.sizes);
        assert!((same[0] == stated[0]) & (same[1] == stated[1]) & (same[2] == stated[2]));
        kani::cover!((back[0] > stated[0]) & (back[1] < stated[1]), "one row grows and one shrinks");
    }
}

/// Any first pass in place of [`shared`] for the proof of [`frame_that_fits`]: it notes what was to be shared, and leaves the sizes to [`any_answer`].
#[expect(dead_code, reason = "the stub's stand-in for `shared`: only `kani::stub` names it")]
fn any_first_pass(size: &mut [i64], least: &[i64], extra: i64) -> bool {
    let shares = can_share(size, least, extra);
    LOOKS[0].store(extra, Relaxed);
    LOOKS[1].store(i64::from(!shares), Relaxed);
    shares
}

/// Any answer in place of [`holds`] for the proof of [`frame_that_fits`], but *yes* where nothing was to be shared or the tracks grew. It notes the last frame with a *yes*, and what the first look was at and said.
#[expect(dead_code, reason = "the stub's stand-in for `holds`: only `kani::stub` names it")]
fn any_answer(_size: &[i64], _least: &[i64]) -> bool {
    let [extra, refused, fits, looks, first, said] = &LOOKS;
    let (extra, refused) = (extra.swap(0, Relaxed), refused.swap(0, Relaxed));
    let yes: bool = kani::any();
    kani::assume(yes | (extra < 0)); // the sizes began at the least ones, and a pass that gives makes none smaller
    if yes {
        fits.store(if refused == 1 { i64::MAX } else { extra }, Relaxed);
    }
    if looks.fetch_add(1, Relaxed) == 0 {
        first.store(extra, Relaxed);
        said.store(i64::from(yes), Relaxed);
    }
    yes
}

/// [`frame_that_fits`] for three columns of up to 63 hundredths in every frame asked for from -256 to 255, whichever frames fit. A frame below nothing counts as one of nothing. The frame is the one asked for when that fits, never below it and not above the larger of it and the columns.
/// It is one that was looked at and fits, or that of the columns as they are. So it stands on no order among the frames, and the numbers are small only for the search by halves.
#[kani::proof]
#[kani::stub(shared, any_first_pass)]
#[kani::stub(holds, any_answer)]
#[kani::unwind(10)] // 189 hundredths are halved eight times at most
fn a_table_gets_a_width_that_its_columns_take() {
    let any_small = || i64::from(kani::any::<u8>() >> 2);
    let (stated, needs) = ([any_small(), any_small(), any_small()], [any_small(), any_small(), any_small()]);
    let wanted = i64::from(kani::any::<i16>() >> 7);
    let asked = wanted.max(0);
    let cells = [0, 1, 2].map(|at| CellWidth { column: at, columns: 1, least: needs[at] });
    let first = first_sizes(&stated, &needs);
    let whole = first[0] + first[1] + first[2];
    LOOKS[2].store(i64::MAX, Relaxed); // no width has fitted yet
    let frame = frame_that_fits(&stated, &cells, wanted);
    let [_, _, fits, looks, look, said] = LOOKS.each_ref().map(|number| number.load(Relaxed));
    assert!((frame >= asked) & (frame <= asked.max(whole)));
    assert!((frame - whole == fits) | (frame == whole) | (whole == 0)); // columns without any width have no share to take
    assert!((looks == 0) | (look != asked - whole) | (said == 0) | (frame == asked));
    assert!((look == asked - whole) | (looks == 0) | !can_share(&first, &needs, asked - whole));
    kani::cover!((frame == asked) & (asked < whole), "the width asked for fits");
    kani::cover!((wanted < 0) & (frame > 0), "a width below nothing is asked for");
    kani::cover!((frame > asked) & (frame < whole), "a width between the two");
    kani::cover!((frame > asked) & (frame == whole), "no width below the columns fits");
}
