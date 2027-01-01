//! Bitmaps stored as run lengths (`BI_RLE8`, `BI_RLE4`): runs, pixels as they are, the three escapes, and hostile ones.

use diacraft_picture::write::bmp;
use diacraft_picture::{BmpChoices, ColorFormat, Pixels, Reduction};

use super::super::{bmp_is_read, decode_bmp};

const VECTOR: &[u8] = include_bytes!("vectors/bmp_rle8.bmp");

/// The colors of the table of the bitmaps made here: black, red, green and blue.
const COLORS: [[u8; 3]; 4] = [[0, 0, 0], [255, 0, 0], [0, 255, 0], [0, 0, 255]];

/// A bitmap of `bits` a pixel stored as `data` in `compression`, its table the four colors.
fn file(width: u32, height: i32, bits: u16, compression: u32, data: &[u8]) -> Vec<u8> {
    let start = 54 + 4 * COLORS.len();
    let mut out = b"BM".to_vec();
    out.extend(u32::try_from(start + data.len()).expect("a small file").to_le_bytes());
    out.extend([0; 4]);
    out.extend(u32::try_from(start).expect("small").to_le_bytes());
    out.extend(40u32.to_le_bytes());
    out.extend(width.to_le_bytes());
    out.extend(height.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(bits.to_le_bytes());
    out.extend(compression.to_le_bytes());
    // The size of the data, which is not read, and two resolutions.
    out.extend([0; 12]);
    out.extend(u32::try_from(COLORS.len()).expect("four").to_le_bytes());
    out.extend([0; 4]);
    out.extend(COLORS.iter().flat_map(|&[r, g, b]| [b, g, r, 0]));
    out.extend_from_slice(data);
    out
}

/// The numbers in the color table of the pixels of the bitmap, the top row first.
fn numbers(bytes: &[u8]) -> Vec<Vec<usize>> {
    let raw = decode_bmp(bytes, None).unwrap_or_else(|why| panic!("{why}"));
    let number = |pixel: &[u8; 4]| COLORS.iter().position(|c| pixel[..3] == c[..] && pixel[3] == 255).expect("a color of the table");
    let row = |row: &[u8]| row.as_chunks::<4>().0.iter().map(number).collect();
    raw.rgba.chunks_exact(raw.width as usize * 4).map(row).collect()
}

fn refusal(bytes: &[u8]) -> String {
    decode_bmp(bytes, None).err().expect("refused")
}

#[test]
fn the_vector_of_8_bits_is_drawn() {
    let raw = decode_bmp(VECTOR, None).unwrap_or_else(|why| panic!("{why}"));
    assert_eq!((raw.width, raw.height), (240, 120));
    let seen = raw.rgba.as_chunks::<4>().0;
    for (x, y, wanted) in [(30, 20, [192, 0, 0]), (173, 68, [32, 80, 192]), (30, 100, [255, 222, 137])] {
        let pixel = seen[y * 240 + x];
        assert!(pixel[3] == 255 && pixel.iter().zip(wanted).all(|(a, b): (&u8, u8)| a.abs_diff(b) <= 6), "{x} {y}: {pixel:?}");
    }
    assert!(bmp_is_read(VECTOR));
}

#[test]
fn runs_literals_and_ends_of_lines_of_8_bits() {
    #[rustfmt::skip]
    let data = [
        3, 1, 3, 2, 0, 0, // the bottom row: two runs
        0, 3, 3, 1, 2, 0, 3, 0, 0, 0, // three pixels as they are and a byte to fill, then a run
        0, 2, 2, 0, 2, 3, 0, 0, // two pixels left out, then a run
        200, 1, 0, 1, // a run past the end of the row, then the end of the picture
    ];
    let wanted = [vec![1; 6], vec![0, 0, 3, 3, 0, 0], vec![3, 1, 2, 0, 0, 0], vec![1, 1, 1, 2, 2, 2]];
    assert_eq!(numbers(&file(6, 4, 8, 1, &data)), wanted);
}

#[test]
fn a_move_leaves_the_pixels_that_it_passes_at_the_first_color() {
    // Right and up from the bottom left, then a move past the last row: the run after it is nowhere.
    let data = [0, 2, 1, 2, 2, 3, 0, 2, 0, 200, 4, 1, 0, 1];
    assert_eq!(numbers(&file(4, 4, 8, 1, &data)), [vec![0; 4], vec![0, 3, 3, 0], vec![0; 4], vec![0; 4]]);
}

#[test]
fn runs_and_literals_of_4_bits_take_the_two_halves_in_turn() {
    #[rustfmt::skip]
    let data = [
        5, 0x12, 0, 0,
        0, 5, 0x30, 0x12, 0x30, 0x00, 0, 0, // five pixels in three bytes and one to fill
        0, 1,
    ];
    assert_eq!(numbers(&file(5, 2, 4, 2, &data)), [vec![3, 0, 1, 2, 3], vec![1, 2, 1, 2, 1]]);
}

#[test]
fn what_lies_past_the_last_row_is_not_read_and_the_end_mark_may_be_left_out_there() {
    let wanted = [vec![2, 2], vec![1, 1]];
    for data in [&[2, 1, 0, 0, 2, 2][..], &[2, 1, 0, 0, 2, 2, 0, 0, 2, 3, 0, 1], &[2, 1, 0, 0, 2, 2, 0, 0, 9]] {
        assert_eq!(numbers(&file(2, 2, 8, 1, data)), wanted, "{data:?}");
    }
}

#[test]
fn data_that_ends_before_the_picture_is_complete_is_cut_short() {
    for (name, data) in [
        ("nothing", &[][..]),
        ("half a pair", &[2]),
        ("no end mark after the first row", &[2, 1, 0, 0]),
        ("no end mark in the last row", &[2, 1, 0, 0, 1, 2]),
        ("a move without its second byte", &[0, 2, 1]),
        ("pixels as they are without all of them", &[0, 4, 1, 1]),
    ] {
        assert_eq!(refusal(&file(2, 2, 8, 1, data)), "a BMP that is cut short", "{name}");
    }
    for length in 0..VECTOR.len() {
        if let Ok(raw) = decode_bmp(&VECTOR[..length], None) {
            assert_eq!(raw.rgba.len(), 240 * 120 * 4, "cut at {length}");
        }
    }
}

#[test]
fn a_top_down_one_and_one_of_other_bits_are_refused_in_words() {
    let end = [0, 1];
    assert_eq!(refusal(&file(2, -2, 8, 1, &end)), "a top-down BMP of run lengths");
    assert!(!bmp_is_read(&file(2, -2, 8, 1, &end)));
    assert_eq!(refusal(&file(2, 2, 4, 1, &end)), "a BMP of 4 bits and compression 1");
    assert_eq!(refusal(&file(2, 2, 8, 2, &end)), "a BMP of 8 bits and compression 2");
    // Where the data would start is past the file.
    let mut cut = file(2, 2, 8, 1, &end);
    cut[10] = 200;
    assert_eq!(refusal(&cut), "a BMP that is cut short");
    assert!(!bmp_is_read(&cut));
}

#[test]
fn what_diacraft_s_own_export_writes_reads_back_the_same() {
    // Runs, pixels that differ from their neighbors, and rows of an odd width.
    let (width, height) = (301u32, 7u32);
    let wanted: Vec<u8> = (0..width * height)
        .flat_map(|i| {
            let (x, y) = (i % width, i / width);
            let color = if x < 40 { 1 } else { (x * 7 + y) % 4 };
            let [r, g, b] = COLORS[color as usize];
            [r, g, b, 255]
        })
        .collect();
    let picture = Pixels::new(width, height, wanted.clone(), (96.0, 96.0)).expect("a picture");
    for color in [ColorFormat::Color16, ColorFormat::Color256] {
        let choices = BmpChoices { run_lengths: true, color, reduction: Reduction::None };
        let written = bmp(&picture, &choices).expect("written");
        assert_eq!(written[30], if color == ColorFormat::Color16 { 2 } else { 1 });
        let raw = decode_bmp(&written, None).unwrap_or_else(|why| panic!("{color:?}: {why}"));
        assert!(raw.rgba == wanted, "{color:?}");
    }
}
