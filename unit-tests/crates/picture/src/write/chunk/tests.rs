//! The bytes of a chunk, and the length a chunk may say.

use super::{length_field, push};
use crate::PictureError;

#[test]
fn a_chunk_is_its_length_its_name_its_data_and_the_sum() {
    let mut out = vec![9];
    push(&mut out, *b"IEND", &[]).unwrap();
    // The sum of the name of the last chunk of every PNG file is AE 42 60 82.
    assert_eq!(out, [9, 0, 0, 0, 0, b'I', b'E', b'N', b'D', 0xAE, 0x42, 0x60, 0x82]);
}

#[test]
fn a_chunk_of_2_gib_or_more_is_refused_in_words() {
    let most = usize::try_from(0x7FFF_FFFF_u32).unwrap();
    assert_eq!(length_field(most), Ok(0x7FFF_FFFF));
    let refused = PictureError::Refused("a chunk of a PNG file holds less than 2 GiB".to_owned());
    for bytes in [most + 1, usize::MAX] {
        assert_eq!(length_field(bytes), Err(refused.clone()), "{bytes}");
    }
}
