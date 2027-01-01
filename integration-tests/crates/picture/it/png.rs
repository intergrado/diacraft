//! The PNG writer, read back with the `png` crate's decoder and, chunk by chunk, from the bytes of the file.

use std::io::Cursor;

use ::png::{BitDepth, ColorType, Decoder, Info, Transformations, Unit};
use diacraft_picture::{ColorFormat, PictureError, Pixels, PngChoices, Reduction, write};

const BLACK: [u8; 4] = [0, 0, 0, 255];
const WHITE: [u8; 4] = [255, 255, 255, 255];
const CLEAR_WHITE: [u8; 4] = [255, 255, 255, 0];
const RED: [u8; 4] = [200, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 200, 255];

/// Sizes at which some of the seven passes are empty, and two at which none is.
const SIZES: [(u32, u32); 5] = [(1, 1), (3, 5), (9, 9), (8, 8), (17, 13)];

/// Each colour format with a picture it holds exactly, and the colour type and bit depth of its file.
const CASES: [Case; 4] = [
    (ColorFormat::Bilevel, Reduction::Adaptive, black_and_white, ColorType::Indexed, BitDepth::One),
    (ColorFormat::Color16, Reduction::None, sixteen_colours, ColorType::Indexed, BitDepth::Four),
    (ColorFormat::Color256, Reduction::Adaptive, distinct_colours, ColorType::Indexed, BitDepth::Eight),
    (ColorFormat::True24, Reduction::None, distinct_colours, ColorType::Rgb, BitDepth::Eight),
];

/// What the decoder reads of a file.
struct Decoded {
    size: (u32, u32),
    color: ColorType,
    depth: BitDepth,
    interlaced: bool,
    /// The entries of the palette, 0 without one.
    entries: usize,
    /// Each pixel as straight RGBA, rows from the top.
    rgba: Vec<[u8; 4]>,
    /// Pixels to the unit across and down, and the unit.
    resolution: Option<(u32, u32, Unit)>,
}

/// A pixel of a test picture, by its place.
type Pattern = fn(u32, u32) -> [u8; 4];

type Case = (ColorFormat, Reduction, Pattern, ColorType, BitDepth);

#[test]
fn every_colour_format_reads_back_the_same_pixels_interlaced_and_plain() {
    for (width, height) in SIZES {
        for (color, reduction, pattern, color_type, depth) in CASES {
            for interlace in [false, true] {
                let pixels = picture(width, height, pattern);
                let read = decode(&written(&pixels, PngChoices { interlace, color, reduction }));
                let case = format!("{width} by {height}, {color:?}, interlace {interlace}");
                let header = (read.size, read.color, read.depth, read.interlaced);
                assert_eq!(header, ((width, height), color_type, depth, interlace), "{case}");
                assert_eq!(read.rgba, rgba_of(&pixels), "{case}");
            }
        }
    }
}

#[test]
fn the_interlace_byte_says_which_way_the_rows_are_written() {
    let pixels = picture(9, 9, distinct_colours);
    for interlace in [false, true] {
        let file = written(&pixels, PngChoices { interlace, ..PngChoices::default() });
        // 8 bytes of signature, 8 of the header chunk's length and name, then the thirteenth byte of its data.
        assert_eq!(file[28], u8::from(interlace));
    }
}

#[test]
fn a_see_through_pixel_makes_true_colour_four_channels() {
    let stripes: Pattern = |x, _| match x % 3 {
        0 => [10, 20, 30, 0],
        1 => [40, 50, 60, 128],
        _ => [70, 80, 90, 255],
    };
    let one_nearly_opaque: Pattern = |x, y| if (x, y) == (4, 4) { [1, 2, 3, 254] } else { RED };
    for pattern in [stripes, one_nearly_opaque] {
        for interlace in [false, true] {
            let pixels = picture(9, 9, pattern);
            let read = decode(&written(&pixels, PngChoices { interlace, ..PngChoices::default() }));
            assert_eq!((read.color, read.depth), (ColorType::Rgba, BitDepth::Eight));
            assert_eq!(read.rgba, rgba_of(&pixels), "interlace {interlace}");
        }
    }
}

#[test]
fn a_few_colour_format_writes_the_depth_chosen_not_the_least_that_fits() {
    let pixels = picture(9, 9, black_and_white);
    let formats = [(ColorFormat::Bilevel, BitDepth::One), (ColorFormat::Color16, BitDepth::Four), (ColorFormat::Color256, BitDepth::Eight)];
    for (color, depth) in formats {
        let read = decode(&written(&pixels, PngChoices { color, reduction: Reduction::Adaptive, ..PngChoices::default() }));
        assert_eq!((read.color, read.depth, read.entries), (ColorType::Indexed, depth, 2), "{color:?}");
    }
}

