//! The BMP writer, read back by a reader of its own, written from the format rules: the two headers by their offsets, the masks and the
//! colour table, rows from the bottom up and run lengths.

use diacraft_picture::{BmpChoices, ColorFormat, PictureError, Pixels, Reduction, write};

const BLACK: [u8; 4] = [0, 0, 0, 255];
const WHITE: [u8; 4] = [255, 255, 255, 255];

/// Each colour format with a picture it holds exactly, and the bits of a pixel of its file.
const CASES: [(ColorFormat, Pattern, u16); 5] = [
    (ColorFormat::Bilevel, black_and_white, 1),
    (ColorFormat::Color16, sixteen_colours, 4),
    (ColorFormat::Color256, distinct_colours, 8),
    (ColorFormat::High16, high_colours, 16),
    (ColorFormat::True24, distinct_colours, 24),
];

/// The colour formats run lengths take, with the compression of each: 1 for 8 bits, 2 for 4 bits.
const RUN_LENGTHS: [(ColorFormat, u32); 2] = [(ColorFormat::Color256, 1), (ColorFormat::Color16, 2)];

/// What the reader finds in a file.
struct Bmp {
    width: usize,
    height: usize,
    bits: u16,
    compression: u32,
    /// The colour table.
    table: Vec<Rgb>,
    /// From where the file header says the pixels start to the end of the file.
    data: Vec<u8>,
}

/// What the run lengths of a file hold.
struct Runs {
    /// The colour table's index of each pixel, rows from the top.
    indices: Vec<u8>,
    /// The number of pixels of each literal run.
    literals: Vec<usize>,
}

/// Red, green and blue.
type Rgb = [u8; 3];

/// A pixel of a test picture, by its place.
type Pattern = fn(u32, u32) -> [u8; 4];

#[test]
fn the_two_headers_hold_their_fields_at_their_offsets() {
    let pixels = Pixels::new(3, 2, [1, 2, 3, 255].repeat(6), (300.0, 96.0)).unwrap();
    let file = written(&pixels, ColorFormat::True24, false);
    assert_eq!(&file[..2], b"BM");
    // 14 and 40 bytes of headers, then two rows of 12 bytes.
    assert_eq!(file.len(), 78);
    let words = [2, 10, 14, 18, 22, 30, 34, 38, 42, 46, 50].map(|at| u32_at(&file, at));
    assert_eq!(words, [78, 54, 40, 3, 2, 0, 24, 11_811, 3_780, 0, 0]);
    let halves = [6, 8, 26, 28].map(|at| u16_at(&file, at));
    assert_eq!(halves, [0, 0, 1, 24]);
}

#[test]
fn true_colour_rows_run_from_the_bottom_up_as_blue_green_and_red_padded_to_4_bytes() {
    let pixels = Pixels::new(1, 2, vec![255, 0, 0, 255, 1, 2, 3, 255], (96.0, 96.0)).unwrap();
    let bmp = read(&written(&pixels, ColorFormat::True24, false));
    assert_eq!(bmp.data, [3, 2, 1, 0, 0, 0, 255, 0]);
}

#[test]
fn every_colour_format_reads_back_at_every_padding() {
    for width in [1, 2, 3, 4, 5, 7, 8, 9, 31, 32, 33] {
        for height in [1, 3] {
            for (color, pattern, bits) in CASES {
                let pixels = picture(width, height, pattern);
                for reduction in [Reduction::None, Reduction::Adaptive] {
                    let bmp = read(&write::bmp(&pixels, &BmpChoices { run_lengths: false, color, reduction }).unwrap());
                    let case = format!("{width} by {height}, {color:?}, {reduction:?}");
                    assert_eq!((bmp.bits, bmp.compression), (bits, if bits == 16 { 3 } else { 0 }), "{case}");
                    assert_eq!(colours(&bmp), rgb_of(&pixels), "{case}");
                }
            }
        }
    }
}

#[test]
fn sixteen_bit_colour_is_5_6_and_5_bits_and_holds_all_65_536_colours() {
    let every: Pattern = |x, y| {
        let value = y * 256 + x;
        [level(value >> 11, 31), level((value >> 5) & 63, 63), level(value & 31, 31), 255]
    };
    let pixels = picture(256, 256, every);
    let bmp = read(&written(&pixels, ColorFormat::High16, false));
    assert_eq!((bmp.bits, bmp.compression, bmp.data.len()), (16, 3, 256 * 256 * 2));
    let read_back = colours(&bmp);
    assert_eq!(read_back, rgb_of(&pixels));
    let mut distinct = read_back;
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(distinct.len(), 65_536);
}

