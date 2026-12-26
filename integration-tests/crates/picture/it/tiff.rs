//! The TIFF writer: each compression with each colour format it takes, read back by the `tiff` crate and, for the Group 3
//! and Modified Huffman codes it does not read, by the `fax` crate.

use std::convert::Infallible;
use std::io::Cursor;

use ::tiff::ColorType;
use ::tiff::decoder::ifd::Value;
use ::tiff::decoder::{Decoder, DecodingResult};
use ::tiff::tags::Tag;
use diacraft_picture::{ColorFormat, PictureError, Pixels, Reduction, TiffChoices, TiffCompression, reduce, write};
use fax::BitReader;

const FAX: [TiffCompression; 3] = [TiffCompression::Group3, TiffCompression::Group4, TiffCompression::ModifiedHuffman];

/// The compressions that take every colour format.
const ANY: [TiffCompression; 3] = [TiffCompression::None, TiffCompression::Packbits, TiffCompression::Lzw];

/// The bits of one strip of a fax compression, highest bit first, for the `fax` crate's code tables.
struct Strip<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Strip<'_> {
    /// Steps over the end-of-line code: 11 zeros and a 1, with any fill zeros before it.
    fn end_of_line(&mut self) {
        let mut zeros = 0;
        while self.peek(1) == Some(0) && zeros < 32 {
            self.at += 1;
            zeros += 1;
        }
        assert!((11..32).contains(&zeros), "an end-of-line code before each row, {zeros} zeros");
        self.at += 1;
    }
}

impl BitReader for Strip<'_> {
    type Error = Infallible;

    /// The next `bits` bits, zeros past the end.
    fn peek(&self, bits: u8) -> Option<u16> {
        let bit = |at: usize| self.bytes.get(at / 8).map_or(0, |byte| u16::from((byte >> (7 - at % 8)) & 1));
        Some((self.at..self.at + usize::from(bits)).fold(0_u16, |out, at| (out << 1) | bit(at)))
    }

    fn consume(&mut self, bits: u8) -> Result<(), Infallible> {
        self.at += usize::from(bits);
        Ok(())
    }

    fn bits_to_byte_boundary(&self) -> u8 {
        u8::try_from((8 - self.at % 8) % 8).unwrap()
    }
}

#[test]
fn every_compression_reads_back_with_each_colour_format_it_takes() {
    reads_back_every_way(&black_and_white(37, 13, |x, y| (x * x + 3 * y) % 5 < 2));
}

#[test]
fn white_rows_black_rows_and_long_runs_read_back() {
    // Each length is a row that starts white and one that starts black: about the make-up codes, and 2,623 is past one.
    let runs: [u32; 16] = [0, 1, 63, 64, 65, 127, 128, 1_728, 1_791, 1_792, 2_560, 2_561, 2_623, 2_624, 5_183, 5_200];
    let pixels = black_and_white(5_200, 32, |x, y| (x < runs[usize::try_from(y / 2).unwrap()]) == (y % 2 == 0));
    reads_back_every_way(&pixels);
}

#[test]
fn widths_that_are_no_multiple_of_8_and_a_picture_of_one_pixel_read_back() {
    for (width, height) in [(1, 1), (1, 3), (7, 2), (9, 2), (15, 3), (17, 1)] {
        reads_back_every_way(&black_and_white(width, height, |_, _| true));
        reads_back_every_way(&black_and_white(width, height, |_, _| false));
        reads_back_every_way(&black_and_white(width, height, |x, y| (x + y) % 2 == 0));
    }
}

#[test]
fn the_fax_compressions_say_that_white_is_0() {
    let pixels = black_and_white(3, 2, |x, _| x == 1);
    for compression in FAX {
        let bytes = written(&pixels, compression, ColorFormat::Bilevel);
        assert_eq!(opened(&bytes).get_tag_u32(Tag::PhotometricInterpretation).unwrap(), 0, "{compression:?}");
    }
}

#[test]
fn group_3_and_modified_huffman_rows_are_the_codes_of_t_4() {
    // A white pixel above a black one. Modified Huffman: white 1 (000111) and a byte's end, then white 0 (00110101) and
    // black 1 (010). Group 3 puts the end-of-line code (000000000001) before each row and starts none on a byte.
    let pixels = black_and_white(1, 2, |_, y| y == 0);
    let huffman = written(&pixels, TiffCompression::ModifiedHuffman, ColorFormat::Bilevel);
    assert_eq!(strips(&huffman), [[0x1c, 0x35, 0x40]]);
    let group_3 = written(&pixels, TiffCompression::Group3, ColorFormat::Bilevel);
    assert_eq!(strips(&group_3), [[0x00, 0x11, 0xc0, 0x04, 0xd5, 0x00]]);
}

