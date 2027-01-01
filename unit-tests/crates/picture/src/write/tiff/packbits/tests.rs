//! PackBits runs and stretches.

use super::pack;

#[test]
fn the_example_of_tiff_6_0_packs_as_it_says() {
    let row = [&[0xaa_u8; 3][..], &[0x80, 0x00, 0x2a], &[0xaa; 4], &[0x80, 0x00, 0x2a, 0x22], &[0xaa; 10]].concat();
    let expected = [0xfe, 0xaa, 0x02, 0x80, 0x00, 0x2a, 0xfd, 0xaa, 0x03, 0x80, 0x00, 0x2a, 0x22, 0xf7, 0xaa];
    assert_eq!(packed(&row), expected);
}

#[test]
fn a_header_counts_at_most_128_bytes() {
    assert_eq!(packed(&[7; 130]), [0x81, 7, 1, 7, 7]);
    let changing: Vec<u8> = (0..130).collect();
    let out = packed(&changing);
    assert_eq!(out.len(), 132);
    assert_eq!((out[0], out[129]), (127, 1));
}

#[test]
fn short_rows_stand_as_they_are() {
    assert_eq!(packed(&[5]), [0, 5]);
    assert_eq!(packed(&[5, 5]), [1, 5, 5]);
    assert!(packed(&[]).is_empty());
}

/// Every row of up to eight bytes out of three, and rows round one, two and three full headers whose runs begin at each place: what is packed reads back, and it is longer than the row by a byte for each full
/// header and one more at the most.
#[test]
fn every_short_row_and_those_round_a_full_header_read_back() {
    let short = (0..=8_u32)
        .flat_map(|length| (0..3_u32.pow(length)).map(move |number| (0..length).map(|at| (number / 3_u32.pow(at) % 3) as u8).collect::<Vec<u8>>()));
    let round = [127_usize, 128, 129, 130, 131, 255, 256, 257, 258, 384, 386];
    let long = round.into_iter().flat_map(|length| {
        (0..length).map(move |from| (0..length).map(|at| if at < from { u8::try_from(at % 251).unwrap() } else { 7 }).collect::<Vec<u8>>())
    });
    let mut rows = 0;
    for row in short.chain(long) {
        let packed = packed(&row);
        assert_eq!(unpacked(&packed), row, "{packed:?}");
        assert!(packed.len() <= row.len() + row.len().div_ceil(128), "{row:?}: {packed:?}");
        rows += 1;
    }
    assert_eq!(rows, 9_841 + round.iter().sum::<usize>());
}

/// Reads `packed` by the rule of TIFF 6.0.
fn unpacked(packed: &[u8]) -> Vec<u8> {
    let (mut row, mut rest) = (Vec::new(), packed);
    while let [header, behind @ ..] = rest {
        let count = usize::from(header.cast_signed().unsigned_abs());
        let taken = if header.cast_signed() >= 0 {
            row.extend_from_slice(&behind[..=count]);
            count + 1
        } else {
            row.extend(std::iter::repeat_n(behind[0], count + 1));
            1
        };
        rest = &behind[taken..];
    }
    row
}

fn packed(row: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    pack(row, &mut out);
    out
}
