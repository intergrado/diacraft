use std::io::Write as _;

use super::text;

/// `text` packed the way `build.rs` packs one.
fn packed(text: &[u8]) -> Vec<u8> {
    let mut out = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::best());
    out.write_all(text).unwrap();
    out.finish().unwrap()
}

#[test]
fn a_packed_text_reads_back_to_the_letter() {
    let words = "a\tb\nç\n".repeat(500);
    assert_eq!(text(&packed(words.as_bytes()), 1 << 20).as_deref(), Some(words.as_str()));
    assert_eq!(text(&packed(b""), 1 << 20).as_deref(), Some(""));
}

/// A pack that is no deflate stream or holds other bytes than text is no text, and nothing panics.
#[test]
fn a_damaged_pack_is_no_text() {
    assert_eq!(text(b"this is not a deflate stream at all, only words", 1 << 20), None, "other bytes");
    assert_eq!(text(&packed(&[0xff, 0xfe, 0x00]), 1 << 20), None, "not UTF-8");
}

/// A text of the limit is read whole, one byte more is none, and a text of far more bytes than its pack is given up at the limit.
#[test]
fn a_text_past_the_limit_is_none() {
    assert_eq!(text(&packed(&[b'a'; 4096]), 4096).map(|t| t.len()), Some(4096));
    assert_eq!(text(&packed(&[b'a'; 4097]), 4096), None);
    assert_eq!(text(&packed(&vec![b'a'; 1 << 20]), 4096), None, "far more than the pack");
}
