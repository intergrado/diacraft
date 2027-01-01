//! Kani proofs of the count of the bytes that the copies of repeated rows and cells and the markup of words take.

use super::*;

/// [`Room::count`] from **every** count so far and for every number of bytes: it says yes just while the sum is within the most, and once it has said no it never says yes again. (With a most of 2^64 - 1 every sum is
/// within it: that stands for no limit.)
#[kani::proof]
fn what_the_copies_take_never_passes_the_most() {
    let (made, most): (u64, u64) = kani::any();
    let (bytes, more): (usize, usize) = kani::any();
    let mut room = Room { made, most };
    let sum = u128::from(made) + bytes as u128;
    let is_within = room.count(bytes);
    assert!(is_within == ((sum <= u128::from(most)) | (most == u64::MAX)));
    assert!(!is_within | (most == u64::MAX) | (u128::from(room.made) == sum));
    let stays = room.count(more);
    assert!(is_within | !stays);
    kani::cover!(is_within & (sum == u128::from(most)), "the last byte there is room for");
    kani::cover!(!is_within, "one byte too many");
}

/// [`Room::left`] against [`Room::count`], from **every** count so far: more bytes than are left are refused, all others are taken, and nothing that is counted later makes more room. A writer of markup that
/// stops has built more than was left when it started, so what it cut is refused. (With a most of 2^64 - 1 nothing is refused: a writer then stops past every length that memory holds.)
#[kani::proof]
fn a_text_longer_than_the_room_left_is_refused() {
    let (made, most): (u64, u64) = kani::any();
    let (bytes, others): (usize, usize) = kani::any();
    let mut room = Room { made, most };
    let left = room.left();
    let stays = room.count(others);
    assert!(room.left() <= left);
    let is_taken = room.count(bytes);
    assert!(!is_taken | (bytes <= left) | (most == u64::MAX));
    let mut alone = Room { made, most };
    assert!(alone.count(bytes) | (bytes > left) | (made > most));
    kani::cover!(is_taken & (bytes == left) & (left > 0), "all that was left");
    kani::cover!(stays & !is_taken & (bytes <= left), "what was left when the writer started, and is no longer");
    kani::cover!(!is_taken & (bytes > left) & (left > 0), "a text that was cut");
}