#[test]
fn the_fax_crate_reads_the_rows_of_group_3() {
    let pixels = black_and_white(100, 20, |x, y| (x / (y + 1)) % 2 == 0);
    let mut rows = Vec::new();
    for strip in strips(&written(&pixels, TiffCompression::Group3, ColorFormat::Bilevel)) {
        // The crate's reader wants an end-of-line code after the last row too, and a strip ends with none.
        let closed = strip.iter().copied().chain([0, 1]);
        fax::decoder::decode_g3(closed, |line| {
            rows.extend(fax::decoder::pels(line, 100).map(|color| u8::from(color == fax::Color::White)));
        });
    }
    assert_eq!(rows, black_and_white_samples(&pixels, ColorFormat::Bilevel));
}

#[test]
fn grays_and_24_bit_colour_keep_their_samples() {
    // Ten rows of long runs, then rows that change from pixel to pixel; the width is odd.
    let colored = picture(301, 40, |x, y| if y < 10 { [low(y * 20), 100, 50, 255] } else { [low(x * 7 + y * 13), low(x * x + y), low(x * y), 255] });
    let grays = picture(301, 40, |x, y| gray(low(if y < 10 { y * 25 } else { x + y * 7 })));
    let steps = picture(301, 40, |x, y| gray(low((if y < 10 { y } else { x + y }) % 16 * 17)));
    let levels: Vec<u8> = first_channel(&steps).iter().map(|value| value / 17).collect();
    for compression in ANY {
        assert!(samples(&written(&colored, compression, ColorFormat::True24)) == rgb(&colored), "{compression:?}, 24-bit");
        assert!(samples(&written(&grays, compression, ColorFormat::Gray256)) == first_channel(&grays), "{compression:?}, 256 grays");
        assert!(samples(&written(&steps, compression, ColorFormat::Gray16)) == levels, "{compression:?}, 16 grays");
    }
}

#[test]
fn packbits_packs_each_row_alone() {
    // Runs and changing bytes that would both carry across the end of a row in a strip packed as one.
    let flat = picture(200, 6, |_, _| gray(9));
    let changing = picture(200, 6, |x, y| gray(low(x * 3 + y)));
    for pixels in [flat, changing] {
        let bytes = written(&pixels, TiffCompression::Packbits, ColorFormat::Gray256);
        let decoder = opened(&bytes);
        for (index, strip) in (0..).zip(strips(&bytes)) {
            assert_rows_packed_alone(strip, 200, decoder.chunk_data_dimensions(index).1);
        }
        assert!(samples(&bytes) == first_channel(&pixels));
    }
}

#[test]
fn a_tall_bi_level_picture_has_several_strips_and_each_is_read_alone() {
    let pixels = black_and_white(400, 4_000, |x, y| (x / 7 + y * y) % 3 == 0);
    let expected = black_and_white_samples(&pixels, ColorFormat::Bilevel);
    for &compression in TiffChoices::compressions() {
        let read = strip_samples(&written(&pixels, compression, ColorFormat::Bilevel));
        if compression == TiffCompression::Group4 {
            assert_eq!(read.len(), 1, "Group 4 is the whole picture in one strip");
        } else {
            assert!(read.len() > 1, "{compression:?}");
        }
        assert!(read.concat() == expected, "{compression:?}");
    }
}

#[test]
fn a_tall_colour_picture_has_several_strips_and_each_is_read_alone() {
    // Noise, so LZW goes through each of its code widths and starts its table over.
    let pixels = picture(200, 1_000, |x, y| {
        let mixed = (x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(40_503)).wrapping_mul(2_246_822_519);
        let [_, red, green, blue] = mixed.to_le_bytes();
        [red, green, blue, 255]
    });
    for compression in ANY {
        let read = strip_samples(&written(&pixels, compression, ColorFormat::True24));
        assert!(read.len() > 1, "{compression:?}");
        assert!(read.concat() == rgb(&pixels), "{compression:?}");
    }
}

#[test]
fn the_reduction_chosen_dithers_the_grays_and_the_bi_level_picture() {
    let pixels = picture(40, 30, |x, y| [low(x * 6), low(y * 8), 128, 255]);
    for color in [ColorFormat::Bilevel, ColorFormat::Gray16, ColorFormat::Gray256] {
        for &reduction in TiffChoices::reductions() {
            let choices = TiffChoices { compression: TiffCompression::Lzw, color, reduction };
            let bytes = write::tiff(&pixels, &choices).unwrap();
            assert!(samples(&bytes) == reduce(&pixels, color, reduction).indices, "{color:?} {reduction:?}");
        }
    }
}

