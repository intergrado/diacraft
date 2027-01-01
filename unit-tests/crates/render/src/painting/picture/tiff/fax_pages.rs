//! Pages in Group 3, Group 4 and Modified Huffman: what DiaCraft writes, what a scanner or a fax server writes, and hostile ones.

use diacraft_picture::write::tiff;
use diacraft_picture::{ColorFormat, Pixels, Reduction, TiffChoices, TiffCompression};

use super::build::{Value, at, file, pixels, refusal, strips};

const G3: &[u8] = include_bytes!("vectors/bw_g3.tif");
const G4: &[u8] = include_bytes!("vectors/bw_g4.tif");
const HUFF: &[u8] = include_bytes!("vectors/bw_huff.tif");

const WAYS: [(TiffCompression, u16); 3] = [(TiffCompression::ModifiedHuffman, 2), (TiffCompression::Group3, 3), (TiffCompression::Group4, 4)];
const BLACK: [u8; 4] = [0, 0, 0, 255];
const WHITE: [u8; 4] = [255, 255, 255, 255];

/// A page of bits: black where the pattern says, with long runs and whole rows of one color.
fn pattern(width: u32, height: u32) -> Vec<[u8; 4]> {
    let black = |x: u32, y: u32| match y % 11 {
        0 => false,
        5 => true,
        _ => (x / (3 + y % 5) + y / 4).is_multiple_of(2),
    };
    (0..height).flat_map(|y| (0..width).map(move |x| if black(x, y) { BLACK } else { WHITE })).collect()
}

/// The TIFF DiaCraft's own export writes of `wanted` in `compression`: bits of white is zero.
fn written(width: u32, height: u32, wanted: &[[u8; 4]], compression: TiffCompression) -> Vec<u8> {
    let picture = Pixels::new(width, height, wanted.concat(), (96.0, 96.0)).expect("a picture");
    let choices = TiffChoices { compression, color: ColorFormat::Bilevel, reduction: Reduction::None };
    tiff(&picture, &choices).expect("written")
}

/// A fax page of one bit of `data` pieces, with the photometric and compression given and `extra` fields.
fn page(size: (u32, u32), compression: u16, photometric: u16, rows: u32, data: &[&[u8]], extra: Vec<(u16, Value)>) -> Vec<u8> {
    let mut fields = vec![
        (256, Value::Long(vec![size.0])),
        (257, Value::Long(vec![size.1])),
        (258, Value::Short(vec![1])),
        (259, Value::Short(vec![compression])),
        (262, Value::Short(vec![photometric])),
        (278, Value::Long(vec![rows])),
    ];
    fields.extend(extra);
    file(fields, data, false)
}

/// The bytes of a stream of bits written as `0` and `1`, the first bit the highest, spaces passed over.
fn bits(text: &str) -> Vec<u8> {
    let ones: Vec<u8> = text.chars().filter(|c| *c != ' ').map(|c| u8::from(c == '1')).collect();
    ones.chunks(8).map(|byte| byte.iter().enumerate().fold(0, |all, (i, bit)| all | bit << (7 - i))).collect()
}

fn black_in(pixels: &[[u8; 4]], (x0, y0): (usize, usize), (x1, y1): (usize, usize)) -> usize {
    (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))).filter(|&(x, y)| at(pixels, 240, x, y) == BLACK).count()
}

#[test]
fn the_three_fax_vectors_draw_the_same_page() {
    let first = pixels(G4);
    for (name, bytes) in [("group 3", G3), ("modified huffman", HUFF)] {
        assert_eq!(pixels(bytes), first, "{name}");
    }
    // The red box is nearly all black, the sand ground nearly all white.
    assert_eq!(black_in(&first, (0, 0), (120, 60)), 5_608);
    assert_eq!(black_in(&first, (0, 70), (100, 120)), 632);
    assert_eq!(black_in(&first, (160, 50), (190, 80)), 627);
    let row: Vec<u8> = (0..16).map(|x| at(&first, 240, x, 30)[0]).collect();
    assert_eq!(row, [0, 0, 0, 255, 0, 0, 255, 0, 0, 0, 0, 255, 0, 0, 0, 255]);
}

