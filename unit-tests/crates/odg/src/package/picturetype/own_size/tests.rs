use super::*;

/// `head` with the bytes `tail` at `at`, zeros between.
fn with(head: &[u8], at: usize, tail: &[u8]) -> Vec<u8> {
    let mut bytes = head.to_vec();
    bytes.resize(at, 0);
    bytes.extend_from_slice(tail);
    bytes
}

/// A lossy WebP, a lossless one and a BMP with the old core header: each says its pixels, at 96 dots an inch.
#[test]
fn the_other_heads_of_a_webp_and_a_bmp_say_their_pixels() {
    let at_96 = Some([25_400, 12_700]);
    let lossy = with(&with(b"RIFF\0\0\0\0WEBPVP8 ", 23, &[0x9D, 0x01, 0x2A]), 26, &[96, 0, 48, 0]);
    assert_eq!(own_size(&lossy), at_96);
    let bits: u32 = 95 | (47 << 14);
    let lossless = with(b"RIFF\0\0\0\0WEBPVP8L\0\0\0\0\x2F", 21, &bits.to_le_bytes());
    assert_eq!(own_size(&lossless), at_96);
    let core = with(b"BM", 14, &[12, 0, 0, 0, 96, 0, 48, 0, 1, 0, 24, 0]);
    assert_eq!(own_size(&core), at_96);
}

/// A TIFF of the other byte order, whose short values stand in the first two bytes of their four.
#[test]
fn a_big_endian_tiff_says_its_size() {
    let mut bytes = b"MM\0*\0\0\0\x08\0\x02".to_vec();
    for (tag, value) in [(256_u16, 96_u16), (257, 48)] {
        bytes.extend(tag.to_be_bytes());
        bytes.extend([0, 3, 0, 0, 0, 1]);
        bytes.extend(value.to_be_bytes());
        bytes.extend([0, 0]);
    }
    assert_eq!(own_size(&bytes), Some([25_400, 12_700]));
}

/// A root with a document type and a width in percent takes its view box.
#[test]
fn an_svg_with_no_absolute_size_takes_its_view_box() {
    let said = br#"<!DOCTYPE svg PUBLIC "-//W3C//DTD SVG 1.1//EN" "svg11.dtd"><svg xmlns="http://www.w3.org/2000/svg" width="100%" height="100%" viewBox="0,0,96 48"/>"#;
    assert_eq!(own_size(said), Some([25_400, 12_700]));
    assert_eq!(own_size(br#"<svg xmlns="http://www.w3.org/2000/svg" width="1in"/>"#), None);
}

/// Bytes cut short, sides of nothing and lengths that point past the end give no size and no panic.
#[test]
fn a_header_that_does_not_read_gives_no_size() {
    let png = b"\x89PNG\r\n\x1a\n\0\0\0\x0DIHDR\0\0\0\x60\0\0\0\x30\x08\x02\0\0\0\0\0\0\0\xFF\xFF\xFF\xFFpHYs";
    let cases: [&[u8]; 9] = [
        b"",
        b"\xFF\xD8\xFF\xE0\0\x01",
        b"\xFF\xD8\xFF\xC0\xFF\xFF",
        b"BM",
        b"GIF89a\0\0\0\0",
        b"RIFF\0\0\0\0WEBPVP8X",
        b"II*\0\xFF\xFF\xFF\xFF",
        b"%PDF-1.7",
        b"<svg",
    ];
    for bytes in cases {
        assert_eq!(own_size(bytes), None, "{bytes:?}");
    }
    // A chunk that says it is longer than the file ends the search for `pHYs`, and the pixels stand at 96 dots an inch.
    assert_eq!(own_size(png), Some([25_400, 12_700]));
    for end in 0..png.len() {
        let _no_panic = own_size(&png[..end]);
    }
}
