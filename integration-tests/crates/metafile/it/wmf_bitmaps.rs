//! The bitmap records of a WMF (MS-WMF 2.3.1): each record written by hand from its fields, and what a picture shows of its bitmap.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "test vectors write 16-bit WMF record fields (MS-WMF) from known small sizes"
)]

use diacraft_metafile::{Detail, Drawn, Image, Picture, parse};

use crate::build::*;
use crate::inspect::*;
use crate::vectors::{bitmap_source_colour, dib_10_by_10};

const SRCCOPY: u32 = 0x00CC_0020;
const PATCOPY: u32 = 0x00F0_0021;
const WHITE: [u8; 4] = [255, 255, 255, 255];
const BLACK: [u8; 4] = [0, 0, 0, 255];
/// The rows of the four-colour bitmap as they are seen, top first: red and green over blue and white.
const SEEN: [[[u8; 3]; 2]; 2] = [[[255, 0, 0], [0, 255, 0]], [[0, 0, 255], [255, 255, 255]]];
/// The destination of the stretching records, and the parallelogram (upper left, upper right, lower left) it makes.
const DST: [i16; 4] = [10, 20, 40, 30];
const DST_QUAD: [[f64; 2]; 3] = [[10.0, 20.0], [50.0, 20.0], [10.0, 50.0]];

const RED_GREEN_BLUE_WHITE: [[u8; 4]; 4] = [RED, GREEN, BLUE, WHITE];

/// A standard WMF whose window is 200 by 100 units from (0, 0), so that a unit is a pixel of the frame, then `records`.
fn in_window(records: &[Vec<u8>]) -> Vec<u8> {
    let window = [w(0x020B, &i16s(&[0, 0])), w(0x020C, &i16s(&[100, 200]))];
    wmf(&[&window[..], records].concat())
}

/// The four-colour bitmap as one run of bytes: a 24-bit DIB of 2 by 2, bottom-up (`height` 2) or top-down (-2).
fn dib_four(height: i32) -> Vec<u8> {
    let rgb: Vec<[u8; 3]> = SEEN.concat();
    let (mut info, mut bits) = dib_24(2, 2, &rgb);
    if height < 0 {
        info[8..12].copy_from_slice(&height.to_le_bytes());
        bits = bits.chunks(8).rev().flatten().copied().collect();
    }
    [info, bits].concat()
}

/// The four-colour bitmap as a `Bitmap16` of `bpp` 24 or 32 (MS-WMF 2.2.2.1): first row on top, rows padded to two bytes.
fn bitmap16_four(bpp: u8) -> Vec<u8> {
    let rows: Vec<u8> = SEEN
        .iter()
        .flat_map(|row| {
            let mut bytes: Vec<u8> = row
                .iter()
                .flat_map(|[r, g, b]| {
                    let mut px = vec![*b, *g, *r];
                    px.resize(usize::from(bpp) / 8, 0);
                    px
                })
                .collect();
            bytes.resize(bytes.len().div_ceil(2) * 2, 0);
            bytes
        })
        .collect();
    bitmap16(2, 2, bpp, &rows)
}

/// A `Bitmap16`: type 0, width, height, bytes to a row, planes 1, bits to a pixel, the rows.
fn bitmap16(width: i16, height: i16, bpp: u8, rows: &[u8]) -> Vec<u8> {
    let row = ((i32::from(width) * i32::from(bpp) + 15) / 16 * 2) as i16;
    let mut out = i16s(&[0, width, height, row]);
    out.extend([1, bpp]);
    out.extend_from_slice(rows);
    out
}

/// `META_STRETCHDIB`: the raster operation, the colour usage, the source and destination sizes and corners (height and width first, then y and
/// x), the bitmap. `src` and `dst` are `[x, y, width, height]`.
fn stretch_dib(rop: u32, usage: u16, src: [i16; 4], dst: [i16; 4], dib: &[u8]) -> Vec<u8> {
    let mut p = u32s(&[rop]);
    p.extend(u16s(&[usage]));
    p.extend(i16s(&[src[3], src[2], src[1], src[0], dst[3], dst[2], dst[1], dst[0]]));
    p.extend_from_slice(dib);
    w(0x0F43, &p)
}

