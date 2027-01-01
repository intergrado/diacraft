//! Kani proofs of the pictures of a copy from another drawing (`refuse_oversize`): one whose header says more pixels than a picture may have is refused before anything of it is
//! decoded, and no other is refused for its pixels. The last one says which formats are drawn (`Format::drawn`).
//!
//! The header of each format is built round **any** width and height, and the bytes that say no size are any. The size read is `u32` by `u32`, so the product fits 64 bits and cannot go round.
//!
//! **Not proved here:** a file of more bytes than a picture may have (64 MiB of symbolic bytes are out of reach): a unit test holds it. The walk to a JPEG's frame header past other segments and
//! that through a TIFF's directory have their proofs and tests beside `jpeg_size` and `tiff_size`.

use super::{Format, MAX_PICTURE_PIXELS, refuse_oversize, sniff};

/// In place of the words of a refusal, which are made with `format!`.
#[expect(dead_code, reason = "the stub's stand-in for `format!`: only `kani::stub` names it")]
fn no_words(_: std::fmt::Arguments<'_>) -> String {
    String::new()
}

/// Whether `w` by `h` pixels are more than a picture may have.
fn is_too_many(w: u32, h: u32) -> bool {
    u64::from(w) * u64::from(h) > MAX_PICTURE_PIXELS
}

/// The signature and the header of a PNG of `w` by `h`; the rest of the signature and the header's length are any.
fn png(w: u32, h: u32) -> [u8; 24] {
    let mut b: [u8; 24] = kani::any();
    b[..4].copy_from_slice(&[0x89, b'P', b'N', b'G']);
    b[12..16].copy_from_slice(b"IHDR");
    b[16..20].copy_from_slice(&w.to_be_bytes());
    b[20..].copy_from_slice(&h.to_be_bytes());
    b
}

/// The head of a BMP whose second header is `size` bytes long; what follows is the caller's.
fn bmp(size: u32) -> [u8; 26] {
    let mut b: [u8; 26] = kani::any();
    b[..2].copy_from_slice(b"BM");
    b[14..18].copy_from_slice(&size.to_le_bytes());
    b
}

/// A PNG with both sides past 8,192 is refused, and one with neither past it is taken: 8,192 by 8,192 is the most pixels a picture may have.
#[kani::proof]
#[kani::unwind(6)]
#[kani::stub(std::fmt::format, no_words)]
fn a_png_past_the_most_pixels_both_ways_is_refused_and_one_within_them_both_ways_is_taken() {
    let (w, h): (u32, u32) = (kani::any(), kani::any());
    kani::assume((w > 8_192) == (h > 8_192));
    let refused = refuse_oversize(&png(w, h)).is_err();
    assert!(refused == (w > 8_192));
    kani::cover!(refused & (w == u32::MAX) & (h == u32::MAX), "the largest sides a header can say");
    kani::cover!(!refused & (w == 8_192) & (h == 8_192), "the most pixels a picture may have");
}

/// A PNG that is long one way: any width by the heights 1 to 255.
#[kani::proof]
#[kani::unwind(6)]
#[kani::stub(std::fmt::format, no_words)]
fn a_long_png_is_refused_exactly_when_its_pixels_are_more_than_the_most() {
    let (w, h): (u32, u8) = (kani::any(), kani::any());
    let h = u32::from(h);
    let refused = refuse_oversize(&png(w, h)).is_err();
    assert!(refused == is_too_many(w, h));
    kani::cover!(refused & (h == 1), "a line of too many pixels");
    kani::cover!(!refused & (h == 255), "a strip within them");
    kani::cover!(!refused & (h == 0) & (w == u32::MAX), "a size of no pixels, which is not refused here");
}

/// A GIF and a BMP with the short header, whose sides are 16 bits each.
#[kani::proof]
#[kani::unwind(6)]
#[kani::stub(std::fmt::format, no_words)]
fn a_gif_and_an_old_bitmap_are_refused_exactly_when_their_pixels_are_more_than_the_most() {
    let (w, h): (u16, u16) = (kani::any(), kani::any());
    let ([w0, w1], [h0, h1]) = (w.to_le_bytes(), h.to_le_bytes());
    let due = is_too_many(u32::from(w), u32::from(h));
    let gif = [b'G', b'I', b'F', b'8', kani::any(), kani::any(), w0, w1, h0, h1];
    assert!(refuse_oversize(&gif).is_err() == due);
    let mut old = bmp(12);
    old[18..22].copy_from_slice(&[w0, w1, h0, h1]);
    assert!(refuse_oversize(&old).is_err() == due);
    kani::cover!(due, "a refusal");
    kani::cover!(!due & (w > 8_192), "a wide one that is taken");
}

