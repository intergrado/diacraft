//! Pages of JPEG pieces (compression 7): strips and tiles with and without tables of their own, which components are turned, and hostile ones.

use jpeg_encoder::{ColorType, Encoder, SamplingFactor};

use super::build::{Value, at, close, file, pixels, refusal};

const RGB_VECTOR: &[u8] = include_bytes!("vectors/rgb_jpeg.tif");
const GRAY_VECTOR: &[u8] = include_bytes!("vectors/gray_jpeg.tif");

const RED: [u8; 3] = [200, 30, 20];
const BLUE: [u8; 3] = [20, 40, 200];

/// The samples of a picture of `width` by `height` pixels, red on the left of `width / 2` and blue on its right.
fn halves(width: u16, height: u16) -> Vec<u8> {
    (0..height).flat_map(|_| (0..width).flat_map(|x| if x < width / 2 { RED } else { BLUE })).collect()
}

/// A JPEG of `data`, at the best quality and without the chroma halved, the components what `color` makes of the samples.
fn jpeg(color: ColorType, data: &[u8], width: u16, height: u16, sampling: SamplingFactor) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = Encoder::new(&mut out, 100);
    encoder.set_sampling_factor(sampling);
    encoder.encode(data, width, height, color).expect("encoded");
    out
}

/// The segments of `jpeg` up to the scan, each with its marker, and the rest from the scan on.
fn segments(jpeg: &[u8]) -> (Vec<Vec<u8>>, Vec<u8>) {
    let (mut at, mut found) = (2, Vec::new());
    while jpeg[at + 1] != 0xDA {
        let length = usize::from(u16::from_be_bytes([jpeg[at + 2], jpeg[at + 3]]));
        found.push(jpeg[at..at + 2 + length].to_vec());
        at += 2 + length;
    }
    (found, jpeg[at..].to_vec())
}

/// `jpeg` without the segments that `keep` turns down, `first` put at the start.
fn rewritten(jpeg: &[u8], first: &[u8], keep: impl Fn(u8) -> bool) -> Vec<u8> {
    let (found, scan) = segments(jpeg);
    let mut out = vec![0xFF, 0xD8];
    out.extend_from_slice(first);
    found.iter().filter(|s| keep(s[1])).for_each(|s| out.extend_from_slice(s));
    out.extend(scan);
    out
}

/// The quantization and code tables of `jpeg` as tag 347 holds them, and `jpeg` without them.
fn split(jpeg: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let table = |marker| marker == 0xDB || marker == 0xC4;
    let (found, _) = segments(jpeg);
    let mut tables = vec![0xFF, 0xD8];
    found.iter().filter(|s| table(s[1])).for_each(|s| tables.extend_from_slice(s));
    tables.extend([0xFF, 0xD9]);
    (tables, rewritten(jpeg, &[], |marker| !table(marker)))
}

/// A page of JPEG `pieces` of 8-bit samples: strips of `rows` rows, or tiles of `tile` pixels, with tables when given.
fn page(size: (u32, u32), photometric: u16, samples: u16, tile: Option<(u32, u32)>, rows: u32, tables: Option<Vec<u8>>, pieces: &[&[u8]]) -> Vec<u8> {
    let mut fields = vec![
        (256, Value::Long(vec![size.0])),
        (257, Value::Long(vec![size.1])),
        (258, Value::Short(vec![8; usize::from(samples)])),
        (259, Value::Short(vec![7])),
        (262, Value::Short(vec![photometric])),
        (277, Value::Short(vec![samples])),
    ];
    match tile {
        Some((across, down)) => fields.extend([(322, Value::Long(vec![across])), (323, Value::Long(vec![down]))]),
        None => fields.push((278, Value::Long(vec![rows]))),
    }
    if let Some(tables) = tables {
        fields.push((347, Value::Bytes(tables)));
    }
    file(fields, pieces, tile.is_some())
}

/// The page of 16 by 8 pixels of one piece.
fn small(photometric: u16, piece: &[u8]) -> Vec<u8> {
    page((16, 8), photometric, 3, None, 8, None, &[piece])
}

fn assert_halves(bytes: &[u8], by: u8) {
    let seen = pixels(bytes);
    for (x, wanted) in [(3, RED), (12, BLUE)] {
        assert!(close(at(&seen, 16, x, 3), wanted, by), "{x}: {:?}", at(&seen, 16, x, 3));
    }
}

