//! The codes of fax runs and rows.

use ::fax::{Color, VecWriter};

use super::{code, group_3, modified_huffman, row_width, run};
use crate::PictureError;

#[test]
fn a_run_is_its_make_up_codes_and_then_one_code_below_64() {
    // No pixels: white 0 is 00110101.
    assert_eq!(codes(Color::White, 0), [0x35]);
    // 2,623 white: 2,560 (000000011111), then 63 (00110100).
    assert_eq!(codes(Color::White, 2_623), [0x01, 0xf3, 0x40]);
    // 5,183 white: 2,560 twice, then 63.
    assert_eq!(codes(Color::White, 5_183), [0x01, 0xf0, 0x1f, 0x34]);
    // 64 black: 64 (0000001111), then 0 (0000110111).
    assert_eq!(codes(Color::Black, 64), [0x03, 0xc3, 0x70]);
}

#[test]
fn a_row_that_starts_black_begins_with_a_white_run_of_none() {
    // One black pixel and seven white: white 0 (00110101), black 1 (010), white 7 (1111).
    let row: &[u8] = &[0x80];
    let mut out = Vec::new();
    modified_huffman(std::iter::once(row), 8, &mut out).unwrap();
    assert_eq!(out, [0x35, 0x5e]);
    // The same row after the end-of-line code (000000000001).
    out.clear();
    group_3(std::iter::once(row), 8, &mut out).unwrap();
    assert_eq!(out, [0x00, 0x13, 0x55, 0xe0]);
}

#[test]
fn what_the_fax_crate_cannot_take_is_refused_in_words() {
    assert_eq!(row_width(32_767), Ok(32_767));
    let why = "a row of a fax-compressed TIFF is at most 32,767 pixels, not 32768".to_owned();
    assert_eq!(row_width(32_768), Err(PictureError::Refused(why)));
    let why = "no fax code for a run of 100 pixels".to_owned();
    assert_eq!(code(&mut VecWriter::new(), Color::White, 100), Err(PictureError::Refused(why)));
}

/// The bytes of the codes of one run, zeros to a byte's end.
fn codes(color: Color, length: u16) -> Vec<u8> {
    let mut writer = VecWriter::new();
    run(&mut writer, color, length).unwrap();
    writer.finish()
}