#[test]
fn a_see_through_pixel_of_a_few_colour_picture_has_alpha_0() {
    let black_over_clear: Pattern = |x, _| if x < 3 { CLEAR_WHITE } else { BLACK };
    let two_over_clear: Pattern = |x, y| match x {
        0..3 => CLEAR_WHITE,
        _ if (x + y) % 2 == 0 => RED,
        _ => BLUE,
    };
    let cases = [(ColorFormat::Bilevel, black_over_clear), (ColorFormat::Color16, two_over_clear), (ColorFormat::Color256, two_over_clear)];
    for (color, pattern) in cases {
        for interlace in [false, true] {
            let pixels = picture(9, 9, pattern);
            let file = written(&pixels, PngChoices { interlace, color, reduction: Reduction::Adaptive });
            assert!(chunk_names(&file).contains(&"tRNS".to_owned()), "{color:?}");
            for (read, given) in decode(&file).rgba.iter().zip(rgba_of(&pixels)) {
                if given[3] == 0 {
                    assert_eq!(read[3], 0, "{color:?}: {read:?}");
                } else {
                    assert_eq!(*read, given, "{color:?}");
                }
            }
        }
    }
}

#[test]
fn the_resolution_is_written_as_pixels_to_the_metre() {
    let cases = [((300.0, 96.0), (11_811, 3_780)), ((72.0, 120.0), (2_835, 4_724))];
    for (ppi, (across, down)) in cases {
        let pixels = Pixels::new(1, 1, vec![0, 0, 0, 255], ppi).unwrap();
        let read = decode(&written(&pixels, PngChoices::default()));
        assert_eq!(read.resolution, Some((across, down, Unit::Meter)), "{ppi:?}");
    }
}

#[test]
fn a_png_holds_the_chunks_of_its_picture_and_no_time_name_or_text() {
    let clear: Pattern = |x, _| if x == 0 { CLEAR_WHITE } else { BLACK };
    let cases: [(ColorFormat, Pattern, &[&str]); 3] = [
        (ColorFormat::True24, distinct_colours, &["IHDR", "pHYs", "IDAT", "IEND"]),
        (ColorFormat::Color16, sixteen_colours, &["IHDR", "PLTE", "pHYs", "IDAT", "IEND"]),
        (ColorFormat::Color256, clear, &["IHDR", "PLTE", "tRNS", "pHYs", "IDAT", "IEND"]),
    ];
    for (color, pattern, expected) in cases {
        let file = written(&picture(9, 9, pattern), PngChoices { color, reduction: Reduction::Adaptive, ..PngChoices::default() });
        let mut names = chunk_names(&file);
        names.dedup();
        assert_eq!(names.first().map(String::as_str), Some("IHDR"), "{names:?}");
        assert_eq!(names.last().map(String::as_str), Some("IEND"), "{names:?}");
        let at = |name: &str| names.iter().position(|n| n == name);
        assert!(at("pHYs").is_some() && at("pHYs") < at("IDAT"), "{names:?}");
        assert!(at("PLTE") < at("IDAT") && at("tRNS") < at("IDAT"), "{names:?}");
        assert!(at("tRNS").is_none() || at("PLTE") < at("tRNS"), "{names:?}");
        let mut sorted = names.clone();
        sorted.sort_unstable();
        let mut wanted: Vec<String> = expected.iter().map(|&name| name.to_owned()).collect();
        wanted.sort_unstable();
        assert_eq!(sorted, wanted, "{color:?}");
    }
}

#[test]
fn two_writes_of_one_picture_give_the_same_bytes() {
    for (color, reduction, pattern, ..) in CASES {
        for interlace in [false, true] {
            let choices = PngChoices { interlace, color, reduction };
            let pixels = picture(17, 13, pattern);
            assert_eq!(written(&pixels, choices), written(&pixels.clone(), choices), "{color:?}");
        }
    }
}

#[test]
fn a_colour_format_png_does_not_offer_is_refused_in_words() {
    let pixels = picture(2, 2, black_and_white);
    for color in [ColorFormat::High16, ColorFormat::Gray16, ColorFormat::Gray256] {
        match write::png(&pixels, &PngChoices { color, ..PngChoices::default() }) {
            Err(PictureError::Refused(why)) => assert_eq!(why, "PNG does not offer this color format", "{color:?}"),
            other => panic!("{color:?} was not refused: {:?}", other.map(|file| file.len())),
        }
    }
}

