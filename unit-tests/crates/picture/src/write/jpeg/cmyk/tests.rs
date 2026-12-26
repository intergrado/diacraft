//! The ink amounts, and the Exif segment in place of the JFIF one.

use super::{inks, relabel};

#[test]
fn black_is_the_least_complement_and_the_others_what_is_left() {
    assert_eq!(inks([255, 255, 255, 255]), [0, 0, 0, 0]);
    assert_eq!(inks([0, 0, 0, 255]), [0, 0, 0, 255]);
    assert_eq!(inks([255, 0, 0, 255]), [0, 255, 255, 0]);
    assert_eq!(inks([128, 128, 128, 0]), [0, 0, 0, 127]);
    // Complements 55, 155 and 205: black 55, and 100 and 150 of the 200 that is not black.
    assert_eq!(inks([200, 100, 50, 255]), [0, 128, 191, 55]);
}

#[test]
fn the_jfif_segment_gives_way_to_an_exif_resolution() {
    let jfif = [0xFF, 0xD8, 0xFF, 0xE0, 0, 16, b'J', b'F', b'I', b'F', 0, 1, 2, 1, 0, 96, 0, 96, 0, 0, 0xFF, 0xD9];
    let mut file = jfif.to_vec();
    relabel(&mut file, (300, 120));
    assert_eq!(file[..4], [0xFF, 0xD8, 0xFF, 0xE1]);
    assert_eq!(&file[6..14], b"Exif\0\0MM");
    let length = usize::from(u16::from_be_bytes([file[4], file[5]]));
    assert_eq!(file[2 + 2 + length..], [0xFF, 0xD9], "what follows the segment stays");
    assert_eq!(file[2 + 2 + length - 16..][..8], [0, 0, 1, 44, 0, 0, 0, 1]);
}

#[test]
fn a_file_that_does_not_start_with_a_jfif_segment_stays_as_it_is() {
    let mut file = vec![0xFF, 0xD8, 0xFF, 0xDB, 0, 2, 0xFF, 0xD9];
    relabel(&mut file, (96, 96));
    assert_eq!(file, [0xFF, 0xD8, 0xFF, 0xDB, 0, 2, 0xFF, 0xD9]);
}