#[test]
fn what_diacraft_writes_in_fax_compression_reads_back() {
    // 100 pixels are 13 bytes a row and 630 rows a strip: three strips, the last shorter. 6,000 pixels hold runs that need make-up codes.
    for (width, height) in [(100, 1_500), (6_000, 12), (1, 1), (7, 9), (8, 8), (17, 3)] {
        let wanted = pattern(width, height);
        for (compression, _) in WAYS {
            let seen = pixels(&written(width, height, &wanted, compression));
            assert!(seen == wanted, "{compression:?} at {width} by {height}");
        }
    }
}

#[test]
fn black_is_zero_is_the_opposite_of_white_is_zero() {
    let wanted = pattern(40, 6);
    let inverse: Vec<[u8; 4]> = wanted.iter().map(|&p| if p == BLACK { WHITE } else { BLACK }).collect();
    for (compression, code) in WAYS {
        let data = strips(&written(40, 6, &wanted, compression));
        let pieces: Vec<&[u8]> = data.iter().map(Vec::as_slice).collect();
        assert_eq!(pixels(&page((40, 6), code, 0, 6, &pieces, Vec::new())), wanted, "{compression:?}");
        assert_eq!(pixels(&page((40, 6), code, 1, 6, &pieces, Vec::new())), inverse, "{compression:?}");
    }
}

#[test]
fn bits_in_reverse_order_are_turned() {
    let straight = pixels(G4);
    for (vector, code) in [(HUFF, 2u16), (G3, 3), (G4, 4)] {
        let turned: Vec<Vec<u8>> = strips(vector).iter().map(|s| s.iter().map(|b| b.reverse_bits()).collect()).collect();
        let pieces: Vec<&[u8]> = turned.iter().map(Vec::as_slice).collect();
        let reversed = page((240, 120), code, 1, 120, &pieces, vec![(266, Value::Short(vec![2]))]);
        assert_eq!(pixels(&reversed), straight, "compression {code}");
    }
    let odd = page((8, 1), 2, 0, 1, &[&[0]], vec![(266, Value::Short(vec![3]))]);
    assert!(refusal(&odd).contains("in a bit order that DiaCraft does not read"), "{}", refusal(&odd));
}

#[test]
fn group_3_with_fill_bits_is_read_and_two_dimensions_are_named() {
    // Two rows of 16 pixels: 4 white, 4 black, 8 white. Each begins with an end of line, the first after fill bits.
    let row = "1011 011 10011";
    let data = bits(&format!("0000 000000000001 {row} 00000 000000000001 {row}"));
    let white = WHITE;
    let line: Vec<[u8; 4]> = [[white; 4].as_slice(), &[BLACK; 4], &[white; 8]].concat();
    let both = [line.clone(), line].concat();
    for options in [vec![], vec![(292, Value::Long(vec![4]))]] {
        assert_eq!(pixels(&page((16, 2), 3, 0, 2, &[&data], options)), both);
    }
    for (option, words) in [(1, "two-dimensional"), (2, "uncompressed mode"), (5, "two-dimensional")] {
        let why = refusal(&page((16, 2), 3, 0, 2, &[&data], vec![(292, Value::Long(vec![option]))]));
        assert!(why.contains(words), "{option}: {why}");
    }
    let why = refusal(&page((16, 2), 4, 0, 2, &[&data], vec![(293, Value::Long(vec![2]))]));
    assert!(why.contains("uncompressed mode"), "{why}");
}

#[test]
fn a_run_past_the_end_of_a_row_is_refused() {
    // 4 white, 4 black and 16 white, in a row of 16.
    let data = bits("1011 011 101010");
    let why = refusal(&page((16, 1), 2, 0, 1, &[&data], Vec::new()));
    assert!(why.contains("does not decode"), "{why}");
}