#[test]
fn a_see_through_pixel_is_written_with_its_own_colour_and_no_alpha() {
    let pixels = Pixels::new(2, 1, vec![10, 20, 30, 0, 40, 50, 60, 255], (96.0, 96.0)).unwrap();
    let bytes = written(&pixels, TiffCompression::None, ColorFormat::True24);
    assert_eq!(opened(&bytes).colortype().unwrap(), ColorType::RGB(8));
    assert!(opened(&bytes).find_tag(Tag::ExtraSamples).unwrap().is_none());
    assert_eq!(samples(&bytes), [10, 20, 30, 40, 50, 60]);
}

#[test]
fn a_see_through_pixel_keeps_its_own_grey() {
    let pixels = Pixels::new(2, 1, vec![0, 0, 0, 0, 255, 255, 255, 0], (96.0, 96.0)).unwrap();
    for (color, white) in [(ColorFormat::Gray256, 255), (ColorFormat::Bilevel, 1)] {
        let bytes = written(&pixels, TiffCompression::None, color);
        assert_eq!(samples(&bytes), [0, white], "{color:?}");
    }
}

#[test]
fn the_resolution_reads_back_across_and_down_in_inches() {
    for ppi in [(96.0, 96.0), (120.0, 300.0), (72.5, 96.25), (1.0, 65_535.0)] {
        let pixels = Pixels::new(1, 1, vec![0, 0, 0, 255], ppi).unwrap();
        let bytes = written(&pixels, TiffCompression::None, ColorFormat::True24);
        let mut decoder = opened(&bytes);
        assert_eq!(decoder.get_tag_u32(Tag::ResolutionUnit).unwrap(), 2, "inches");
        for (tag, wanted) in [(Tag::XResolution, ppi.0), (Tag::YResolution, ppi.1)] {
            let Value::Rational(above, below) = decoder.get_tag(tag).unwrap() else { panic!("{tag:?} is not a rational") };
            assert!((f64::from(above) / f64::from(below) - wanted).abs() < 0.001, "{above}/{below} for {wanted}");
        }
    }
}

#[test]
fn the_same_picture_gives_the_same_bytes_with_no_date_no_program_name_and_no_profile() {
    let pixels = black_and_white(9, 5, |x, y| x > y);
    for &compression in TiffChoices::compressions() {
        let bytes = written(&pixels, compression, ColorFormat::Bilevel);
        assert_eq!(bytes, written(&pixels, compression, ColorFormat::Bilevel), "{compression:?}");
        let mut decoder = opened(&bytes);
        for tag in [Tag::Software, Tag::DateTime, Tag::Artist, Tag::HostComputer, Tag::ImageDescription, Tag::IccProfile] {
            assert!(decoder.find_tag(tag).unwrap().is_none(), "{compression:?} holds {tag:?}");
        }
    }
}

#[test]
fn a_fax_compression_refuses_more_than_bi_level() {
    for compression in FAX {
        for color in [ColorFormat::True24, ColorFormat::Gray16, ColorFormat::Gray256] {
            let why = refusal(TiffChoices { compression, color, reduction: Reduction::None });
            assert_eq!(why, "Group 3, Group 4 and Modified Huffman compression take Bi-level color only", "{compression:?} {color:?}");
        }
    }
}

#[test]
fn a_choice_the_tiff_dialog_does_not_offer_is_refused() {
    for color in [ColorFormat::Color16, ColorFormat::Color256, ColorFormat::High16] {
        assert_eq!(refusal(TiffChoices { color, ..TiffChoices::default() }), "TIFF does not offer this color format", "{color:?}");
    }
    let adaptive = TiffChoices { reduction: Reduction::Adaptive, ..TiffChoices::default() };
    assert_eq!(refusal(adaptive), "TIFF does not offer this color reduction");
}