/// `META_SETDIBTODEV`: the colour usage, the count and the first of the rows it holds, the source's corner, the size, the destination's corner,
/// the bitmap. `src` and `dst` are `[x, y]`, `size` is `[width, height]`.
fn set_dib_to_device(usage: u16, rows: (u16, u16), src: [i16; 2], size: [i16; 2], dst: [i16; 2], dib: &[u8]) -> Vec<u8> {
    let mut p = u16s(&[usage, rows.0, rows.1]);
    p.extend(i16s(&[src[1], src[0], size[1], size[0], dst[1], dst[0]]));
    p.extend_from_slice(dib);
    w(0x0D33, &p)
}

/// `META_BITBLT` with a bitmap: the raster operation, the source's corner, the size, the destination's corner, the `Bitmap16`.
fn bit_blt(rop: u32, src: [i16; 2], size: [i16; 2], dst: [i16; 2], bitmap: &[u8]) -> Vec<u8> {
    let mut p = u32s(&[rop]);
    p.extend(i16s(&[src[1], src[0], size[1], size[0], dst[1], dst[0]]));
    p.extend_from_slice(bitmap);
    w(0x0922, &p)
}

/// `META_STRETCHBLT` with a bitmap: the raster operation, the source and destination sizes and corners, the `Bitmap16`.
fn stretch_blt(rop: u32, src: [i16; 4], dst: [i16; 4], bitmap: &[u8]) -> Vec<u8> {
    let mut p = u32s(&[rop]);
    p.extend(i16s(&[src[3], src[2], src[1], src[0], dst[3], dst[2], dst[1], dst[0]]));
    p.extend_from_slice(bitmap);
    w(0x0B23, &p)
}

/// A WMF with one of each bitmap record, and an opaque text of no characters: a seed of the fuzz.
pub fn one_of_each() -> Vec<u8> {
    let dib = dib_four(2);
    let device = bitmap16_four(24);
    let dib_blit = |func: u16, fields: &[i16]| w(func, &[u32s(&[SRCCOPY]), i16s(fields), dib.clone()].concat());
    in_window(&[
        stretch_dib(SRCCOPY, 0, [0, 0, 2, 2], DST, &dib),
        set_dib_to_device(0, (2, 0), [0, 0], [2, 2], [60, 20], &dib),
        bit_blt(SRCCOPY, [0, 0], [2, 2], [70, 20], &device),
        stretch_blt(SRCCOPY, [0, 0, 2, 2], DST, &device),
        dib_blit(0x0940, &[0, 0, 2, 2, 20, 80]),
        dib_blit(0x0B41, &[2, 2, 0, 0, 30, 40, 20, 90]),
        w(0x0A32, &[i16s(&[30, 10, 0]), u16s(&[2]), i16s(&[10, 20, 100, 40])].concat()),
    ])
}

/// The one bitmap item of a picture that drew all it was given.
fn bitmap(pic: &Picture) -> diacraft_metafile::BitmapItem {
    assert!(pic.report.is_empty(), "{:?}", pic.report);
    let found: Vec<_> = pic
        .items
        .iter()
        .filter_map(|i| match &i.drawn {
            Drawn::Bitmap(b) => Some((**b).clone()),
            _ => None,
        })
        .collect();
    assert_eq!(found.len(), 1, "one bitmap: {:?}", pic.items);
    found[0].clone()
}

/// What the destination shows at its top left, top right, bottom left and bottom right quarters, and the parallelogram it lies in.
fn seen(pic: &Picture) -> ([[u8; 4]; 4], [[f64; 2]; 3]) {
    let item = bitmap(pic);
    let Image::Rgba { width, height, data } = &item.image else { panic!("decoded pixels") };
    let [sx, sy, sw, sh] = item.src.unwrap_or([0.0, 0.0, f64::from(*width), f64::from(*height)]);
    let at = |u: f64, v: f64| {
        let (x, y) = ((sx + u * sw) as usize, (sy + v * sh) as usize);
        assert!(x < *width as usize && y < *height as usize, "({x}, {y}) is outside the {width} by {height} bitmap: {:?}", item.src);
        let i = (y * *width as usize + x) * 4;
        [data[i], data[i + 1], data[i + 2], data[i + 3]]
    };
    ([at(0.25, 0.25), at(0.75, 0.25), at(0.25, 0.75), at(0.75, 0.75)], item.quad.map(|p| [p[0], p[1]]))
}

fn quad_is(got: [[f64; 2]; 3], want: [[f64; 2]; 3]) -> bool {
    got.iter().flatten().zip(want.iter().flatten()).all(|(a, b)| near(*a, *b))
}

