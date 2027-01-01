//! Kani proof of the room that the pictures of a paste may take: the sum of their bytes, which `Pictures::take` keeps.
//!
//! **Not proved here:** which pictures are the same and the names of their parts. They stand in hash maps, and the module's tests hold them.

use super::{MAX_DRAWING_MEDIA_BYTES, with_one_more};

/// `with_one_more` for a drawing that holds **any** number of bytes, more than the limit among them (a file may hold so many), and three pictures of any length, one after another as a paste
/// brings them: a picture is taken exactly when the true sum is within the limit, the sum is then that true sum, and so what the drawing holds after the paste is what it held before or within
/// the limit. No sum goes round at the largest number. Three pictures put a sum over the limit from below it, on it and past it; each later one begins as one of these does.
#[kani::proof]
#[kani::unwind(4)]
fn the_pictures_of_a_paste_never_pass_what_a_drawing_may_hold_and_their_sum_never_goes_round() {
    let before: u64 = kani::any();
    let mut held = before;
    let (mut taken, mut refused, mut went_past) = (0_u8, 0_u8, false);
    for _ in 0..3 {
        let more: usize = kani::any();
        let sum = u128::from(held) + more as u128;
        match with_one_more(held, more) {
            Some(total) => {
                assert!(u128::from(total) == sum && total <= MAX_DRAWING_MEDIA_BYTES);
                held = total;
                taken += 1;
            }
            None => {
                assert!(sum > u128::from(MAX_DRAWING_MEDIA_BYTES));
                went_past |= sum > u128::from(u64::MAX);
                refused += 1;
            }
        }
    }
    assert!(held == before || held <= MAX_DRAWING_MEDIA_BYTES);
    kani::cover!((taken == 3) & (held == MAX_DRAWING_MEDIA_BYTES), "three pictures that fill the room to the last byte");
    kani::cover!((refused > 0) & (taken > 0), "a picture refused and another taken");
    kani::cover!(went_past, "a sum past the largest number");
    kani::cover!((before > MAX_DRAWING_MEDIA_BYTES) & (refused == 3), "a drawing that holds more than it may already");
}
