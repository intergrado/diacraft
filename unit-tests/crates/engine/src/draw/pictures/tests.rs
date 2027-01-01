use super::*;

// ---- the size a picture takes ------------------------------------------------------------------------------------------------------------------------------------

/// The size of 240 by 120 pixels at 96 to the inch: what a header that states no resolution gives.
const PLAIN: (f64, f64) = (2.5, 1.25);
/// The measured pictures, as their headers.
const MEASURED: &str = include_str!("measured.tsv");
/// The types of a TIFF entry.
const SHORT: u16 = 3;
const RATIONAL: u16 = 5;

/// One entry of a TIFF directory: its tag, and what it holds.
#[derive(Clone, Copy)]
enum Field {
    Short(u16),
    /// A rational of `num` over `den`, written after the directory.
    Ratio(u32, u32),
    /// A rational said to be at this offset, whatever is there.
    At(u32),
}

/// The pictures that show nothing are counted in the words that are said for none, one, two and a thousand.
#[test]
fn the_pictures_with_no_visible_pixels_are_said_for_each_count() {
    let many = |n: u64| format!("{n} pictures have no visible pixels and show nothing: every pixel is see-through");
    assert_eq!(no_visible_pixels_words(0), many(0));
    assert_eq!(no_visible_pixels_words(1), "1 picture has no visible pixels and shows nothing: every pixel is see-through");
    assert_eq!(no_visible_pixels_words(2), many(2));
    assert_eq!(no_visible_pixels_words(1_000), many(1_000));
}

fn size_of(bytes: &[u8]) -> (f64, f64) {
    let info = inspect(bytes).unwrap_or_else(|problem| panic!("{}", problem.message));
    (info.width, info.height)
}

fn near(size: (f64, f64), want: (f64, f64)) -> bool {
    (size.0 - want.0).abs() <= 1e-4 && (size.1 - want.1).abs() <= 1e-4
}

#[track_caller]
fn takes(bytes: &[u8], want: (f64, f64), what: &str) {
    let size = size_of(bytes);
    assert!(near(size, want), "{what}: {size:?}, not {want:?}");
}

fn segment(code: u8, data: &[u8]) -> Vec<u8> {
    let length = u16::try_from(data.len() + 2).unwrap();
    [&[0xFF, code][..], &length.to_be_bytes(), data].concat()
}

/// A JPEG of 240 by 120 pixels with `segments` before its frame header.
fn jpeg(segments: &[Vec<u8>]) -> Vec<u8> {
    let frame = segment(0xC0, &[8, 0, 120, 0, 240, 3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1]);
    [&[0xFF, 0xD8][..], &segments.concat(), &frame, &[0xFF, 0xD9]].concat()
}

fn jfif(units: u8, x: u16, y: u16) -> Vec<u8> {
    segment(0xE0, &[&b"JFIF\0\x01\x01"[..], &[units], &x.to_be_bytes(), &y.to_be_bytes(), &[0, 0]].concat())
}

fn exif(directory: &[u8]) -> Vec<u8> {
    segment(0xE1, &[&b"Exif\0\0"[..], directory].concat())
}

/// A big-endian TIFF header and its first directory of `entries`, the rationals after it: a TIFF file, or the data of an Exif segment.
fn directory(entries: &[(u16, Field)]) -> Vec<u8> {
    let count = u32::try_from(entries.len()).unwrap();
    let mut rationals = Vec::new();
    let data_at = 8 + 2 + 12 * count + 4;
    let mut out = b"MM\0\x2A\0\0\0\x08".to_vec();
    out.extend_from_slice(&u16::try_from(count).unwrap().to_be_bytes());
    for (tag, field) in entries {
        let (kind, value) = match *field {
            Field::Short(v) => (SHORT, u32::from(v) << 16),
            Field::Ratio(num, den) => {
                let at = data_at + u32::try_from(rationals.len()).unwrap();
                rationals.extend_from_slice(&[num.to_be_bytes(), den.to_be_bytes()].concat());
                (RATIONAL, at)
            }
            Field::At(at) => (RATIONAL, at),
        };
        out.extend_from_slice(&tag.to_be_bytes());
        out.extend_from_slice(&kind.to_be_bytes());
        out.extend_from_slice(&1u32.to_be_bytes());
        out.extend_from_slice(&value.to_be_bytes());
    }
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&rationals);
    out
}