/// The file the writer makes, which must not refuse.
fn written(pixels: &Pixels, choices: PngChoices) -> Vec<u8> {
    write::png(pixels, &choices).unwrap()
}

/// A picture of `width` by `height` pixels at 96 to the inch.
fn picture(width: u32, height: u32, at: Pattern) -> Pixels {
    let mut rgba = Vec::new();
    for y in 0..height {
        for x in 0..width {
            rgba.extend_from_slice(&at(x, y));
        }
    }
    Pixels::new(width, height, rgba, (96.0, 96.0)).unwrap()
}

fn rgba_of(pixels: &Pixels) -> Vec<[u8; 4]> {
    pixels.rgba().as_chunks::<4>().0.to_vec()
}

fn black_and_white(x: u32, y: u32) -> [u8; 4] {
    if (x * 3 + y).is_multiple_of(4) { BLACK } else { WHITE }
}

fn sixteen_colours(x: u32, y: u32) -> [u8; 4] {
    let n = (x * 7 + y * 3) % 16;
    [byte(n * 17), byte(255 - n * 17), byte(n * 5), 255]
}

/// A colour of its own for every pixel of a picture under 256 pixels each way.
fn distinct_colours(x: u32, y: u32) -> [u8; 4] {
    [byte(x * 13), byte(y * 19), 100, 255]
}

fn byte(value: u32) -> u8 {
    u8::try_from(value % 256).unwrap()
}

fn decode(file: &[u8]) -> Decoded {
    let mut decoder = Decoder::new(Cursor::new(file));
    decoder.set_transformations(Transformations::IDENTITY);
    let mut reader = decoder.read_info().unwrap();
    // Zeroed: the decoder lays the passes of an interlaced picture of few bits into it bit by bit.
    let mut buffer = vec![0; reader.output_buffer_size().unwrap()];
    let line = reader.next_frame(&mut buffer).unwrap().line_size;
    let info = reader.info();
    let width = usize::try_from(info.width).unwrap();
    let rgba = buffer.chunks_exact(line).flat_map(|row| (0..width).map(move |x| pixel(info, row, x))).collect();
    Decoded {
        size: (info.width, info.height),
        color: info.color_type,
        depth: info.bit_depth,
        interlaced: info.interlaced,
        entries: info.palette.as_deref().map_or(0, |palette| palette.len() / 3),
        rgba,
        resolution: info.pixel_dims.map(|dims| (dims.xppu, dims.yppu, dims.unit)),
    }
}

/// Pixel `x` of a decoded row as straight RGBA.
fn pixel(info: &Info, row: &[u8], x: usize) -> [u8; 4] {
    match info.color_type {
        ColorType::Rgb => [row[3 * x], row[3 * x + 1], row[3 * x + 2], 255],
        ColorType::Rgba => [row[4 * x], row[4 * x + 1], row[4 * x + 2], row[4 * x + 3]],
        ColorType::Indexed => entry(info, index(info.bit_depth, row, x)),
        other => panic!("a {other:?} picture"),
    }
}

/// The palette index of pixel `x`: a byte's pixels are packed from its high bits down.
fn index(depth: BitDepth, row: &[u8], x: usize) -> usize {
    let bits = match depth {
        BitDepth::One => 1,
        BitDepth::Four => 4,
        BitDepth::Eight => 8,
        other => panic!("indices of {other:?} bits"),
    };
    usize::from((row[x * bits / 8] >> (8 - bits - x * bits % 8)) & (u8::MAX >> (8 - bits)))
}

fn entry(info: &Info, index: usize) -> [u8; 4] {
    let palette = info.palette.as_deref().unwrap();
    let alpha = info.trns.as_deref().and_then(|alphas| alphas.get(index).copied()).unwrap_or(255);
    [palette[3 * index], palette[3 * index + 1], palette[3 * index + 2], alpha]
}

/// The names of the chunks of a PNG file, in order, after checking the signature, the lengths and the sums.
fn chunk_names(file: &[u8]) -> Vec<String> {
    assert_eq!(&file[..8], b"\x89PNG\r\n\x1a\n");
    let mut rest = &file[8..];
    let mut names = Vec::new();
    while !rest.is_empty() {
        let length = usize::try_from(u32::from_be_bytes(rest[..4].try_into().unwrap())).unwrap();
        let (body, after) = rest[4..].split_at(4 + length);
        let mut sum = flate2::Crc::new();
        sum.update(body);
        assert_eq!(after[..4], sum.sum().to_be_bytes(), "the sum of a chunk");
        names.push(String::from_utf8(body[..4].to_vec()).unwrap());
        rest = &after[4..];
    }
    names
}