#[test]
fn the_jpeg_vectors_are_drawn() {
    let rgb = pixels(RGB_VECTOR);
    for (x, y, wanted) in [(30, 20, [192, 0, 0]), (173, 68, [32, 80, 192]), (30, 100, [255, 222, 137])] {
        assert!(close(at(&rgb, 240, x, y), wanted, 6), "{x} {y}: {:?}", at(&rgb, 240, x, y));
    }
    let gray = pixels(GRAY_VECTOR);
    for (x, y, value) in [(30, 20, 57), (173, 68, 78), (30, 100, 222)] {
        assert!(close(at(&gray, 240, x, y), [value; 3], 6), "{x} {y}: {:?}", at(&gray, 240, x, y));
    }
}

#[test]
fn components_of_rgb_are_not_turned_from_ycbcr() {
    // The encoder takes these samples as they are, and every decoder takes three components for YCbCr unless told otherwise.
    let piece = jpeg(ColorType::Ycbcr, &halves(16, 8), 16, 8, SamplingFactor::F_1_1);
    assert_halves(&small(2, &piece), 4);
    // A stream that calls itself RGB is drawn the same.
    let adobe = [0xFF, 0xEE, 0x00, 0x0E, b'A', b'd', b'o', b'b', b'e', 0, 100, 0, 0, 0, 0, 0];
    assert_halves(&small(2, &rewritten(&piece, &adobe, |marker| marker != 0xE0)), 4);
}

#[test]
fn components_of_ycbcr_are_turned() {
    for sampling in [SamplingFactor::F_1_1, SamplingFactor::F_2_2] {
        let piece = jpeg(ColorType::Rgb, &halves(16, 16), 16, 16, sampling);
        let bytes = page((16, 16), 6, 3, None, 16, None, &[&piece]);
        assert_halves(&bytes, 6);
        // Whatever the stream says of itself: an Adobe mark for RGB and no JFIF header.
        let adobe = [0xFF, 0xEE, 0x00, 0x0E, b'A', b'd', b'o', b'b', b'e', 0, 100, 0, 0, 0, 0, 0];
        let called_rgb = rewritten(&piece, &adobe, |marker| marker != 0xE0);
        assert_halves(&page((16, 16), 6, 3, None, 16, None, &[&called_rgb]), 6);
    }
}

#[test]
fn gray_under_white_is_zero_is_inverted() {
    let piece = jpeg(ColorType::Luma, &[40; 64], 8, 8, SamplingFactor::F_1_1);
    for (photometric, value) in [(1, 40), (0, 215)] {
        let seen = pixels(&page((8, 8), photometric, 1, None, 8, None, &[&piece]));
        assert!(close(seen[0], [value; 3], 2), "{photometric}: {:?}", seen[0]);
    }
}

#[test]
fn strips_and_tiles_share_the_tables_of_tag_347() {
    let whole = |width, height| jpeg(ColorType::Rgb, &halves(width, height), width, height, SamplingFactor::F_1_1);
    // Two strips of 8 rows and a last one of 4.
    let (tables, strip) = split(&whole(16, 8));
    let (_, last) = split(&whole(16, 4));
    let strips = page((16, 20), 6, 3, None, 8, Some(tables), &[&strip, &strip, &last]);
    let seen = pixels(&strips);
    for y in [0, 9, 19] {
        assert!(close(at(&seen, 16, 3, y), RED, 6) && close(at(&seen, 16, 12, y), BLUE, 6), "row {y}");
    }
    // A page of 40 by 24 pixels in tiles of 16: the tiles at its right and lower edge are cut.
    let (tables, tile) = split(&jpeg(ColorType::Rgb, &halves(16, 16), 16, 16, SamplingFactor::F_1_1));
    let tiles: Vec<&[u8]> = vec![&tile; 6];
    let seen = pixels(&page((40, 24), 6, 3, Some((16, 16)), 0, Some(tables), &tiles));
    for (x, y, wanted) in [(3, 3, RED), (12, 3, BLUE), (19, 3, RED), (35, 20, RED), (3, 20, RED), (12, 20, BLUE)] {
        assert!(close(at(&seen, 40, x, y), wanted, 6), "{x} {y}: {:?}", at(&seen, 40, x, y));
    }
}

