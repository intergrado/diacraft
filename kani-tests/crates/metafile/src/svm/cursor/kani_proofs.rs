//! Kani proofs of the reads of a StarView metafile's bytes ([`Cursor`]), for every byte and every length of up to [`MOST`].

use super::*;

/// The bytes under proof: a block's head of six, and four that it may hold. A read looks at no byte that is further on.
const MOST: usize = 10;

/// Any bytes of any length up to the most.
fn any_bytes(all: &[u8; MOST]) -> &[u8] {
    &all[..kani::any_where(|len: &usize| *len <= MOST)]
}

/// [`Cursor::block`] for **every** length that a block claims: it is given just where the bytes hold it, it holds as many as it says, and the reader stands after it. Else nothing is taken.
#[kani::proof]
fn a_block_is_read_just_where_the_bytes_left_hold_it() {
    let all: [u8; MOST] = kani::any();
    let bytes = any_bytes(&all);
    let claimed = u32::from_le_bytes([all[2], all[3], all[4], all[5]]) as usize;
    let mut cursor = Cursor::new(bytes);
    let block = cursor.block();
    assert!(block.is_some() == ((bytes.len() >= 6) && (claimed <= bytes.len() - 6)));
    if let Some((version, body)) = &block {
        assert!((body.left() == claimed) & (cursor.left() == bytes.len() - 6 - claimed));
        assert!(*version == u16::from_le_bytes([all[0], all[1]]).max(1));
        // The body begins right after the head.
        assert!(body.rest().first().is_none_or(|first| *first == all[6]));
    } else {
        assert!(cursor.left() == bytes.len());
    }
    kani::cover!(block.is_some() & (claimed == 4), "a block with a body");
    kani::cover!(block.is_some() & (claimed == 0), "an empty block");
    kani::cover!(block.is_none() & (bytes.len() == MOST), "a block that goes past the bytes");
}

/// [`Cursor::take`] and [`Cursor::counted`] for **every** number: what is taken is what was asked, and a count stands just where the bytes left hold its things.
#[kani::proof]
fn a_read_takes_what_it_asks_or_nothing() {
    let all: [u8; MOST] = kani::any();
    let bytes = any_bytes(&all);
    let mut cursor = Cursor::new(bytes);
    let n: usize = kani::any();
    assert!(cursor.counted(n, 4) == if n <= bytes.len() / 4 { Some(n) } else { None });
    let taken = cursor.take(n).map(<[u8]>::len);
    assert!(taken == if n <= bytes.len() { Some(n) } else { None });
    assert!(cursor.left() == bytes.len() - taken.unwrap_or(0));
    kani::cover!((taken == Some(MOST)) & (cursor.left() == 0), "all the bytes");
    kani::cover!(taken.is_none() & (n == usize::MAX), "more than there can be");
}
