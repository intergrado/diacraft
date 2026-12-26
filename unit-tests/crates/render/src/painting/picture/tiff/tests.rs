//! The forms of TIFF the reader draws, the forms it names when it does not, and hostile files.

use std::io::Cursor;

use ::tiff::encoder::{Compression, TiffEncoder, TiffValue, colortype};
use ::tiff::tags::ExtraSamples;

use super::{decode_tiff, header};

/// The place in [`raw`] where the offset of the pixel data goes.
const DATA: u32 = u32::MAX;

/// A TIFF of one page of 2 by 1 pixels of the type `C`, with the samples past its colours given.
fn page<C>(data: &[C::Inner], extra: &[ExtraSamples], compression: Compression) -> Vec<u8>
where
    C: colortype::ColorType,
    [C::Inner]: TiffValue,
{
    let mut out = Cursor::new(Vec::new());
    {
        let mut encoder = TiffEncoder::new(&mut out).expect("a header").with_compression(compression);
        let mut image = encoder.new_image::<C>(2, 1).expect("a page");
        if !extra.is_empty() {
            image.extra_samples(extra).expect("extra samples");
        }
        image.write_data(data).expect("the pixels");
    }
    out.into_inner()
}

/// A little-endian TIFF of one page: the directory `entries`, each a tag and its values of type LONG, the values of more than one after it,
/// and `data` last.
fn raw(entries: &[(u16, &[u32])], data: &[u8]) -> Vec<u8> {
    let directory = 8 + 2 + entries.len() * 12 + 4;
    let long: usize = entries.iter().filter(|(_, v)| v.len() > 1).map(|(_, v)| v.len() * 4).sum();
    let at = u32::try_from(directory + long).expect("a small file");
    let value = |v: u32| if v == DATA { at } else { v };
    let mut out = b"II*\0\x08\0\0\0".to_vec();
    out.extend(u16::try_from(entries.len()).expect("a few tags").to_le_bytes());
    let mut after = Vec::new();
    for (tag, values) in entries {
        out.extend(tag.to_le_bytes());
        out.extend(4u16.to_le_bytes());
        out.extend(u32::try_from(values.len()).expect("a few values").to_le_bytes());
        match values {
            [one] => out.extend(value(*one).to_le_bytes()),
            many => {
                out.extend(u32::try_from(directory + after.len()).expect("a small file").to_le_bytes());
                many.iter().for_each(|v| after.extend(value(*v).to_le_bytes()));
            }
        }
    }
    out.extend([0; 4]);
    out.extend(after);
    out.extend(data);
    out
}

/// A grey page of `width` by 1 pixels of `bits` bits, photometric 0 (white is zero) or 1 (black is zero).
fn grey_bits(width: u32, bits: u32, photometric: u32, data: &[u8]) -> Vec<u8> {
    let length = u32::try_from(data.len()).expect("small");
    let entries: [(u16, &[u32]); 8] =
        [(256, &[width]), (257, &[1]), (258, &[bits]), (259, &[1]), (262, &[photometric]), (273, &[DATA]), (278, &[1]), (279, &[length])];
    raw(&entries, data)
}

fn pixels(bytes: &[u8]) -> Vec<[u8; 4]> {
    let decoded = decode_tiff(bytes, None).unwrap_or_else(|why| panic!("{why}"));
    decoded.rgba.as_chunks::<4>().0.to_vec()
}

fn refusal(bytes: &[u8]) -> String {
    decode_tiff(bytes, None).err().expect("refused")
}

#[test]
fn each_form_comes_out_as_straight_rgba() {
    use ExtraSamples::{AssociatedAlpha, UnassociatedAlpha};
    let none = Compression::Uncompressed;
    let grey = |v: u8| [v, v, v, 255];
    assert_eq!(pixels(&page::<colortype::Gray8>(&[10, 200], &[], none)), [grey(10), grey(200)]);
    assert_eq!(pixels(&page::<colortype::Gray16>(&[0xABCD, 0x1234], &[], none)), [grey(0xAB), grey(0x12)]);
    assert_eq!(pixels(&page::<colortype::Gray8>(&[200, 128, 10, 255], &[UnassociatedAlpha], none)), [[200, 200, 200, 128], grey(10)]);
    assert_eq!(pixels(&page::<colortype::RGB8>(&[1, 2, 3, 4, 5, 6], &[], none)), [[1, 2, 3, 255], [4, 5, 6, 255]]);
    let wide = [0x0102, 0x0304, 0x0506, 0x0708, 0x090A, 0x0B0C];
    assert_eq!(pixels(&page::<colortype::RGB16>(&wide, &[], none)), [[1, 3, 5, 255], [7, 9, 11, 255]]);
    assert_eq!(pixels(&page::<colortype::RGBA8>(&[100, 50, 25, 128, 9, 8, 7, 0], &[], none)), [[100, 50, 25, 128], [9, 8, 7, 0]]);
    let both = [0x6400, 0x3200, 0x1900, 0x8000, 0x0900, 0x0800, 0x0700, 0x0000];
    assert_eq!(pixels(&page::<colortype::RGBA16>(&both, &[], none)), [[100, 50, 25, 128], [9, 8, 7, 0]]);
    // Premultiplied alpha comes out straight: a pixel of alpha 0 or 255 stays as it is.
    let premultiplied = page::<colortype::RGB8>(&[100, 50, 25, 128, 9, 8, 7, 255], &[AssociatedAlpha], none);
    assert_eq!(pixels(&premultiplied), [[199, 100, 50, 128], [9, 8, 7, 255]]);
}

