use super::RasterKind;

fn at(mut bytes: Vec<u8>, offset: usize, value: &[u8]) -> Vec<u8> {
    bytes.resize(offset, 0);
    bytes.extend_from_slice(value);
    bytes
}

#[test]
fn each_kind_states_its_size() {
    let gif = at(b"GIF87a".to_vec(), 6, &[80, 0, 60, 0]);
    let bmp_core = at(at(b"BM".to_vec(), 14, &12u32.to_le_bytes()), 18, &[80, 0, 60, 0]);
    let bmp = at(at(b"BM".to_vec(), 14, &40u32.to_le_bytes()), 18, &[80, 0, 0, 0, 196, 255, 255, 255]);
    let riff = |form: &[u8]| [&b"RIFF\0\0\0\0WEBP"[..], form].concat();
    let extended = at(riff(b"VP8X"), 24, &[79, 0, 0, 59, 0, 0]);
    let lossless = at(riff(b"VP8L"), 20, &[&[0x2F][..], &(79u32 | 59 << 14).to_le_bytes()].concat());
    let lossy = at(riff(b"VP8 "), 23, &[0x9D, 0x01, 0x2A, 80, 0, 60, 0]);
    for (kind, bytes) in [
        (RasterKind::Gif, gif),
        (RasterKind::Bmp, bmp_core),
        (RasterKind::Bmp, bmp),
        (RasterKind::Webp, extended),
        (RasterKind::Webp, lossless),
        (RasterKind::Webp, lossy),
    ] {
        assert!(kind.is(&bytes), "{kind:?} {bytes:?}");
        assert_eq!(kind.size(&bytes), Some((80, 60)), "{kind:?} {bytes:?}");
    }
}

#[test]
fn a_header_cut_short_or_of_no_size_states_none() {
    let cases: [(RasterKind, &[u8]); 5] = [
        (RasterKind::Gif, b"GIF89a\x50\0"),
        (RasterKind::Gif, b"GIF89a\0\0\x3c\0"),
        (RasterKind::Bmp, b"BM"),
        (RasterKind::Webp, b"RIFF\0\0\0\0WEBPVP8X\0\0"),
        (RasterKind::Webp, b"RIFF\0\0\0\0WEBPjunk\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
    ];
    for (kind, bytes) in cases {
        assert_eq!(kind.size(bytes), None, "{kind:?} {bytes:?}");
    }
}

#[test]
fn the_first_bytes_say_the_kind() {
    assert!(!RasterKind::Gif.is(b"BM"));
    assert!(!RasterKind::Bmp.is(b"GIF89a"));
    assert!(!RasterKind::Webp.is(b"RIFF\0\0\0\0WAVE"));
}