fn one_colour(c: [u8; 4]) -> [[u8; 4]; 4] {
    [c; 4]
}

#[test]
fn a_bitmap_of_four_colours_is_drawn_at_its_place_the_right_way_up_by_the_dib_records() {
    for height in [2, -2] {
        let dib = dib_four(height);
        let stretched = stretch_dib(SRCCOPY, 0, [0, 0, 2, 2], DST, &dib);
        let pic = parse(&in_window(&[stretched])).unwrap();
        let (colours, quad) = seen(&pic);
        assert_eq!(colours, RED_GREEN_BLUE_WHITE, "META_STRETCHDIB, height {height}");
        assert!(quad_is(quad, DST_QUAD), "META_STRETCHDIB, height {height}: {quad:?}");

        let set = set_dib_to_device(0, (2, 0), [0, 0], [2, 2], [10, 20], &dib);
        let pic = parse(&in_window(&[set])).unwrap();
        let (colours, quad) = seen(&pic);
        assert_eq!(colours, RED_GREEN_BLUE_WHITE, "META_SETDIBTODEV, height {height}");
        assert!(quad_is(quad, [[10.0, 20.0], [12.0, 20.0], [10.0, 22.0]]), "META_SETDIBTODEV, height {height}: {quad:?}");
    }
}

#[test]
fn a_bitmap_of_a_device_in_24_or_32_bits_is_drawn_at_its_place_the_right_way_up() {
    for bpp in [24, 32] {
        let four = bitmap16_four(bpp);
        let pic = parse(&in_window(&[stretch_blt(SRCCOPY, [0, 0, 2, 2], DST, &four)])).unwrap();
        let (colours, quad) = seen(&pic);
        assert_eq!(colours, RED_GREEN_BLUE_WHITE, "META_STRETCHBLT, {bpp} bits");
        assert!(quad_is(quad, DST_QUAD), "META_STRETCHBLT, {bpp} bits: {quad:?}");

        let pic = parse(&in_window(&[bit_blt(SRCCOPY, [0, 0], [2, 2], [10, 20], &four)])).unwrap();
        let (colours, quad) = seen(&pic);
        assert_eq!(colours, RED_GREEN_BLUE_WHITE, "META_BITBLT, {bpp} bits");
        assert!(quad_is(quad, [[10.0, 20.0], [12.0, 20.0], [10.0, 22.0]]), "META_BITBLT, {bpp} bits: {quad:?}");
    }
}

/// The DIB-source records count the source's rows from the DIB's own origin (up in a bottom-up DIB, down in a top-down one), the
/// device-source ones from the top of the picture whatever the row order.
#[test]
fn each_record_takes_the_rows_of_its_bitmap_that_its_source_rectangle_names() {
    // The source is one pixel: column `x`, row `y`, as the record counts them. The colour is what that pixel is in the picture.
    for (x, y, from_origin, from_top) in [(1, 0, [WHITE, GREEN], GREEN), (0, 1, [RED, BLUE], BLUE)] {
        for (height, want) in [(2, from_origin[0]), (-2, from_origin[1])] {
            let dib = dib_four(height);
            let stretched = stretch_dib(SRCCOPY, 0, [x, y, 1, 1], DST, &dib);
            assert_eq!(seen(&parse(&in_window(&[stretched])).unwrap()).0, one_colour(want), "META_STRETCHDIB ({x}, {y}), height {height}");
            let set = set_dib_to_device(0, (2, 0), [x, y], [1, 1], [10, 20], &dib);
            assert_eq!(seen(&parse(&in_window(&[set])).unwrap()).0, one_colour(want), "META_SETDIBTODEV ({x}, {y}), height {height}");
        }
        let four = bitmap16_four(24);
        let stretched = stretch_blt(SRCCOPY, [x, y, 1, 1], DST, &four);
        assert_eq!(seen(&parse(&in_window(&[stretched])).unwrap()).0, one_colour(from_top), "META_STRETCHBLT ({x}, {y})");
        let copied = bit_blt(SRCCOPY, [x, y], [1, 1], [10, 20], &four);
        assert_eq!(seen(&parse(&in_window(&[copied])).unwrap()).0, one_colour(from_top), "META_BITBLT ({x}, {y})");
    }
}