#[test]
fn the_colour_table_holds_the_entries_in_use() {
    let white = picture(5, 1, |_, _| WHITE);
    let bi_level = read(&written(&white, ColorFormat::Bilevel, false));
    assert_eq!(bi_level.table, [[0, 0, 0], [255, 255, 255]]);
    let three = picture(5, 2, |x, _| [byte(x % 3 * 100), 7, 9, 255]);
    for color in [ColorFormat::Color16, ColorFormat::Color256] {
        let mut table = read(&written(&three, color, false)).table;
        table.sort_unstable();
        assert_eq!(table, [[0, 7, 9], [100, 7, 9], [200, 7, 9]], "{color:?}");
    }
}

#[test]
fn a_see_through_pixel_writes_the_colour_it_holds() {
    let yellow_under_clear: Pattern = |x, y| if (x + y) % 3 == 0 { [255, 255, 0, 0] } else { [0, 0, 255, 255] };
    let pixels = picture(7, 4, yellow_under_clear);
    for (color, run_lengths) in [(ColorFormat::Color16, false), (ColorFormat::Color256, false), (ColorFormat::Color16, true)].into_iter().chain([
        (ColorFormat::Color256, true),
        (ColorFormat::High16, false),
        (ColorFormat::True24, false),
    ]) {
        let bmp = read(&written(&pixels, color, run_lengths));
        assert_eq!(colours(&bmp), rgb_of(&pixels), "{color:?}, run lengths {run_lengths}");
    }
}

#[test]
fn a_row_of_300_equal_pixels_takes_two_runs() {
    let pixels = of_rows(&[vec![7; 300]]);
    for (color, compression) in RUN_LENGTHS {
        let bmp = round_trip(&pixels, color, compression);
        // Two runs of 2 bytes, the end of the picture and perhaps the end of the row.
        assert!(bmp.data.len() <= 8, "{color:?}: {} bytes", bmp.data.len());
    }
}

#[test]
fn a_row_of_all_different_pixels_is_written_as_literals() {
    for (color, compression, width) in [(ColorFormat::Color256, 1, 200), (ColorFormat::Color256, 1, 256), (ColorFormat::Color16, 2, 16)] {
        let pixels = of_rows(&[(0..width).collect()]);
        let bmp = round_trip(&pixels, color, compression);
        assert!(!run_lengths(&bmp).literals.is_empty(), "{color:?} {width}");
        assert!(bmp.data.len() < 2 * bmp.width, "{color:?} {width}: {} bytes", bmp.data.len());
    }
}

#[test]
fn a_row_that_ends_in_a_run_of_two_reads_back() {
    let rows = [vec![0, 1, 2, 3, 4, 4], vec![0, 1, 2, 2, 3, 3], vec![0, 0, 1, 2, 3, 3], vec![5, 5, 5, 5, 6, 6]];
    for (color, compression) in RUN_LENGTHS {
        round_trip(&of_rows(&rows), color, compression);
    }
}

#[test]
fn an_odd_count_of_literals_is_padded_to_a_whole_word() {
    // Nine pixels of 4 bits take 5 bytes, five of 8 bits take 5: both need a byte of padding before the next row.
    for (color, compression, width) in [(ColorFormat::Color16, 2, 9), (ColorFormat::Color256, 1, 5)] {
        let pixels = of_rows(&[(0..width).collect(), (16 - width..16).collect()]);
        let bmp = round_trip(&pixels, color, compression);
        let literals = run_lengths(&bmp).literals;
        assert!(literals.iter().any(|count| count % 2 == 1), "{color:?}: {literals:?}");
    }
}

#[test]
fn mixed_rows_of_every_width_read_back() {
    for (color, compression) in RUN_LENGTHS {
        for width in [1, 2, 3, 4, 5, 6, 7, 13, 64, 255, 256, 257, 600] {
            round_trip(&of_rows(&mixed_rows(width, 7)), color, compression);
        }
    }
}

#[test]
fn run_lengths_with_another_colour_format_are_refused_in_words() {
    let pixels = picture(2, 2, black_and_white);
    for color in [ColorFormat::Bilevel, ColorFormat::High16, ColorFormat::True24] {
        let why = refused(&pixels, BmpChoices { run_lengths: true, color, reduction: Reduction::None });
        assert_eq!(why, "run-length compression takes 16 color or 256 color only", "{color:?}");
    }
}

#[test]
fn a_colour_format_or_reduction_bmp_does_not_offer_is_refused_in_words() {
    let pixels = picture(2, 2, black_and_white);
    for color in [ColorFormat::Gray16, ColorFormat::Gray256] {
        let why = refused(&pixels, BmpChoices { color, ..BmpChoices::default() });
        assert_eq!(why, "BMP does not offer this color format", "{color:?}");
    }
    let why = refused(&pixels, BmpChoices { reduction: Reduction::Diffusion, ..BmpChoices::default() });
    assert_eq!(why, "BMP does not offer this color reduction");
}