/// A BMP whose sides are 32 bits with a sign: a height below 0 says that the rows begin at the top, and counts as it is without its sign, the least number too.
#[kani::proof]
#[kani::unwind(6)]
#[kani::stub(std::fmt::format, no_words)]
fn a_bitmap_is_refused_for_its_pixels_whichever_way_its_rows_go() {
    let (w, h, size): (i32, i32, u32) = (kani::any(), kani::any(), kani::any());
    // The short header has sides of 16 bits, and a proof of its own.
    kani::assume(size != 12);
    let long = |side: i32| side > 8_192 || side < -8_192;
    kani::assume(long(w) == long(h));
    let mut b = bmp(size);
    b[18..22].copy_from_slice(&w.to_le_bytes());
    b[22..].copy_from_slice(&h.to_le_bytes());
    let refused = refuse_oversize(&b).is_err();
    assert!(refused == long(w));
    kani::cover!(refused & (h == i32::MIN), "the least number");
    kani::cover!(!refused & (h == -8_192) & (w == 8_192), "the most pixels, from the top");
}

/// The shortest JPEG, of any width and height.
#[kani::proof]
#[kani::unwind(12)]
#[kani::stub(std::fmt::format, no_words)]
fn a_jpeg_is_refused_exactly_when_its_pixels_are_more_than_the_most() {
    let (w, h): (u16, u16) = (kani::any(), kani::any());
    let ([w0, w1], [h0, h1]) = (w.to_be_bytes(), h.to_be_bytes());
    let refused = refuse_oversize(&[0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x11, 0x08, h0, h1, w0, w1]).is_err();
    assert!(refused == is_too_many(u32::from(w), u32::from(h)));
    kani::cover!(refused, "a refusal");
    kani::cover!(!refused & (h > 8_192), "a high one that is taken");
}

/// **Every** four bytes: they say no size, so they are kept as the drawing they came from held them, whatever format they begin as. No loop goes round more than four times over four bytes, that
/// through a JPEG's markers among them.
#[kani::proof]
#[kani::unwind(6)]
#[kani::stub(std::fmt::format, no_words)]
fn a_picture_that_says_no_size_is_kept() {
    let b: [u8; 4] = kani::any();
    let format = sniff(&b);
    assert!(refuse_oversize(&b).is_ok());
    kani::cover!(format == Some(Format::Png), "a PNG cut short");
    kani::cover!(format == Some(Format::Tiff), "a TIFF cut short");
    kani::cover!(format.is_none(), "bytes of no format");
}

/// Stands in for the renderer's reader of a TIFF, a whole reader of pictures: a file whose first byte is odd gives pixels, and no other does.
fn pixels_of_an_odd_first_byte(bytes: &[u8], _: Option<(u32, u32)>) -> Option<diacraft_render::Raw> {
    (bytes.first()? % 2 == 1).then(|| diacraft_render::Raw { width: 1, height: 1, rgba: Vec::new() })
}

/// Stands in for the reader of a BMP's headers, which says yes to some files and no to others: here by the second byte.
fn an_odd_second_byte(bytes: &[u8]) -> bool {
    bytes.get(1).is_some_and(|byte| byte % 2 == 1)
}

/// `draw::pictures::Format::drawn`: a TIFF is drawn exactly when its reader gives pixels, a BMP exactly when the reader of its headers takes it, and every
/// other format whatever its bytes say.
#[kani::proof]
#[kani::stub(diacraft_render::tiff_pixels, pixels_of_an_odd_first_byte)]
#[kani::stub(diacraft_render::bmp_is_read, an_odd_second_byte)]
#[kani::unwind(9)]
fn every_picture_format_is_drawn_but_a_tiff_or_a_bmp_that_its_reader_does_not_take() {
    let bytes: [u8; 4] = kani::any();
    for format in [Format::Png, Format::Jpeg, Format::Gif, Format::Bmp, Format::Emf, Format::Wmf, Format::Svg, Format::Tiff] {
        // No arm for the rest: a new format is placed here, and in the list above.
        let due = match format {
            Format::Tiff => bytes[0] % 2 == 1,
            Format::Bmp => bytes[1] % 2 == 1,
            Format::Png | Format::Jpeg | Format::Gif | Format::Emf | Format::Wmf | Format::Svg => true,
        };
        assert!(format.drawn(&bytes) == due);
        kani::cover!(!due & (format == Format::Tiff), "a TIFF that is not drawn");
        kani::cover!(!due & (format == Format::Bmp), "a BMP that is not drawn");
    }
}
