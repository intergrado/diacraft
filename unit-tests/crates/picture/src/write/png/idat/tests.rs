//! The `IDAT` chunks as the compressed bytes come.

use std::io::Write as _;

use super::{IDAT_BYTES, Idat};

/// The lengths of the chunks of `bytes`, each a length, a name, the data and a check sum.
fn chunk_lengths(bytes: &[u8]) -> Vec<usize> {
    let mut lengths = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let length = usize::try_from(u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap())).unwrap();
        assert_eq!(&bytes[at + 4..at + 8], b"IDAT");
        lengths.push(length);
        at += 12 + length;
    }
    lengths
}

#[test]
fn the_compressed_bytes_go_out_in_pieces_and_one_piece_is_held() {
    let mut file = Vec::new();
    let mut idat = Idat::new(&mut file);
    let part = vec![7; 300_001];
    for _ in 0..9 {
        idat.write_all(&part).unwrap();
        assert!(idat.pending.len() < IDAT_BYTES && idat.pending.capacity() <= IDAT_BYTES, "{} bytes wait", idat.pending.len());
    }
    idat.finish().unwrap();
    assert_eq!(chunk_lengths(&file), [IDAT_BYTES, IDAT_BYTES, 9 * 300_001 - 2 * IDAT_BYTES]);
}
