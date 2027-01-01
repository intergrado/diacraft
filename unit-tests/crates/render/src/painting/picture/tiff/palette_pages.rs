//! Pages of colors from a palette: each depth, a map of 16-bit values and one of 8-bit values, and maps that do not serve.

use super::build::{Value, at, close, file, pixels, refusal};

const VECTOR: &[u8] = include_bytes!("vectors/pal_lzw.tif");

/// A page of `width` by 1 pixels of palette places of `bits` bits, packed in `data`, with the color map given.
fn page(width: u32, bits: u16, data: &[u8], map: Option<Vec<u16>>, samples: u16) -> Vec<u8> {
    let mut fields = vec![
        (256, Value::Long(vec![width])),
        (257, Value::Long(vec![1])),
        (258, Value::Short(vec![bits; usize::from(samples)])),
        (259, Value::Short(vec![1])),
        (262, Value::Short(vec![3])),
        (277, Value::Short(vec![samples])),
        (278, Value::Long(vec![1])),
    ];
    if let Some(map) = map {
        fields.push((320, Value::Short(map)));
    }
    file(fields, &[data], false)
}

/// A color map of `colors` colors, red, green and blue in turn, color `i` of the three values `of(i)`.
fn map(colors: usize, of: impl Fn(u16) -> [u16; 3]) -> Vec<u16> {
    (0..3).flat_map(|channel| (0..colors).map(move |i| (channel, i))).map(|(channel, i)| of(u16::try_from(i).expect("small"))[channel]).collect()
}

#[test]
fn the_palette_vector_is_drawn_in_its_colors() {
    let seen = pixels(VECTOR);
    for (x, y, wanted) in [(30, 20, [192, 0, 0]), (173, 68, [32, 80, 192]), (30, 100, [255, 222, 137])] {
        assert!(close(at(&seen, 240, x, y), wanted, 0), "{x} {y}: {:?}", at(&seen, 240, x, y));
    }
}

#[test]
fn each_depth_takes_the_high_byte_of_the_map() {
    // The high byte counts, the low one not: color `i` is (i, 2i, 255 - i) with low bytes of its own.
    let color = |i: u16| [i << 8 | 0xCD, (2 * i) << 8 | 0x12, (255 - i) << 8 | 0xEF];
    for (bits, data, places) in [
        (1, vec![0b1001_0000], vec![1, 0, 0, 1]),
        (2, vec![0b00_01_10_11, 0b11_00_00_00], vec![0, 1, 2, 3, 3]),
        (4, vec![0x1F, 0xA0], vec![1, 15, 10]),
        (8, vec![0, 255, 7, 128], vec![0, 255, 7, 128]),
    ] {
        let colors = 1usize << bits;
        let width = u32::try_from(places.len()).expect("small");
        let seen = pixels(&page(width, bits, &data, Some(map(colors, color)), 1));
        let wanted: Vec<[u8; 4]> =
            places.iter().map(|&i| [color(i)[0], color(i)[1], color(i)[2]].map(|v| v.to_be_bytes()[0])).map(|[r, g, b]| [r, g, b, 255]).collect();
        assert_eq!(seen, wanted, "{bits} bits");
    }
}

#[test]
fn a_map_of_8_bit_values_is_taken_as_it_is() {
    let seen = pixels(&page(2, 8, &[1, 0], Some(map(256, |i| [10 + i % 100, 20 + i % 100, 30 + i % 100])), 1));
    assert_eq!(seen, [[11, 21, 31, 255], [10, 20, 30, 255]]);
    // One value of 256 or more, and the map is of 16-bit values.
    let seen = pixels(&page(2, 8, &[1, 0], Some(map(256, |i| [10 + i % 100, if i == 7 { 256 } else { 20 }, 0])), 1));
    assert_eq!(seen, [[0, 0, 0, 255], [0, 0, 0, 255]]);
}

#[test]
fn a_map_that_is_missing_or_short_is_refused() {
    let why = refusal(&page(2, 8, &[1, 0], None, 1));
    assert!(why.contains("a TIFF of a color palette without a color map"), "{why}");
    let mut short = map(256, |i| [i << 8; 3]);
    short.pop();
    let why = refusal(&page(2, 8, &[1, 0], Some(short), 1));
    assert!(why.contains("color map is too short"), "{why}");
}

#[test]
fn a_palette_of_more_bits_or_samples_is_refused() {
    for bytes in [page(2, 16, &[0; 4], Some(map(4, |_| [0; 3])), 1), page(2, 8, &[0; 4], Some(map(256, |_| [0; 3])), 2)] {
        let why = refusal(&bytes);
        assert!(why.contains("not one place of 1, 2, 4 or 8 bits"), "{why}");
    }
}

#[test]
fn a_directory_that_says_twice_what_its_colors_are_is_refused() {
    // Each of these would be a place where the decoder is shown another value, looked through at every read.
    let mut fields = vec![
        (256, Value::Long(vec![1])),
        (257, Value::Long(vec![1])),
        (258, Value::Short(vec![8])),
        (278, Value::Long(vec![1])),
        (320, Value::Short(map(256, |_| [0; 3]))),
    ];
    fields.extend((0..2_000).map(|_| (262, Value::Short(vec![3]))));
    let why = refusal(&file(fields, &[&[0]], false));
    assert!(why.contains("a TIFF that does not read"), "{why}");
}

#[test]
fn a_palette_page_cut_at_any_byte_is_refused_or_holds_the_whole_picture() {
    let whole = pixels(VECTOR);
    for length in 0..VECTOR.len() {
        if let Ok(decoded) = super::super::decode_tiff(&VECTOR[..length], None) {
            assert!(decoded.rgba == whole.concat(), "cut at {length}: pixels of its own");
        }
    }
}