/// The two DIB-source records: they count `YSrc` from the DIB's own origin, so a bottom-up DIB (red above blue) shows its
/// bottom half at `YSrc` 0, and a top-down one (blue above red) its top half.
#[test]
fn a_wmf_dib_source_record_counts_its_source_rows_from_the_dibs_origin() {
    for (height, at_0, at_5) in [(10, BLUE, RED), (-10, BLUE, RED)] {
        let (info, bits) = dib_10_by_10(height);
        let dib = [info, bits].concat();
        for (y_src, want) in [(0, at_0), (5, at_5)] {
            let records = [
                ("META_STRETCHDIB", stretch_dib(SRCCOPY, 0, [0, y_src, 10, 5], [0, 0, 10, 5], &dib)),
                ("META_SETDIBTODEV", set_dib_to_device(0, (10, 0), [0, y_src], [10, 5], [0, 0], &dib)),
            ];
            for (name, record) in records {
                let pic = parse(&in_window(&[record])).unwrap();
                assert_eq!(bitmap_source_colour(&pic), want, "{name}, height {height}, YSrc {y_src}");
            }
        }
    }
}

/// A 1-bit `Bitmap16` whose top half is zero bits and bottom half ones. A zero bit takes the text colour and a one bit the background
/// colour, black and white by default; the source rows count from the top.
#[test]
fn a_one_bit_device_bitmap_takes_the_text_and_background_colours() {
    let rows: Vec<u8> = [[0u8; 2]; 5].into_iter().chain([[0xFF; 2]; 5]).flatten().collect();
    let b = bitmap16(10, 10, 1, &rows);
    for (y, want) in [(0, BLACK), (5, WHITE)] {
        for record in [bit_blt(SRCCOPY, [0, y], [10, 5], [0, 0], &b), stretch_blt(SRCCOPY, [0, y, 10, 5], [0, 0, 10, 5], &b)] {
            let pic = parse(&in_window(&[record])).unwrap();
            assert_eq!(bitmap_source_colour(&pic), want, "YSrc {y}");
        }
    }
    // The colours of the moment: text red and background blue.
    let colours = [w(0x0209, &u32s(&[0x0000_00FF])), w(0x0201, &u32s(&[0x00FF_0000]))];
    for (y, want) in [(0, RED), (5, BLUE)] {
        let records = [colours.to_vec(), vec![bit_blt(SRCCOPY, [0, y], [10, 5], [0, 0], &b)]].concat();
        assert_eq!(bitmap_source_colour(&parse(&in_window(&records)).unwrap()), want, "YSrc {y}");
    }
}

/// The record `META_SETDIBTODEV` holds `ScanCount` rows of the bitmap from `StartScan` on, and only those are drawn, each where the whole bitmap
/// would have it.
#[test]
fn set_dib_to_device_draws_only_the_rows_it_holds() {
    let rows = |height: i32, start: u16| {
        let dib = dib_four(height);
        let (info, bits) = dib.split_at(40);
        let held = bits.chunks(8).skip(usize::from(start)).take(1).flatten().copied().collect::<Vec<u8>>();
        [info.to_vec(), held].concat()
    };
    for (height, start, colours, quad) in [
        // Bottom-up: stored row 1 is the top of the picture, stored row 0 its bottom.
        (2, 1, [RED, GREEN], [[10.0, 20.0], [12.0, 20.0], [10.0, 21.0]]),
        (2, 0, [BLUE, WHITE], [[10.0, 21.0], [12.0, 21.0], [10.0, 22.0]]),
        // Top-down: stored row 1 is the bottom of the picture.
        (-2, 1, [BLUE, WHITE], [[10.0, 21.0], [12.0, 21.0], [10.0, 22.0]]),
        (-2, 0, [RED, GREEN], [[10.0, 20.0], [12.0, 20.0], [10.0, 21.0]]),
    ] {
        let record = set_dib_to_device(0, (1, start), [0, 0], [2, 2], [10, 20], &rows(height, start));
        let (got, at) = seen(&parse(&in_window(&[record])).unwrap());
        assert_eq!(got, [colours[0], colours[1], colours[0], colours[1]], "height {height}, StartScan {start}");
        assert!(quad_is(at, quad), "height {height}, StartScan {start}: {at:?}");
    }
    // A count past the bitmap's rows holds no more than them, and rows outside the source rectangle draw nothing.
    let whole = set_dib_to_device(0, (10, 0), [0, 0], [2, 2], [10, 20], &dib_four(2));
    assert_eq!(seen(&parse(&in_window(&[whole])).unwrap()).0, RED_GREEN_BLUE_WHITE);
    for (count, start) in [(0, 0), (1, 2), (1, 9)] {
        let record = set_dib_to_device(0, (count, start), [0, 0], [2, 2], [10, 20], &dib_four(2));
        let pic = parse(&in_window(&[record])).unwrap();
        assert!(pic.items.is_empty() && pic.report.is_empty(), "ScanCount {count}, StartScan {start}: {:?} {:?}", pic.items, pic.report);
    }
}