/// Writes a black and white picture every way the dialog can, and reads each back.
fn reads_back_every_way(pixels: &Pixels) {
    let size = (pixels.width(), pixels.height());
    for &compression in TiffChoices::compressions() {
        for &color in TiffChoices::color_formats() {
            if FAX.contains(&compression) && color != ColorFormat::Bilevel {
                continue;
            }
            let bytes = written(pixels, compression, color);
            assert_eq!(&bytes[..4], b"II*\0", "little-endian");
            let mut decoder = opened(&bytes);
            assert_eq!(decoder.dimensions().unwrap(), size);
            assert_eq!(decoder.get_tag_u32(Tag::Compression).unwrap(), field(compression), "{compression:?}");
            assert_eq!(decoder.colortype().unwrap(), color_type(color), "{compression:?} {color:?}");
            assert!(samples(&bytes) == black_and_white_samples(pixels, color), "{compression:?} {color:?}, {size:?}");
        }
    }
}

fn written(pixels: &Pixels, compression: TiffCompression, color: ColorFormat) -> Vec<u8> {
    write::tiff(pixels, &TiffChoices { compression, color, reduction: Reduction::None }).unwrap()
}

/// The words of a refusal of `choices` for a picture of one pixel.
fn refusal(choices: TiffChoices) -> String {
    match write::tiff(&black_and_white(1, 1, |_, _| true), &choices) {
        Err(PictureError::Refused(why)) => why,
        other => panic!("not refused: {choices:?} gave {:?}", other.map(|bytes| bytes.len())),
    }
}

/// The value of the compression field.
fn field(compression: TiffCompression) -> u32 {
    match compression {
        TiffCompression::None => 1,
        TiffCompression::ModifiedHuffman => 2,
        TiffCompression::Group3 => 3,
        TiffCompression::Group4 => 4,
        TiffCompression::Lzw => 5,
        TiffCompression::Packbits => 32_773,
    }
}

fn color_type(color: ColorFormat) -> ColorType {
    match color {
        ColorFormat::Bilevel => ColorType::Gray(1),
        ColorFormat::Gray16 => ColorType::Gray(4),
        ColorFormat::Gray256 => ColorType::Gray(8),
        ColorFormat::True24 => ColorType::RGB(8),
        other => panic!("TIFF has no {other:?}"),
    }
}

fn opened(bytes: &[u8]) -> Decoder<Cursor<&[u8]>> {
    Decoder::new(Cursor::new(bytes)).unwrap()
}

/// The bytes of each strip, where the directory places them.
fn strips(bytes: &[u8]) -> Vec<&[u8]> {
    let mut decoder = opened(bytes);
    let starts = decoder.get_tag_u64_vec(Tag::StripOffsets).unwrap();
    let lengths = decoder.get_tag_u64_vec(Tag::StripByteCounts).unwrap();
    assert_eq!(starts.len(), lengths.len());
    let place = |(&start, &length): (&u64, &u64)| &bytes[usize::try_from(start).unwrap()..][..usize::try_from(length).unwrap()];
    starts.iter().zip(&lengths).map(place).collect()
}

/// The samples of the whole picture, row by row: one a pixel, three for 24-bit colour; in bi-level 1 is white.
fn samples(bytes: &[u8]) -> Vec<u8> {
    strip_samples(bytes).concat()
}

/// The samples of each strip, each read alone.
fn strip_samples(bytes: &[u8]) -> Vec<Vec<u8>> {
    let mut decoder = opened(bytes);
    let compression = decoder.get_tag_u32(Tag::Compression).unwrap();
    let width = decoder.dimensions().unwrap().0;
    let count = decoder.strip_count().unwrap();
    // The `tiff` crate reads neither Modified Huffman (2) nor Group 3 (3).
    if compression == 2 || compression == 3 {
        let data = strips(bytes);
        assert_eq!(data.len(), usize::try_from(count).unwrap());
        let read = |(index, strip): (u32, &[u8])| fax_rows(strip, width, decoder.chunk_data_dimensions(index).1, compression == 3);
        return (0..).zip(data).map(read).collect();
    }
    let color = decoder.colortype().unwrap();
    let read = |index| {
        let size = decoder.chunk_data_dimensions(index);
        let DecodingResult::U8(data) = decoder.read_chunk(index).unwrap() else { panic!("samples of 8 bits or fewer") };
        unpacked(&data, color, size)
    };
    (0..count).map(read).collect()
}

/// A strip the `tiff` crate read, its packed samples one to a byte; each row starts on a byte.
fn unpacked(data: &[u8], color: ColorType, (width, rows): (u32, u32)) -> Vec<u8> {
    let (bits, per_pixel) = match color {
        ColorType::Gray(bits) => (usize::from(bits), 1),
        ColorType::RGB(8) => (8, 3),
        other => panic!("{other:?}"),
    };
    let across = usize::try_from(width).unwrap() * per_pixel;
    let row_bytes = (across * bits).div_ceil(8);
    assert_eq!(data.len(), row_bytes * usize::try_from(rows).unwrap());
    let sample = |row: &[u8], n: usize| (row[n * bits / 8] >> (8 - bits - n * bits % 8)) & (u8::MAX >> (8 - bits));
    data.chunks_exact(row_bytes).flat_map(|row| (0..across).map(move |n| sample(row, n))).collect()
}