#[test]
fn a_piece_that_says_a_size_of_its_own_is_refused_before_any_buffer() {
    let mut huge = jpeg(ColorType::Rgb, &halves(16, 8), 16, 8, SamplingFactor::F_1_1);
    let frame = huge.windows(2).position(|w| w == [0xFF, 0xC0]).expect("a frame header");
    huge[frame + 5..frame + 9].copy_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF]);
    let why = refusal(&small(6, &huge));
    assert!(why.contains("of 65535 by 65535 pixels in a piece of 16 by 8"), "{why}");
    // A smaller one does not fill its piece.
    let why = refusal(&small(6, &jpeg(ColorType::Rgb, &halves(8, 8), 8, 8, SamplingFactor::F_1_1)));
    assert!(why.contains("of 8 by 8 pixels in a piece of 16 by 8"), "{why}");
}

#[test]
fn pieces_and_tables_that_are_no_jpeg_are_refused() {
    let piece = jpeg(ColorType::Rgb, &halves(16, 8), 16, 8, SamplingFactor::F_1_1);
    let (tables, bare) = split(&piece);
    for (name, bytes) in [
        ("a piece without its start", small(6, &piece[2..])),
        ("tables without their start", page((16, 8), 6, 3, None, 8, Some(tables[2..].to_vec()), &[&bare])),
        ("tables without their end", page((16, 8), 6, 3, None, 8, Some(tables[..tables.len() - 2].to_vec()), &[&bare])),
        ("tables too long", page((16, 8), 6, 3, None, 8, Some([&tables[..2], &[0; 70_000], &[0xFF, 0xD9]].concat()), &[&bare])),
        ("a gray piece for three samples", small(6, &jpeg(ColorType::Luma, &[0; 128], 16, 8, SamplingFactor::F_1_1))),
        ("an empty piece", small(6, &[])),
    ] {
        let why = refusal(&bytes);
        assert!(why.contains("a TIFF with JPEG compression"), "{name}: {why}");
    }
}

#[test]
fn the_old_way_of_jpeg_and_four_components_are_refused() {
    let piece = jpeg(ColorType::Cmyk, &[0; 16 * 8 * 4], 16, 8, SamplingFactor::F_1_1);
    let why = refusal(&page((16, 8), 5, 4, None, 8, None, &[&piece]));
    assert!(why.contains("a TIFF of CMYK colors with JPEG compression"), "{why}");
    let old = file(
        vec![
            (256, Value::Long(vec![16])),
            (257, Value::Long(vec![8])),
            (258, Value::Short(vec![8, 8, 8])),
            (259, Value::Short(vec![6])),
            (262, Value::Short(vec![6])),
            (277, Value::Short(vec![3])),
            (278, Value::Long(vec![8])),
        ],
        &[&piece],
        false,
    );
    assert!(refusal(&old).contains("a TIFF with JPEG compression"));
}

#[test]
fn pieces_much_larger_than_their_page_are_refused_before_they_are_decoded() {
    let mut piece = jpeg(ColorType::Luma, &[40; 64], 8, 8, SamplingFactor::F_1_1);
    let frame = piece.windows(2).position(|w| w == [0xFF, 0xC0]).expect("a frame header");
    // A tile of 4096 by 2048 pixels, 8 megapixels, on a page of 16 by 8.
    piece[frame + 5..frame + 9].copy_from_slice(&[0x08, 0x00, 0x10, 0x00]);
    let why = refusal(&page((16, 8), 1, 1, Some((4096, 2048)), 0, None, &[&piece]));
    assert!(why.contains("whose pieces are much larger than its page"), "{why}");
}

#[test]
fn a_piece_of_more_scans_than_a_picture_needs_is_refused() {
    let data: Vec<u8> = (0..=u8::MAX).collect();
    let progressive = |scans| {
        let mut out = Vec::new();
        let mut encoder = Encoder::new(&mut out, 100);
        encoder.set_progressive_scans(scans);
        encoder.encode(&data, 16, 16, ColorType::Luma).expect("encoded");
        out
    };
    let of = |piece: &[u8]| page((16, 16), 1, 1, None, 16, None, &[piece]);
    assert_eq!(pixels(&of(&progressive(10))).len(), 256);
    let why = refusal(&of(&progressive(40)));
    assert!(why.contains("a TIFF with JPEG compression that does not decode"), "{why}");
}

#[test]
fn a_jpeg_page_cut_at_any_byte_gives_no_panic() {
    for length in 0..GRAY_VECTOR.len() {
        if let Ok(decoded) = super::super::decode_tiff(&GRAY_VECTOR[..length], None) {
            assert_eq!(decoded.rgba.len(), 240 * 120 * 4, "cut at {length}");
        }
    }
}
