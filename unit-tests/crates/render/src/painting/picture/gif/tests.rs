//! Hostile GIF files: each is refused within the picture limits, or gives the whole picture and nothing else.

use std::borrow::Cow;

use super::decode_gif;

/// A GIF of a screen of `screen` pixels whose one frame of `frame` pixels, all of index 0 (red), is at (0, 0).
fn gif_of(screen: (u16, u16), frame: (u16, u16)) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut encoder = ::gif::Encoder::new(&mut out, screen.0, screen.1, &[255, 0, 0, 0, 0, 255]).expect("a screen");
        let indices = vec![0; usize::from(frame.0) * usize::from(frame.1)];
        let picture = ::gif::Frame { width: frame.0, height: frame.1, buffer: Cow::Borrowed(&indices), ..::gif::Frame::default() };
        encoder.write_frame(&picture).expect("a frame");
    }
    out
}

/// The header of a GIF of a screen of `width` by `height` pixels, with a global palette of two colours and nothing after it.
fn screen_only(width: u16, height: u16) -> Vec<u8> {
    let mut out = b"GIF89a".to_vec();
    out.extend(width.to_le_bytes());
    out.extend(height.to_le_bytes());
    out.extend([0x80, 0, 0, 255, 0, 0, 0, 0, 255]);
    out
}

fn refusal(bytes: &[u8]) -> String {
    decode_gif(bytes, None).err().expect("refused")
}

#[test]
fn a_screen_past_the_limits_is_refused_before_any_buffer() {
    let why = refusal(&screen_only(60_000, 60_000));
    assert!(why.contains("60000 by 60000"), "{why}");
    assert!(refusal(&screen_only(0, 4)).contains("no size"));
}

#[test]
fn a_size_other_than_the_callers_is_refused() {
    let why = decode_gif(&gif_of((4, 4), (4, 4)), Some((8, 8))).err().expect("refused");
    assert!(why.contains("whose header says 8 by 8"), "{why}");
}

#[test]
fn a_frame_that_says_more_pixels_than_the_screen_is_refused() {
    let why = refusal(&gif_of((4, 4), (8, 8)));
    assert!(why.contains("a GIF frame of 8 by 8 pixels on a screen of 4 by 4"), "{why}");
}

#[test]
fn a_frame_of_no_pixels_is_refused_and_so_is_a_file_with_no_frame() {
    let why = refusal(&gif_of((4, 4), (0, 0)));
    assert!(why.contains("a GIF frame of 0 by 0"), "{why}");
    let mut none = screen_only(4, 4);
    none.push(0x3B);
    assert_eq!(refusal(&none), "a GIF with no frame");
    none.push(0);
    assert_eq!(refusal(&none), "a GIF with no frame", "with a byte after its end mark");
}

#[test]
fn a_file_cut_before_its_first_frame_is_not_said_to_have_none() {
    // The last byte of the palette is the value of an end mark.
    let mut cut = screen_only(4, 4);
    *cut.last_mut().expect("a byte") = 0x3B;
    for length in 6..=cut.len() {
        let why = refusal(&cut[..length]);
        assert!(!why.contains("no frame"), "cut at {length}: {why}");
    }
}

#[test]
fn a_file_cut_at_any_byte_is_refused_or_holds_the_whole_picture() {
    let bytes = gif_of((4, 4), (4, 4));
    let whole = decode_gif(&bytes, None).unwrap_or_else(|why| panic!("{why}")).rgba;
    assert_eq!(whole, [255, 0, 0, 255].repeat(16), "the picture the cuts are of");
    for length in 0..bytes.len() {
        if let Ok(raw) = decode_gif(&bytes[..length], None) {
            assert_eq!(raw.rgba, whole, "cut at {length}: a picture with pixels of its own");
        }
    }
}

#[test]
fn a_stream_that_gives_no_pixel_and_never_ends_is_refused() {
    let mut bytes = screen_only(4, 4);
    bytes.extend([0x2C, 0, 0, 0, 0, 4, 0, 4, 0, 0, 2]);
    // Clear codes of 3 bits, one after another, in sub-blocks of 255 bytes, with no terminator.
    for _ in 0..4_000 {
        bytes.push(255);
        bytes.extend([0x24, 0x49, 0x92].repeat(85));
    }
    assert!(refusal(&bytes).contains("does not decode"));
}