#[test]
fn each_compression_gives_the_same_pixels() {
    let data = [1, 2, 3, 4, 5, 6];
    let kinds = [
        ("plain", Compression::Uncompressed),
        ("lzw", Compression::Lzw),
        ("packbits", Compression::Packbits),
        ("deflate", Compression::Deflate(Default::default())),
    ];
    for (name, compression) in kinds {
        let bytes = page::<colortype::RGB8>(&data, &[], compression);
        assert_eq!(pixels(&bytes), [[1, 2, 3, 255], [4, 5, 6, 255]], "{name}");
    }
}

#[test]
fn grey_of_one_two_and_four_bits_is_spread_over_eight() {
    let grey = |values: &[u8]| values.iter().map(|&v| [v, v, v, 255]).collect::<Vec<_>>();
    // Nine pixels of one bit: the first and the last are set, the ninth in the second byte.
    assert_eq!(pixels(&grey_bits(9, 1, 1, &[0x80, 0x80])), grey(&[255, 0, 0, 0, 0, 0, 0, 0, 255]));
    assert_eq!(pixels(&grey_bits(3, 1, 0, &[0x80])), grey(&[0, 255, 255]), "white is zero");
    assert_eq!(pixels(&grey_bits(5, 2, 1, &[0b0001_1011, 0b0100_0000])), grey(&[0, 85, 170, 255, 85]));
    assert_eq!(pixels(&grey_bits(3, 4, 1, &[0x0F, 0x50])), grey(&[0, 255, 85]));
}

#[test]
fn a_form_it_does_not_draw_is_named() {
    let of = |compression: u32, photometric: u32, samples: u32, planar: u32| {
        let bits = vec![8; samples as usize];
        let strips = if planar == 2 { samples } else { 1 };
        let offsets = vec![DATA; strips as usize];
        let counts = vec![4; strips as usize];
        let entries: [(u16, &[u32]); 10] = [
            (256, &[2]),
            (257, &[2]),
            (258, &bits),
            (259, &[compression]),
            (262, &[photometric]),
            (273, &offsets),
            (277, &[samples]),
            (278, &[2]),
            (279, &counts),
            (284, &[planar]),
        ];
        refusal(&raw(&entries, &[0; 32]))
    };
    for (bytes_of, words) in [
        (of(1, 3, 1, 1), "a TIFF of colours from a palette"),
        (of(1, 5, 4, 1), "a TIFF of CMYK colours"),
        (of(1, 6, 3, 1), "a TIFF of YCbCr colours"),
        (of(1, 8, 3, 1), "a TIFF of CIE Lab colours"),
        (of(1, 2, 3, 2), "a TIFF of colours in separate planes"),
        (of(4, 0, 1, 1), "a TIFF with fax compression"),
        (of(7, 2, 3, 1), "a TIFF with JPEG compression"),
    ] {
        assert!(bytes_of.contains(words), "{words}: {bytes_of}");
    }
}

#[test]
fn a_size_past_the_limits_is_refused_before_any_buffer() {
    let huge = raw(&[(256, &[60_000]), (257, &[60_000]), (258, &[8]), (262, &[1]), (273, &[DATA]), (279, &[1])], &[0]);
    let why = refusal(&huge);
    assert!(why.contains("60000 by 60000"), "{why}");
    assert_eq!(header(&huge), Some((60_000, 60_000)));
}

#[test]
fn a_size_other_than_the_callers_is_refused() {
    let bytes = page::<colortype::Gray8>(&[1, 2], &[], Compression::Uncompressed);
    let why = decode_tiff(&bytes, Some((4, 4))).err().expect("refused");
    assert!(why.contains("whose header says 4 by 4"), "{why}");
}