#[test]
fn a_bitmap_whose_colours_are_indexes_of_a_palette_is_not_drawn_and_is_reported() {
    let dib = dib_four(2);
    for record in [stretch_dib(SRCCOPY, 1, [0, 0, 2, 2], DST, &dib), set_dib_to_device(1, (2, 0), [0, 0], [2, 2], [10, 20], &dib)] {
        let pic = parse(&in_window(&[record])).unwrap();
        assert!(pic.items.is_empty(), "{:?}", pic.items);
        let entries = pic.report.entries();
        assert!(entries.len() == 1 && entries[0].0 == Detail::BitmapUndecodable && entries[0].2.contains("palette"), "{entries:?}");
    }
}

#[test]
fn a_bitmap_of_a_device_of_another_depth_is_reported() {
    for bpp in [4, 8, 16] {
        let record = bit_blt(SRCCOPY, [0, 0], [2, 2], [10, 20], &bitmap16(2, 2, bpp, &[0u8; 16]));
        let pic = parse(&in_window(&[record])).unwrap();
        assert!(pic.items.is_empty(), "{bpp} bits: {:?}", pic.items);
        assert_eq!(pic.report.first(), Some(Detail::BitmapUndecodable), "{bpp} bits: {:?}", pic.report);
    }
}

#[test]
fn a_bitblt_or_stretchblt_with_no_bitmap_fills_its_rectangle_by_its_raster_operation() {
    let red_brush = vec![w(0x02FC, &[u16s(&[0]), u32s(&[0x0000_00FF]), u16s(&[0])].concat()), w(0x012D, &u16s(&[0]))];
    // The form with no bitmap is told by its size (MS-WMF 2.3.1.1, 2.3.1.5): 24 and 28 bytes.
    let bit = w(0x0922, &[u32s(&[PATCOPY]), i16s(&[0, 0, 0, 20, 90, 20, 10])].concat());
    let stretch = w(0x0B23, &[u32s(&[PATCOPY]), i16s(&[0, 0, 0, 0, 0, 20, 90, 20, 10])].concat());
    assert_eq!((bit.len(), stretch.len()), (24, 28));
    for record in [bit, stretch] {
        let pic = parse(&in_window(&[red_brush.clone(), vec![record]].concat())).unwrap();
        let f = fills(&pic);
        assert_eq!(f.len(), 1, "one red rectangle: {f:?}, {:?}", pic.report);
        assert!(bbox_is(f[0].0, [10.0, 20.0, 100.0, 40.0]) && f[0].1 == RED, "{f:?}");
    }
}

#[test]
fn a_record_that_is_not_drawn_is_named_in_the_note() {
    let dib = dib_four(2);
    for (record, name) in [
        (stretch_dib(0x005A_0049, 0, [0, 0, 2, 2], DST, &dib), "META_STRETCHDIB"),
        (stretch_blt(0x005A_0049, [0, 0, 2, 2], DST, &bitmap16_four(24)), "META_STRETCHBLT"),
        (w(0x061D, &[u32s(&[PATCOPY]), i16s(&[10, 10, 0, 0])].concat()), "META_PATBLT"),
        (w(0x0521, &[i16s(&[2]), b"Hi".to_vec(), i16s(&[5, 5])].concat()), "META_TEXTOUT"),
    ] {
        let pic = parse(&in_window(&[record])).unwrap();
        let entries = pic.report.entries();
        assert!(entries.len() == 1 && entries[0].0 == Detail::RecordSkipped, "{name}: {entries:?}");
        assert!(entries[0].2.contains(name), "{name}: {}", entries[0].2);
    }
}