#[test]
fn a_strip_that_ends_early_is_refused() {
    let wanted = pattern(64, 40);
    for (compression, code) in WAYS {
        let data = strips(&written(64, 40, &wanted, compression)).remove(0);
        let short = page((64, 40), code, 0, 40, &[&data[..data.len() / 2]], Vec::new());
        let why = refusal(&short);
        assert!(why.contains("ends before its last pixel") || why.contains("does not decode"), "{compression:?}: {why}");
    }
}

#[test]
fn a_strip_cut_at_any_byte_is_refused_or_holds_the_whole_page() {
    let wanted = pattern(48, 12);
    for (compression, code) in WAYS {
        let data = strips(&written(48, 12, &wanted, compression)).remove(0);
        // Group 4 ends with a mark of 3 bytes that a page of all its rows does not need.
        for length in 0..=data.len() {
            let cut = page((48, 12), code, 0, 12, &[&data[..length]], Vec::new());
            if let Ok(decoded) = super::super::decode_tiff(&cut, None) {
                assert!(decoded.rgba == wanted.concat(), "{compression:?} cut at {length}: pixels of its own");
            }
        }
        assert_eq!(pixels(&page((48, 12), code, 0, 12, &[&data], Vec::new())), wanted, "{compression:?}");
    }
}

#[test]
fn a_few_bytes_for_a_page_of_the_most_pixels_are_refused() {
    for (_, code) in WAYS {
        let bytes = page((8_192, 8_192), code, 0, 8_192, &[&[0x00, 0x10]], Vec::new());
        let why = refusal(&bytes);
        assert!(why.contains("a TIFF"), "{why}");
    }
}

#[test]
fn group_4_that_does_not_advance_is_refused() {
    // Vertical modes of one pixel to the left, over and over: the second goes back over the first.
    let data = bits(&"010".repeat(40_000));
    let why = refusal(&page((64, 4), 4, 0, 4, &[&data], Vec::new()));
    assert!(why.contains("does not decode"), "{why}");
}

#[test]
fn many_strips_over_the_same_bytes_are_refused() {
    // Each of 20,000 strips of one row lies over the same 40,000 bytes of fill, which no code follows.
    let data = vec![0u8; 40_000];
    let entries = vec![
        (256, Value::Long(vec![8])),
        (257, Value::Long(vec![20_000])),
        (258, Value::Short(vec![1])),
        (259, Value::Short(vec![3])),
        (262, Value::Short(vec![0])),
        (278, Value::Long(vec![1])),
        (273, Value::Long(vec![8; 20_000])),
        (279, Value::Long(vec![40_000; 20_000])),
    ];
    let bytes = file(entries, &[&data], false);
    assert!(refusal(&bytes).contains("a TIFF"));
}

#[test]
fn a_fax_page_in_tiles_is_drawn_whole() {
    let wanted = pattern(40, 40);
    let tile = |tx: u32, ty: u32| {
        let part: Vec<[u8; 4]> = (0..16)
            .flat_map(|y| (0..16).map(move |x| (tx * 16 + x, ty * 16 + y)))
            .map(|(x, y)| if x < 40 && y < 40 { wanted[(y * 40 + x) as usize] } else { WHITE })
            .collect();
        strips(&written(16, 16, &part, TiffCompression::Group4)).remove(0)
    };
    let tiles: Vec<Vec<u8>> = (0..3).flat_map(|ty| (0..3).map(move |tx| (tx, ty))).map(|(tx, ty)| tile(tx, ty)).collect();
    let pieces: Vec<&[u8]> = tiles.iter().map(Vec::as_slice).collect();
    let fields = vec![
        (256, Value::Long(vec![40])),
        (257, Value::Long(vec![40])),
        (258, Value::Short(vec![1])),
        (259, Value::Short(vec![4])),
        (262, Value::Short(vec![0])),
        (322, Value::Long(vec![16])),
        (323, Value::Long(vec![16])),
    ];
    assert_eq!(pixels(&file(fields, &pieces, true)), wanted);
}