/// The rows of one strip of Modified Huffman or, `with_eol`, Group 3, held to their layout: a Group 3 row begins with the
/// end-of-line code, a Modified Huffman row on a byte, and nothing but zeros to a byte's end follows the last.
fn fax_rows(strip: &[u8], width: u32, rows: u32, with_eol: bool) -> Vec<u8> {
    let mut bits = Strip { bytes: strip, at: 0 };
    let mut out = Vec::new();
    for _ in 0..rows {
        if with_eol {
            bits.end_of_line();
        } else {
            bits.at = bits.at.next_multiple_of(8);
        }
        fax_row(&mut bits, width, &mut out);
    }
    assert_eq!(bits.at.div_ceil(8), strip.len(), "nothing after the last row");
    assert_eq!(bits.peek(bits.bits_to_byte_boundary()), Some(0), "no end mark");
    out
}

/// One row: runs of white and black in turn, white first, each its make-up codes and then one code below 64.
fn fax_row(bits: &mut Strip<'_>, width: u32, out: &mut Vec<u8>) {
    let end = out.len() + usize::try_from(width).unwrap();
    let mut white = true;
    while out.len() < end {
        let mut run = 0;
        loop {
            let code = if white { fax::maps::white::decode(bits) } else { fax::maps::black::decode(bits) };
            let code = code.expect("a run code");
            run += usize::from(code);
            if code < 64 {
                break;
            }
        }
        out.resize(out.len() + run, u8::from(white));
        white = !white;
    }
    assert_eq!(out.len(), end, "a row of the picture's width");
}

/// Holds a Packbits strip to packing by rows: no run crosses the end of a row.
fn assert_rows_packed_alone(strip: &[u8], row_bytes: usize, rows: u32) {
    let mut at = 0;
    for row in 0..rows {
        let mut got = 0;
        while got < row_bytes {
            let header = usize::from(strip[at]);
            // Up to 127, that many bytes and one more as they are; from 129, the next byte 257 less the header times.
            let (read, made) = match header {
                0..=127 => (header + 2, header + 1),
                128 => (1, 0),
                _ => (2, 257 - header),
            };
            at += read;
            got += made;
        }
        assert_eq!(got, row_bytes, "a run crosses the end of row {row}");
    }
    assert_eq!(at, strip.len());
}

/// A picture of `width` by `height` pixels, each as `at` gives it.
fn picture(width: u32, height: u32, at: impl Fn(u32, u32) -> [u8; 4]) -> Pixels {
    let mut rgba = Vec::new();
    for y in 0..height {
        for x in 0..width {
            rgba.extend(at(x, y));
        }
    }
    Pixels::new(width, height, rgba, (96.0, 96.0)).unwrap()
}

/// A picture of white where `white` holds and black elsewhere.
fn black_and_white(width: u32, height: u32, white: impl Fn(u32, u32) -> bool) -> Pixels {
    picture(width, height, |x, y| gray(if white(x, y) { 255 } else { 0 }))
}

/// The samples a black and white picture has in `color`.
fn black_and_white_samples(pixels: &Pixels, color: ColorFormat) -> Vec<u8> {
    let (white, count) = match color {
        ColorFormat::Bilevel => (1, 1),
        ColorFormat::Gray16 => (15, 1),
        ColorFormat::Gray256 => (255, 1),
        ColorFormat::True24 => (255, 3),
        other => panic!("TIFF has no {other:?}"),
    };
    first_channel(pixels).iter().flat_map(|&value| std::iter::repeat_n(if value == 0 { 0 } else { white }, count)).collect()
}

fn first_channel(pixels: &Pixels) -> Vec<u8> {
    pixels.rgba().iter().copied().step_by(4).collect()
}

fn rgb(pixels: &Pixels) -> Vec<u8> {
    pixels.rgba().as_chunks::<4>().0.iter().flat_map(|&[r, g, b, _]| [r, g, b]).collect()
}

fn gray(value: u8) -> [u8; 4] {
    [value, value, value, 255]
}

/// The lowest byte of `n`.
fn low(n: u32) -> u8 {
    n.to_le_bytes()[0]
}
