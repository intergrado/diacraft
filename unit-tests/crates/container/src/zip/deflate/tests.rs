use super::*;

use crate::Work;
use crate::zip::inflate::{self, Limits};

/// RFC 1952: a gzip stream is a header of ten bytes (the magic, the method 8, the flags, the time, two more bytes) and the deflate stream. The same bytes are the same stream on every
/// machine: no flags (so no file name), no time, the best compression and the system byte that says unknown.
#[test]
fn the_stream_says_nothing_of_the_machine_that_made_it() {
    let bytes = b"0123456789".repeat(1000);
    let packed = gzip(&bytes).unwrap_or_default();
    assert_eq!(packed.get(..10), Some(&[0x1F, 0x8B, 8, 0, 0, 0, 0, 0, 2, 255][..]));
    assert_eq!(gzip(&bytes).unwrap_or_default(), packed, "twice the same");
    assert!(packed.len() < bytes.len() / 10, "{} bytes of {}", packed.len(), bytes.len());
}

#[test]
fn a_stream_inflates_to_the_bytes_and_no_bytes_make_a_stream_too() {
    let limits = Limits { max_out: 1 << 20, ratio: None };
    for bytes in [Vec::new(), vec![0], b"abc".to_vec(), (0..=255).cycle().take(100_000).collect::<Vec<u8>>()] {
        let packed = gzip(&bytes).unwrap_or_default();
        assert_eq!(inflate::gzip(&packed, &limits, &mut Work::default()), Ok(bytes));
    }
}