#[test]
fn two_writes_of_one_picture_give_the_same_bytes() {
    for (color, pattern, _) in CASES {
        let pixels = picture(17, 13, pattern);
        assert_eq!(written(&pixels, color, false), written(&pixels.clone(), color, false), "{color:?}");
    }
    let pixels = of_rows(&mixed_rows(33, 7));
    for (color, _) in RUN_LENGTHS {
        assert_eq!(written(&pixels, color, true), written(&pixels.clone(), color, true), "{color:?}");
    }
}

/// The file the writer makes, with the reduction a dialog would set.
fn written(pixels: &Pixels, color: ColorFormat, run_lengths: bool) -> Vec<u8> {
    let reduction = match color {
        ColorFormat::Bilevel | ColorFormat::Color16 | ColorFormat::Color256 => Reduction::Adaptive,
        _ => Reduction::None,
    };
    write::bmp(pixels, &BmpChoices { run_lengths, color, reduction }).unwrap()
}

/// The words of a refusal.
fn refused(pixels: &Pixels, choices: BmpChoices) -> String {
    match write::bmp(pixels, &choices) {
        Err(PictureError::Refused(why)) => why,
        other => panic!("{choices:?} was not refused: {:?}", other.map(|file| file.len())),
    }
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

/// A picture whose rows, from the top, hold colours by number. Each number under 256 has a colour of its own.
fn of_rows(rows: &[Vec<u32>]) -> Pixels {
    let rgba = rows.iter().flatten().flat_map(|&n| [byte(n), byte(255 - n), byte(n * 7), 255]).collect();
    let width = u32::try_from(rows[0].len()).unwrap();
    Pixels::new(width, u32::try_from(rows.len()).unwrap(), rgba, (96.0, 96.0)).unwrap()
}

/// Rows that mix long runs, runs of two, different pixels and two colours in turn, in at most 16 colours.
fn mixed_rows(width: u32, height: u32) -> Vec<Vec<u32>> {
    let at = |x: u32, y: u32| match (x / (3 + y) + y) % 4 {
        0 => y % 5,
        1 => (x * 7 + y * 3) % 11,
        2 => 11 + x % 2,
        _ => 13 + x / 2 % 3,
    };
    (0..height).map(|y| (0..width).map(|x| at(x, y)).collect()).collect()
}

fn rgb_of(pixels: &Pixels) -> Vec<Rgb> {
    pixels.rgba().as_chunks::<4>().0.iter().map(|&[r, g, b, _]| [r, g, b]).collect()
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

/// Colours that 5, 6 and 5 bits hold exactly.
fn high_colours(x: u32, y: u32) -> [u8; 4] {
    [level(x * 3 % 32, 31), level(y * 5 % 64, 63), level((x + y) % 32, 31), 255]
}

/// Level `n` of `max` as 8 bits: what a reader makes of a channel of fewer bits.
fn level(n: u32, max: u32) -> u8 {
    byte(n * 255 / max)
}

fn byte(value: u32) -> u8 {
    u8::try_from(value % 256).unwrap()
}

fn u16_at(file: &[u8], at: usize) -> u16 {
    u16::from_le_bytes(file[at..at + 2].try_into().unwrap())
}

fn u32_at(file: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(file[at..at + 4].try_into().unwrap())
}

fn length_at(file: &[u8], at: usize) -> usize {
    usize::try_from(u32_at(file, at)).unwrap()
}

/// The parts of a file, after checking what every file of the writer holds.
fn read(file: &[u8]) -> Bmp {
    assert_eq!(&file[..2], b"BM");
    assert_eq!(length_at(file, 2), file.len(), "the size of the file");
    assert_eq!(u32_at(file, 6), 0, "the two reserved fields");
    assert_eq!(u32_at(file, 14), 40, "the info header");
    assert_eq!(u16_at(file, 26), 1, "planes");
    let height = i32::from_le_bytes(file[22..26].try_into().unwrap());
    assert!(height > 0, "rows from the bottom up");
    let (bits, compression) = (u16_at(file, 28), u32_at(file, 30));
    let mut table_at = 54;
    if compression == 3 {
        assert_eq!(bits, 16);
        assert_eq!([54, 58, 62].map(|at| u32_at(file, at)), [0xF800, 0x07E0, 0x001F], "the masks");
        table_at += 12;
    }
    let used = length_at(file, 46);
    let entries = if bits <= 8 && used == 0 { 1 << bits } else { used };
    let start = length_at(file, 10);
    assert_eq!(start, table_at + 4 * entries, "the pixels follow the masks and the table");
    let table = file[table_at..start].as_chunks::<4>().0.iter().map(|entry| {
        assert_eq!(entry[3], 0, "the reserved byte of a table entry");
        [entry[2], entry[1], entry[0]]
    });
    let data = file[start..].to_vec();
    assert_eq!(length_at(file, 34), data.len(), "the size of the image");
    Bmp { width: length_at(file, 18), height: usize::try_from(height).unwrap(), bits, compression, table: table.collect(), data }
}

/// The colour of each pixel, rows from the top.
fn colours(bmp: &Bmp) -> Vec<Rgb> {
    if matches!(bmp.compression, 1 | 2) {
        return run_lengths(bmp).indices.into_iter().map(|index| bmp.table[usize::from(index)]).collect();
    }
    let stride = (bmp.width * usize::from(bmp.bits)).div_ceil(32) * 4;
    assert_eq!(bmp.data.len(), stride * bmp.height, "rows padded to 4 bytes");
    bmp.data.chunks_exact(stride).rev().flat_map(|row| (0..bmp.width).map(move |x| colour(bmp, row, x))).collect()
}

/// The colour of pixel `x` of an uncompressed row.
fn colour(bmp: &Bmp, row: &[u8], x: usize) -> Rgb {
    match bmp.bits {
        1 | 4 | 8 => {
            let bits = usize::from(bmp.bits);
            let index = (row[x * bits / 8] >> (8 - bits - x * bits % 8)) & (u8::MAX >> (8 - bits));
            bmp.table[usize::from(index)]
        }
        16 => {
            let value = u32::from(u16_at(row, 2 * x));
            [level(value >> 11, 31), level((value >> 5) & 63, 63), level(value & 31, 31)]
        }
        24 => [row[3 * x + 2], row[3 * x + 1], row[3 * x]],
        bits => panic!("{bits} bits a pixel"),
    }
}

/// Writes `pixels` with run lengths and reads them back.
fn round_trip(pixels: &Pixels, color: ColorFormat, compression: u32) -> Bmp {
    let bmp = read(&written(pixels, color, true));
    assert_eq!(bmp.compression, compression, "{color:?}");
    assert_eq!(colours(&bmp), rgb_of(pixels), "{color:?}, {} wide", bmp.width);
    bmp
}

/// Reads run lengths: a count and an index, or for 4 bits two indices used in turn; after a count of 0, a 0 ends a row, a 1 ends the
/// picture, and 3 or more begins that many literal pixels, padded to a whole 16-bit word.
fn run_lengths(bmp: &Bmp) -> Runs {
    let nibbles = bmp.compression == 2;
    assert_eq!(bmp.bits, if nibbles { 4 } else { 8 });
    let (width, height) = (bmp.width, bmp.height);
    let mut runs = Runs { indices: vec![0; width * height], literals: Vec::new() };
    // The file's first row is the bottom one.
    let (mut x, mut row) = (0, 0);
    let mut rest = bmp.data.as_slice();
    loop {
        let (count, value) = (rest[0], rest[1]);
        rest = &rest[2..];
        let pixels = match (count, value) {
            (0, 0) => {
                assert_eq!(x, width, "a row ends short");
                (x, row) = (0, row + 1);
                continue;
            }
            (0, 1) => break,
            (0, 2) => panic!("a jump over pixels"),
            (0, _) => {
                let (pixels, after) = literal(rest, value, nibbles);
                rest = after;
                runs.literals.push(pixels.len());
                pixels
            }
            _ => run(count, value, nibbles),
        };
        assert!(row < height && x + pixels.len() <= width, "a run past the end of a row");
        let start = (height - 1 - row) * width + x;
        runs.indices[start..start + pixels.len()].copy_from_slice(&pixels);
        x += pixels.len();
    }
    assert!(rest.is_empty(), "bytes after the end of the picture");
    assert!((row, x) == (height, 0) || (row + 1, x) == (height, width), "the picture ends short at row {row}, pixel {x}");
    runs
}

/// The pixels of a run.
fn run(count: u8, value: u8, nibbles: bool) -> Vec<u8> {
    let pair = if nibbles { [value >> 4, value & 15] } else { [value, value] };
    pair.into_iter().cycle().take(usize::from(count)).collect()
}

/// The pixels of a literal run, and what follows its padding.
fn literal(data: &[u8], count: u8, nibbles: bool) -> (Vec<u8>, &[u8]) {
    let count = usize::from(count);
    if nibbles {
        let bytes = count.div_ceil(2);
        let pixels = data[..bytes].iter().flat_map(|&two| [two >> 4, two & 15]).take(count).collect();
        (pixels, &data[bytes + bytes % 2..])
    } else {
        (data[..count].to_vec(), &data[count + count % 2..])
    }
}