/// Sizes of 32,767: a destination and a source that large are drawn or refused, and never crash; a bitmap that says it is that large is past the
/// bitmap cap.
#[test]
fn a_record_with_sizes_of_32767_is_drawn_or_refused() {
    let big = 32_767;
    let dib = dib_four(2);
    for record in [
        stretch_dib(SRCCOPY, 0, [0, 0, big, big], [0, 0, big, big], &dib),
        stretch_dib(SRCCOPY, 0, [big, big, big, big], [big, big, big, big], &dib),
        set_dib_to_device(0, (u16::MAX, 0), [0, big], [big, big], [big, big], &dib),
        stretch_blt(SRCCOPY, [big, big, big, big], [big, big, big, big], &bitmap16_four(24)),
        bit_blt(SRCCOPY, [big, big], [big, big], [big, big], &bitmap16_four(32)),
    ] {
        let pic = parse(&in_window(&[record])).unwrap();
        assert!(pic.items.iter().all(|i| matches!(i.drawn, Drawn::Bitmap(_))), "{:?}", pic.items);
    }
    // The bitmap itself says 32,767 by 32,767.
    let mut huge_dib = dib.clone();
    huge_dib[4..8].copy_from_slice(&32_767i32.to_le_bytes());
    huge_dib[8..12].copy_from_slice(&32_767i32.to_le_bytes());
    for record in [
        stretch_dib(SRCCOPY, 0, [0, 0, 2, 2], DST, &huge_dib),
        set_dib_to_device(0, (2, 0), [0, 0], [2, 2], [0, 0], &huge_dib),
        bit_blt(SRCCOPY, [0, 0], [2, 2], [0, 0], &bitmap16(big, big, 24, &[0; 16])),
    ] {
        let pic = parse(&in_window(&[record])).unwrap();
        assert!(pic.items.is_empty(), "{:?}", pic.items);
        assert_eq!(pic.report.first(), Some(Detail::CapReached), "{:?}", pic.report);
    }
}

/// A bitmap that is cut short, or whose header says more rows than the record holds, is reported and not drawn.
#[test]
fn a_cut_bitmap_or_a_header_that_says_more_than_there_is_is_reported() {
    let dib = dib_four(2);
    // Two bytes short: a record is padded to a word, so one byte would be given back.
    let cut = &dib[..dib.len() - 2];
    let mut taller = dib.clone();
    taller[8..12].copy_from_slice(&100i32.to_le_bytes());
    let full = bitmap16_four(24);
    let cut_16 = &full[..full.len() - 2];
    for (name, record) in [
        ("cut STRETCHDIB", stretch_dib(SRCCOPY, 0, [0, 0, 2, 2], DST, cut)),
        ("cut header", stretch_dib(SRCCOPY, 0, [0, 0, 2, 2], DST, &dib[..20])),
        ("cut SETDIBTODEV", set_dib_to_device(0, (2, 0), [0, 0], [2, 2], [0, 0], cut)),
        ("tall STRETCHDIB", stretch_dib(SRCCOPY, 0, [0, 0, 2, 2], DST, &taller)),
        ("tall SETDIBTODEV", set_dib_to_device(0, (100, 0), [0, 0], [2, 2], [0, 0], &taller)),
        ("cut BITBLT", bit_blt(SRCCOPY, [0, 0], [2, 2], [0, 0], cut_16)),
        ("tall STRETCHBLT", stretch_blt(SRCCOPY, [0, 0, 2, 2], DST, &bitmap16(2, 100, 24, &[0; 12]))),
        ("no bitmap16", bit_blt(SRCCOPY, [0, 0], [2, 2], [0, 0], &[0; 4])),
        ("flat bitmap16", bit_blt(SRCCOPY, [0, 0], [2, 2], [0, 0], &bitmap16(0, 2, 24, &[0; 12]))),
        ("upside bitmap16", bit_blt(SRCCOPY, [0, 0], [2, 2], [0, 0], &bitmap16(2, -2, 24, &[0; 12]))),
    ] {
        let pic = parse(&in_window(&[record])).unwrap();
        assert!(pic.items.is_empty(), "{name}: {:?}", pic.items);
        assert_eq!(pic.report.first(), Some(Detail::BitmapUndecodable), "{name}: {:?}", pic.report);
    }
    // A record cut before its fields are all there draws nothing.
    for func in [0x0F43u16, 0x0D33, 0x0922, 0x0B23] {
        let pic = parse(&in_window(&[w(func, &u32s(&[SRCCOPY]))])).unwrap();
        assert!(pic.items.is_empty(), "{func:#06x}: {:?}", pic.items);
    }
}