#[test]
fn a_file_cut_at_any_byte_is_refused_or_holds_the_whole_picture() {
    let bytes = page::<colortype::RGB8>(&[1, 2, 3, 4, 5, 6], &[], Compression::Lzw);
    let whole = decode_tiff(&bytes, None).unwrap_or_else(|why| panic!("{why}")).rgba;
    for length in 0..bytes.len() {
        if let Ok(decoded) = decode_tiff(&bytes[..length], None) {
            assert_eq!(decoded.rgba, whole, "cut at {length}: a picture with pixels of its own");
        }
    }
}

#[test]
fn a_directory_that_points_at_itself_is_refused() {
    let mut bytes = grey_bits(8, 8, 1, &[0; 8]);
    // The pointer to the next directory follows the eight entries of the first, which starts at byte 8.
    let next = 8 + 2 + 8 * 12;
    bytes[next..next + 4].copy_from_slice(&8u32.to_le_bytes());
    assert!(refusal(&bytes).contains("does not read"));
}

#[test]
fn pieces_of_deflate_that_read_far_past_their_length_are_refused() {
    // A stream of 20,000 empty blocks before its one byte: each of 1,000 pieces says it is 1 byte long and lies over all of it.
    let mut data = vec![0x78, 0x01];
    data.extend([0, 0, 0, 0xFF, 0xFF].repeat(20_000));
    data.extend([1, 1, 0, 0xFE, 0xFF, 0, 0, 1, 0, 1]);
    let offsets = vec![DATA; 1_000];
    let counts = vec![1; 1_000];
    let entries: [(u16, &[u32]); 8] =
        [(256, &[1]), (257, &[1_000]), (258, &[8]), (259, &[8]), (262, &[1]), (273, &offsets), (278, &[1]), (279, &counts)];
    let why = refusal(&raw(&entries, &data));
    assert!(why.contains("more is read of it than the file holds"), "{why}");
}

/// A tiled page of RGB of 8 bits of `page` pixels in `count` tiles of `tile` pixels, each over `data`.
fn tiled(page: (u32, u32), tile: (u32, u32), count: usize, data: &[u8]) -> Vec<u8> {
    let offsets = vec![DATA; count];
    let counts = vec![u32::try_from(data.len()).expect("small"); count];
    let entries: [(u16, &[u32]); 10] = [
        (256, &[page.0]),
        (257, &[page.1]),
        (258, &[8, 8, 8]),
        (259, &[1]),
        (262, &[2]),
        (277, &[3]),
        (322, &[tile.0]),
        (323, &[tile.1]),
        (324, &offsets),
        (325, &counts),
    ];
    raw(&entries, data)
}

#[test]
fn a_page_in_tiles_is_drawn_whole_though_a_tile_is_larger_than_it() {
    let data: Vec<u8> = (0..=255u8).flat_map(|v| [v, v, v]).collect();
    let bytes = tiled((2, 2), (16, 16), 1, &data);
    let grey = |v: u8| [v, v, v, 255];
    assert_eq!(pixels(&bytes), [grey(0), grey(1), grey(16), grey(17)]);
}

#[test]
fn tiles_far_larger_than_their_page_are_refused_before_any_buffer() {
    let long = refusal(&tiled((4, 4), (60_000, 16), 1, &[0; 4]));
    assert!(long.contains("in tiles of 60000 by 16 pixels"), "{long}");
    let padded = refusal(&tiled((1, 40_000), (16_384, 16_384), 3, &[0; 4]));
    assert!(padded.contains("in tiles of 16384 by 16384 pixels"), "{padded}");
}

#[test]
fn more_samples_a_pixel_than_are_drawn_are_refused() {
    let entries: [(u16, &[u32]); 10] = [
        (256, &[2]),
        (257, &[2]),
        (258, &[8]),
        (259, &[1]),
        (262, &[2]),
        (273, &[DATA]),
        (277, &[9]),
        (278, &[2]),
        (279, &[36]),
        (338, &[0, 0, 0, 0, 0, 0]),
    ];
    let why = refusal(&raw(&entries, &[0; 36]));
    assert!(why.contains("more samples a pixel"), "{why}");
}

#[test]
fn a_stream_of_compression_that_gives_no_pixel_is_refused() {
    // Clear codes of 9 bits one after another: eight of them are these nine bytes.
    let data = [0x80, 0x40, 0x20, 0x10, 0x08, 0x04, 0x02, 0x01, 0x00].repeat(2_000);
    let length = u32::try_from(data.len()).expect("small");
    let entries: [(u16, &[u32]); 8] =
        [(256, &[4]), (257, &[4]), (258, &[8]), (259, &[5]), (262, &[1]), (273, &[DATA]), (278, &[4]), (279, &[length])];
    assert!(refusal(&raw(&entries, &data)).contains("does not decode"));
}