/// The entries of a resolution of `x` by `y`, as a fraction each, in the unit of tag 296.
fn per(unit: u16, x: (u32, u32), y: (u32, u32)) -> [(u16, Field); 3] {
    [(282, Field::Ratio(x.0, x.1)), (283, Field::Ratio(y.0, y.1)), (296, Field::Short(unit))]
}

/// A TIFF file of 240 by 120 pixels with `entries` after its size.
fn tiff(entries: &[(u16, Field)]) -> Vec<u8> {
    let size = [(256, Field::Short(240)), (257, Field::Short(120))];
    directory(&[&size[..], entries].concat())
}

/// A PNG's signature and header of 240 by 120 pixels, a `pHYs` chunk if `physical` says one, and the start of the image data.
fn png(physical: Option<(u32, u32, u8)>) -> Vec<u8> {
    let chunk = |name: &[u8; 4], data: &[u8]| [&u32::try_from(data.len()).unwrap().to_be_bytes()[..], name, data, &[0; 4]].concat();
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    out.extend(chunk(b"IHDR", &[0, 0, 0, 240, 0, 0, 0, 120, 8, 2, 0, 0, 0]));
    if let Some((x, y, unit)) = physical {
        out.extend(chunk(b"pHYs", &[&x.to_be_bytes()[..], &y.to_be_bytes(), &[unit]].concat()));
    }
    out.extend(chunk(b"IDAT", &[0; 4]));
    out
}

/// A BMP's header of 240 by 120 pixels with these pixels per metre.
fn bmp(x: i32, y: i32) -> Vec<u8> {
    let mut b = b"BM".to_vec();
    b.extend_from_slice(&[54, 0, 0, 0, 0, 0, 0, 0, 54, 0, 0, 0, 40, 0, 0, 0, 240, 0, 0, 0, 120, 0, 0, 0, 1, 0, 24, 0]);
    b.resize(38, 0);
    b.extend_from_slice(&x.to_le_bytes());
    b.extend_from_slice(&y.to_le_bytes());
    b.resize(54, 0);
    b
}

fn measured(row: &diacraft_testkit_base::tsv::Row) -> Vec<u8> {
    let hex = |text: &str| -> Vec<u8> { (0..text.len() / 2).map(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap()).collect() };
    let mut out = hex(row.get("head"));
    out.resize(out.len() + usize::try_from(row.i64("zeros")).unwrap(), 0);
    out.extend(hex(row.get("tail")));
    out
}

