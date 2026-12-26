//! The places in a TIFF: each is what it says or the file is refused, and a value that is too long for its entry stands where the entry says.

use super::{Field, HEADER, directory, place};

/// Three fields of any bytes. The lengths are those a value has round the four bytes of an entry, the third behind one of an odd length, so that a place moves by the byte that fills it up.
macro_rules! fields_of {
    ($($name:ident: $first:literal, $second:literal, $third:literal;)*) => {$(
        #[kani::proof]
        #[kani::unwind(10)]
        fn $name() {
            let (first, second, third): ([u8; $first], [u8; $second], [u8; $third]) = (kani::any(), kani::any(), kani::any());
            let values: [&[u8]; 3] = [&first, &second, &third];
            let fields = [
                Field { tag: 1, kind: 1, count: $first, bytes: first.to_vec() },
                Field { tag: 2, kind: 1, count: $second, bytes: second.to_vec() },
                Field { tag: 3, kind: 1, count: $third, bytes: third.to_vec() },
            ];
            // Where the values begin, as the writer of the head counts it: the entries' number, three entries and no next directory.
            let values_at = HEADER + 2 + 12 * fields.len() + 4;
            let mut out = Vec::with_capacity(80);
            assert!(directory(&mut out, &fields, values_at).is_ok());
            assert!(number(&out, 4) == HEADER);
            let mut free = values_at;
            for (n, value) in values.iter().enumerate() {
                let entry = HEADER + 2 + 12 * n;
                assert!(number(&out, entry + 4) == value.len());
                let at = if value.len() <= 4 { entry + 8 } else { number(&out, entry + 8) };
                if value.len() > 4 {
                    // Behind the entries and the values before it, on a word boundary.
                    assert!(at == free && at % 2 == 0);
                    free = (at + value.len()).next_multiple_of(2);
                }
                for (m, byte) in value.iter().enumerate() {
                    assert!(out[at + m] == *byte);
                }
            }
            assert!(out.len() == free);
        }
    )*};
}

fields_of! {
    a_value_of_five_bytes_stands_where_its_entry_says: 4, 5, 8;
    two_long_values_stand_one_behind_the_other: 5, 7, 6;
    short_values_stand_in_their_entries: 1, 4, 2;
}

/// Any place, length or count: it is written as it is, and one that 32 bits cannot hold is refused.
#[kani::proof]
fn a_place_is_exact_or_the_file_is_refused() {
    let at: usize = kani::any();
    match place(at) {
        Ok(found) => {
            assert!(found as usize == at);
        }
        Err(_) => {
            assert!(at as u64 > u64::from(u32::MAX));
        }
    }
    kani::cover!(at == u32::MAX as usize, "the last place");
    kani::cover!(at == u32::MAX as usize + 1, "the place behind it");
}

/// The four bytes of `out` from `at`, as a number.
fn number(out: &[u8], at: usize) -> usize {
    u32::from_le_bytes([out[at], out[at + 1], out[at + 2], out[at + 3]]) as usize
}