#[test]
fn each_measured_picture_comes_in_at_the_size_its_file_states() {
    let rows = diacraft_testkit_base::tsv::rows(MEASURED);
    assert_eq!(rows.len(), 20);
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|row| {
            let size = size_of(&measured(row));
            let want = (row.f64("width"), row.f64("height"));
            (!near(size, want)).then(|| format!("{}: {size:?}, not {want:?}", row.get("name")))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn each_way_has_a_resolution_of_its_own() {
    takes(&jpeg(&[jfif(1, 200, 100)]), (1.2, 1.2), "200 across and 100 down");
    takes(&jpeg(&[jfif(1, 200, 0)]), (1.2, 1.25), "no resolution down");
    takes(&bmp(7_874, -1), (240.0 / (7_874.0 * 0.0254), 1.25), "a BMP with a negative resolution down");
    takes(&tiff(&per(2, (200, 1), (100, 1))), (1.2, 1.2), "a TIFF");
}

#[test]
fn the_resolution_of_an_exif_segment_fills_what_a_jfif_segment_does_not_state() {
    let stated = exif(&directory(&per(2, (200, 1), (200, 1))));
    takes(&jpeg(&[jfif(0, 2, 1), stated.clone()]), (1.2, 0.6), "a ratio in the JFIF segment");
    takes(&jpeg(&[stated.clone(), jfif(0, 1, 1)]), (1.2, 0.6), "the Exif segment first");
    takes(&jpeg(&[jfif(1, 72, 0), stated.clone()]), (240.0 / 72.0, 0.6), "the way down from the Exif segment");
    takes(&jpeg(&[jfif(1, 72, 72), stated]), (240.0 / 72.0, 120.0 / 72.0), "the JFIF segment states both");
}

#[test]
fn a_directory_states_its_resolution_in_inches_unless_it_says_centimetres() {
    let inches = [(282, Field::Ratio(200, 1)), (283, Field::Ratio(200, 1))];
    takes(&jpeg(&[exif(&directory(&inches))]), (1.2, 0.6), "no unit is inches");
    takes(&tiff(&inches), (1.2, 0.6), "and so in a TIFF");
    takes(&jpeg(&[exif(&directory(&per(3, (100, 1), (100, 1))))]), (240.0 / 254.0, 120.0 / 254.0), "centimetres");
    takes(&jpeg(&[exif(&directory(&per(1, (200, 1), (200, 1))))]), PLAIN, "no unit of length");
    takes(&jpeg(&[exif(&directory(&per(9, (200, 1), (200, 1))))]), PLAIN, "a unit that is none");
    takes(&jpeg(&[exif(&directory(&per(2, (6_000, 20), (600, 2))))]), (0.8, 0.4), "a fraction");
}

#[test]
fn a_resolution_of_nothing_or_of_no_number_counts_as_none() {
    takes(&bmp(0, 0), PLAIN, "a BMP of 0");
    takes(&bmp(-2_835, -2_835), PLAIN, "a BMP of less than nothing");
    takes(&png(Some((0, 0, 1))), PLAIN, "a PNG of 0");
    takes(&png(Some((11_811, 11_811, 0))), PLAIN, "a PNG's ratio");
    takes(&png(Some((11_811, 11_811, 2))), PLAIN, "a PNG's unit that is none");
    takes(&tiff(&per(2, (0, 1), (0, 1))), PLAIN, "a TIFF of 0");
    takes(&tiff(&per(2, (200, 0), (200, 0))), PLAIN, "a divisor of 0");
    takes(&jpeg(&[jfif(1, 0, 0)]), PLAIN, "a JFIF of 0");
    takes(&jpeg(&[jfif(7, 300, 300)]), PLAIN, "a JFIF unit that is none");
}

#[test]
fn a_size_past_the_largest_shape_goes_back_to_96_both_ways() {
    // 0.001 to the inch is 240,000 inches: a shape may be that wide.
    takes(&tiff(&per(2, (1, 1_000), (1, 1_000))), (240_000.0, 120_000.0), "within the largest shape");
    takes(&tiff(&per(2, (1, 4_000_000_000), (200, 1))), PLAIN, "one way past it");
    takes(&tiff(&per(2, (200, 1), (1, 10_000))), PLAIN, "the other way past it");
    takes(&bmp(1, 1), (240.0 / 0.0254, 120.0 / 0.0254), "one pixel to the metre");
}

#[test]
fn a_directory_that_leads_nowhere_is_not_followed() {
    let at = |x: u32| [(282, Field::At(x)), (283, Field::At(x))];
    for (place, what) in [(9_999, "past the end"), (0, "into the header"), (10, "into the directory"), (u32::MAX, "far past the end")] {
        takes(&jpeg(&[exif(&directory(&at(place)))]), PLAIN, what);
    }
    takes(&tiff(&at(12)), PLAIN, "a TIFF's own directory");
    let whole = directory(&per(2, (200, 1), (200, 1)));
    let mut many = whole.clone();
    many[8..10].copy_from_slice(&u16::MAX.to_be_bytes());
    takes(&jpeg(&[exif(&many)]), PLAIN, "a huge count of entries");
    for ifd in [0u32, 4, 7, 4_096, u32::MAX] {
        let mut moved = whole.clone();
        moved[4..8].copy_from_slice(&ifd.to_be_bytes());
        takes(&jpeg(&[exif(&moved)]), PLAIN, "a directory that is not where it says");
    }
    // Cut short after every byte: no size is made up and nothing fails. Each way is either stated or at 96.
    for length in 0..whole.len() {
        let (width, height) = size_of(&jpeg(&[exif(&whole[..length])]));
        let either = |got: f64, a: f64, b: f64| (got - a).abs() <= 1e-4 || (got - b).abs() <= 1e-4;
        assert!(either(width, 1.2, PLAIN.0) && either(height, 0.6, PLAIN.1), "{length}: {width} {height}");
    }
    takes(&png(None), PLAIN, "a PNG with no pHYs");
}

#[test]
fn a_turn_mark_changes_nothing() {
    let turned = [(274, Field::Short(6))];
    let entries = [&turned[..], &per(2, (200, 1), (200, 1))].concat();
    takes(&jpeg(&[exif(&directory(&entries))]), (1.2, 0.6), "a JPEG turned a quarter");
    takes(&tiff(&entries), (1.2, 0.6), "a TIFF turned a quarter");
}
