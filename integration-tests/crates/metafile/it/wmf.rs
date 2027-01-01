//! Windows metafile records whose fields or object slots are easy to get wrong, built from MS-WMF's record layouts.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "test vectors write 16-bit WMF record fields (MS-WMF) from known small sizes"
)]

use diacraft_metafile::{Drawn, parse};

use crate::build::*;
use crate::inspect::*;

/// A standard WMF whose window is 200 by 100 units from (0, 0), so that a unit is a pixel of the frame, then `records`.
fn in_window(records: Vec<Vec<u8>>) -> Vec<u8> {
    let mut all = vec![w(0x020B, &i16s(&[0, 0])), w(0x020C, &i16s(&[100, 200]))];
    all.extend(records);
    wmf(&all)
}

#[test]
fn a_wmf_window_with_a_negative_extent_is_drawn_inside_its_frame() {
    // The window runs from (0, 100) to (200, 0): y up, and its origin is the top left of the picture.
    let window = vec![w(0x020B, &i16s(&[100, 0])), w(0x020C, &i16s(&[-100, 200]))];
    let diagonal = w(0x0325, &i16s(&[2, 0, 100, 200, 0]));
    let pic = parse(&wmf(&[window, vec![diagonal]].concat())).unwrap();
    assert!(near(pic.width, 200.0) && near(pic.height, 100.0), "{} by {}", pic.width, pic.height);
    let ink = inks(&pic);
    assert_eq!(ink.len(), 1, "{ink:?}");
    assert!(bbox_is(ink[0].bbox, [0.0, 0.0, 200.0, 100.0]), "the diagonal fills the frame: {ink:?}");
    assert!(near(ink[0].points[0][1], 0.0), "the window's origin is the top: {ink:?}");
}

/// `records` behind a placeable record with the box `left, top, right, bottom`, at 96 units to the inch, so that a unit is a pixel.
fn placeable(ltrb: [i16; 4], records: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0xD7, 0xCD, 0xC6, 0x9A, 0, 0];
    out.extend(i16s(&ltrb));
    out.extend(u16s(&[96]));
    out.extend(u32s(&[0]));
    out.extend(u16s(&[0]));
    out.extend(wmf(records));
    out
}

#[test]
fn a_placeable_box_whose_right_is_left_of_its_left_is_drawn_inside_its_frame() {
    // The box runs from (200, 100) to (0, 0): x and y both run against the frame.
    let diagonal = w(0x0325, &i16s(&[2, 200, 100, 100, 50]));
    let pic = parse(&placeable([200, 100, 0, 0], &[diagonal])).unwrap();
    assert!(near(pic.width, 200.0) && near(pic.height, 100.0), "{} by {}", pic.width, pic.height);
    let ink = inks(&pic);
    assert_eq!(ink.len(), 1, "{ink:?}");
    assert!(bbox_is(ink[0].bbox, [0.0, 0.0, 100.0, 50.0]), "the line starts at the box's left and top: {ink:?}");
}

/// `META_EXTTEXTOUT` (MS-WMF 2.3.3.5): y, x, the string's length, the options, the optional `Rect` object (left, top, right, bottom, in that
/// order: MS-WMF 2.2.2.18), the string padded to a word, then an advance for each character.
fn ext_text_out(y: i16, x: i16, options: u16, rect: [i16; 4], text: &str, advances: &[i16]) -> Vec<u8> {
    let mut params = i16s(&[y, x, text.len() as i16]);
    params.extend(u16s(&[options]));
    params.extend(i16s(&rect));
    let mut chars = text.as_bytes().to_vec();
    if !chars.len().is_multiple_of(2) {
        chars.push(0);
    }
    params.extend(chars);
    params.extend(i16s(advances));
    w(0x0A32, &params)
}

#[test]
fn the_rectangle_of_a_wmf_text_record_is_left_top_right_bottom() {
    // The background red, then "Hi" at (10, 50), opaque (0x2) and clipped (0x4) to the rectangle left 10, top 20, right 100, bottom 40.
    let red_back = w(0x0201, &u32s(&[0x0000_00FF]));
    let pic = parse(&in_window(vec![red_back, ext_text_out(50, 10, 0x0006, [10, 20, 100, 40], "Hi", &[5, 5])])).unwrap();
    let f = fills(&pic);
    assert_eq!(f.len(), 1, "the opaque rectangle is the one fill: {f:?}");
    assert!(bbox_is(f[0].0, [10.0, 20.0, 100.0, 40.0]), "the rectangle the record names is filled: {f:?}");
    assert_eq!(f[0].1, RED);
    let text_clip = pic.items.iter().find_map(|it| matches!(it.drawn, Drawn::Text(_)).then_some(it.clip)).unwrap();
    let clip = clip_bbox(&pic, text_clip).unwrap();
    assert!(bbox_is(clip, [10.0, 20.0, 100.0, 40.0]), "the text is clipped to the rectangle the record names: {clip:?}");
}

#[test]
fn a_wmf_that_sets_only_the_window_extent_takes_it_as_its_frame() {
    // The window's origin is (0, 0) until a record moves it.
    let pic = parse(&wmf(&[w(0x020C, &i16s(&[100, 200])), w(0x0325, &i16s(&[2, 0, 0, 100, 50]))])).unwrap();
    assert!(near(pic.width, 200.0) && near(pic.height, 100.0), "the window is the frame: {} by {}", pic.width, pic.height);
    assert!(bbox_is(inks(&pic)[0].bbox, [0.0, 0.0, 100.0, 50.0]), "{:?}", inks(&pic));
}

#[test]
fn a_wmf_pattern_brush_takes_its_object_slot() {
    // `META_CREATEPATTERNBRUSH` (0x01F9) makes an object (MS-WMF 2.3.4): it takes slot 0, so the red pen made next is in slot 1, which the
    // file selects. A pattern brush is not drawn with, but the numbers of the objects after it must not move.
    let pattern = w(0x01F9, &[0u8; 32]);
    let red_pen = w(0x02FA, &[u16s(&[0]), i16s(&[1, 0]), u32s(&[0x0000_00FF])].concat());
    let select = w(0x012D, &u16s(&[1]));
    let line = vec![w(0x0214, &i16s(&[10, 10])), w(0x0213, &i16s(&[10, 100]))];
    let mut records = vec![pattern, red_pen, select];
    records.extend(line);
    let pic = parse(&in_window(records)).unwrap();
    let ink = inks(&pic);
    assert_eq!(ink.len(), 1, "{ink:?}");
    assert_eq!(ink[0].stroke, Some(RED), "the line is drawn with the pen in slot 1: {ink:?}");
}

/// A record that makes an object nothing is drawn with takes slot 0, so the red pen made next is in slot 1, which the file selects.
fn a_line_drawn_with_the_pen_after(maker: Vec<u8>) {
    let red_pen = w(0x02FA, &[u16s(&[0]), i16s(&[1, 0]), u32s(&[0x0000_00FF])].concat());
    let select = w(0x012D, &u16s(&[1]));
    let line = vec![w(0x0214, &i16s(&[10, 10])), w(0x0213, &i16s(&[10, 100]))];
    let mut records = vec![maker, red_pen, select];
    records.extend(line);
    let pic = parse(&in_window(records)).unwrap();
    let ink = inks(&pic);
    assert_eq!(ink.len(), 1, "{ink:?}");
    assert_eq!(ink[0].stroke, Some(RED), "the line is drawn with the pen in slot 1: {ink:?}");
}

#[test]
fn a_wmf_palette_takes_its_object_slot() {
    // `META_CREATEPALETTE` (0x00F7) makes an object (MS-WMF 2.3.4).
    a_line_drawn_with_the_pen_after(w(0x00F7, &[0u8; 8]));
}

#[test]
fn a_wmf_region_takes_its_object_slot() {
    // `META_CREATEREGION` (0x06FF) makes an object (MS-WMF 2.3.4).
    a_line_drawn_with_the_pen_after(w(0x06FF, &[0u8; 22]));
}

#[test]
fn a_wmf_blit_with_no_bitmap_fills_its_rectangle_with_the_brush() {
    // `META_DIBBITBLT` (0x0940) in its form without a bitmap (MS-WMF 2.3.1.2): PATCOPY, source y and x, a reserved word, height, width, y, x.
    let red_brush = vec![w(0x02FC, &[u16s(&[0]), u32s(&[0x0000_00FF]), u16s(&[0])].concat()), w(0x012D, &u16s(&[0]))];
    let blit = w(0x0940, &[u32s(&[0x00F0_0021]), i16s(&[0, 0, 0, 20, 90, 20, 10])].concat());
    let pic = parse(&in_window([red_brush, vec![blit]].concat())).unwrap();
    let f = fills(&pic);
    assert_eq!(f.len(), 1, "one red rectangle: {f:?}, {:?}", pic.report);
    assert!(bbox_is(f[0].0, [10.0, 20.0, 100.0, 40.0]) && f[0].1 == RED, "{f:?}");
}

/// A red solid brush, made and selected (`META_CREATEBRUSHINDIRECT` and `META_SELECTOBJECT`).
fn red_brush_selected() -> Vec<Vec<u8>> {
    vec![w(0x02FC, &[u16s(&[0]), u32s(&[0x0000_00FF]), u16s(&[0])].concat()), w(0x012D, &u16s(&[0]))]
}

#[test]
fn a_wmf_stretch_blit_with_no_bitmap_fills_its_rectangle_with_the_brush() {
    // `META_DIBSTRETCHBLT` (0x0B41) without a bitmap: PATCOPY, source height, width, y and x, a reserved word, height, width, y, x.
    let blit = w(0x0B41, &[u32s(&[0x00F0_0021]), i16s(&[0, 0, 0, 0, 0, 20, 90, 20, 10])].concat());
    let pic = parse(&in_window([red_brush_selected(), vec![blit]].concat())).unwrap();
    let f = fills(&pic);
    assert_eq!(f.len(), 1, "one red rectangle: {f:?}, {:?}", pic.report);
    assert!(bbox_is(f[0].0, [10.0, 20.0, 100.0, 40.0]) && f[0].1 == RED, "{f:?}");
}

#[test]
fn a_wmf_blit_whose_bitmap_is_cut_short_is_reported() {
    // `SRCCOPY` with a bitmap of 8 bytes, too few for a header: the record is left out and the report says so.
    let blit = w(0x0940, &[u32s(&[0x00CC_0020]), i16s(&[0, 0, 5, 10, 0, 0]), u32s(&[40, 10])].concat());
    let pic = parse(&in_window(vec![blit])).unwrap();
    assert!(pic.report.entries().iter().any(|e| e.0 == diacraft_metafile::Detail::BitmapUndecodable), "{:?}", pic.report);
}

/// The background red (`META_SETBKCOLOR`), then `records`, in a window of 200 by 100 units.
fn over_red(records: Vec<Vec<u8>>) -> diacraft_metafile::Picture {
    let red_back = w(0x0201, &u32s(&[0x0000_00FF]));
    parse(&in_window([vec![red_back], records].concat())).unwrap()
}

/// `META_EXTTEXTOUT` with no characters at all and the rectangle left 10, top 20, right 100, bottom 40.
fn empty_text(options: u16) -> Vec<u8> {
    ext_text_out(30, 10, options, [10, 20, 100, 40], "", &[])
}

/// `META_CREATEFONTINDIRECT` of `height` and the character set `charset`, then `META_SELECTOBJECT` of it.
fn font_selected(height: i16, charset: u8) -> Vec<Vec<u8>> {
    let mut font = i16s(&[height, 0, 0, 0, 400]);
    font.extend([0, 0, 0, charset, 0, 0, 0, 0]);
    font.extend(b"Arial\0");
    vec![w(0x02FB, &font), w(0x012D, &u16s(&[0]))]
}

/// The rectangle of `ETO_OPAQUE` is filled with characters or with none, whatever the font says of its size or character set.
#[test]
fn a_wmf_text_of_no_characters_fills_its_opaque_rectangle() {
    let clip = w(0x0416, &i16s(&[40, 40, 0, 0]));
    let cases = [
        ("ETO_OPAQUE", vec![empty_text(0x0002)]),
        ("ETO_OPAQUE and ETO_CLIPPED", vec![empty_text(0x0006)]),
        ("a font of size 0", [font_selected(0, 0), vec![empty_text(0x0002)]].concat()),
        ("a character set that is not read", [font_selected(-8, 0x82), vec![empty_text(0x0002)]].concat()),
        ("under a clip", vec![clip, empty_text(0x0002)]),
    ];
    for (what, records) in cases {
        let pic = over_red(records);
        assert!(pic.report.is_empty(), "{what}: {:?}", pic.report);
        let f = fills(&pic);
        assert!(f.len() == 1 && pic.items.len() == 1, "{what}: {:?}", pic.items);
        assert!(bbox_is(f[0].0, [10.0, 20.0, 100.0, 40.0]) && f[0].1 == RED, "{what}: {f:?}");
        if what == "under a clip" {
            let cut = clip_bbox(&pic, inks(&pic)[0].clip).expect("a single rectangle");
            assert!(bbox_is(cut, [0.0, 0.0, 40.0, 40.0]), "{cut:?}");
        }
    }
    for options in [0x0000, 0x0004] {
        let pic = over_red(vec![empty_text(options)]);
        assert!(pic.items.is_empty() && pic.report.is_empty(), "options {options:#x}: {:?} {:?}", pic.items, pic.report);
    }
}

/// The character set says how the string is read and not whether its rectangle is filled.
#[test]
fn a_wmf_text_in_a_character_set_that_is_not_read_still_fills_its_opaque_rectangle() {
    let text = ext_text_out(30, 10, 0x0002, [10, 20, 100, 40], "abc", &[5, 5, 5]);
    let pic = over_red([font_selected(-8, 0x82), vec![text]].concat());
    let f = fills(&pic);
    assert!(f.len() == 1 && pic.items.len() == 1, "the rectangle, and no words: {:?}", pic.items);
    assert!(bbox_is(f[0].0, [10.0, 20.0, 100.0, 40.0]) && f[0].1 == RED, "{f:?}");
    let entries = pic.report.entries();
    assert!(entries.len() == 1 && entries[0].2.contains("Johab"), "{entries:?}");
}

/// `META_CREATEFONTINDIRECT` of `height`, turned by `escapement` tenths of a degree, then `META_SELECTOBJECT` of it.
fn turned_font_selected(height: i16, escapement: i16) -> Vec<Vec<u8>> {
    let mut font = i16s(&[height, 0, escapement, 0, 400]);
    font.extend([0u8; 8]);
    font.extend(b"Arial\0");
    vec![w(0x02FB, &font), w(0x012D, &u16s(&[0]))]
}

/// `META_EXTTEXTOUT` with no rectangle.
fn word_at(y: i16, x: i16, text: &str, advances: &[i16]) -> Vec<u8> {
    let mut params = i16s(&[y, x, text.len() as i16, 0]);
    params.extend(text.as_bytes());
    params.extend(i16s(advances));
    w(0x0A32, &params)
}

/// A WMF with no window takes the box of what it draws, and a text counts there with its letters and not with the place it starts at alone.
#[test]
fn the_frame_of_a_wmf_with_no_window_holds_its_text() {
    let word = "metafiles.";
    let drawn = |records: Vec<Vec<u8>>| {
        let pic = parse(&wmf(&records)).unwrap();
        assert!(pic.report.is_empty(), "{:?}", pic.report);
        pic
    };
    let size = |pic: &diacraft_metafile::Picture| (pic.width, pic.height);
    // Ten letters 100 units high, with no advances and with 55 units for each.
    for advances in [vec![], vec![55; 10]] {
        let pic = drawn([turned_font_selected(-100, 0), vec![word_at(300, 200, word, &advances)]].concat());
        let (width, height) = size(&pic);
        assert!((500.0..=800.0).contains(&width) && (100.0..=150.0).contains(&height), "advances {advances:?}: {width} by {height}");
        // The text hangs from its place: its first letter starts at the frame's corner.
        let Drawn::Text(t) = &pic.items[0].drawn else { panic!("{:?}", pic.items) };
        let origin = match &t.placement {
            diacraft_metafile::Placement::Origins(o) => o[0],
            diacraft_metafile::Placement::Flow { origin, .. } | diacraft_metafile::Placement::Fitted { origin, .. } => *origin,
        };
        assert!(near(origin[0], 0.0) && near(origin[1], 0.0), "advances {advances:?}: {origin:?}");
    }
    // Turned a quarter to the left it is as high as it was wide.
    let pic = drawn([turned_font_selected(-100, 900), vec![word_at(300, 200, word, &[])]].concat());
    let (width, height) = size(&pic);
    assert!((100.0..=150.0).contains(&width) && (500.0..=800.0).contains(&height), "turned: {width} by {height}");
    // With a line beside it, both are inside: the line starts 100 units left of the text and ends 50 above it.
    let line = w(0x0325, &i16s(&[2, 100, 400, 100, 250]));
    let pic = drawn([turned_font_selected(-100, 0), vec![line, word_at(300, 200, word, &[])]].concat());
    let (width, height) = size(&pic);
    assert!((600.0..=900.0).contains(&width) && (150.0..=200.0).contains(&height), "with a line: {width} by {height}");
    assert!(bbox_is(inks(&pic)[0].bbox, [0.0, 0.0, 0.0, 150.0]), "{:?}", inks(&pic));
    // A window is the frame, whatever the text covers.
    let pic = drawn([vec![w(0x020C, &i16s(&[100, 200]))], turned_font_selected(-100, 0), vec![word_at(0, 0, word, &[])]].concat());
    assert_eq!(size(&pic), (200.0, 100.0));
}

/// A text aligned to its middle or its end reaches back from its place, and one on its baseline or its bottom stands on it.
#[test]
fn the_box_of_a_text_goes_by_its_alignment() {
    for (align, left, top) in [(0x0000, 0.0, 0.0), (0x0002, 600.0, 0.0), (0x0006, 300.0, 0.0), (0x0018, 0.0, 100.0), (0x0008, 0.0, 125.0)] {
        let records = [turned_font_selected(-100, 0), vec![w(0x012E, &u16s(&[align])), word_at(300, 200, "metafiles.", &[])]].concat();
        let pic = parse(&wmf(&records)).unwrap();
        let Drawn::Text(t) = &pic.items[0].drawn else { panic!("{:?}", pic.items) };
        let diacraft_metafile::Placement::Flow { origin, .. } = &t.placement else { panic!("{:?}", t.placement) };
        assert!(near(pic.width, 600.0) && near(pic.height, 125.0), "align {align:#x}: {} by {}", pic.width, pic.height);
        assert!(near(origin[0], left) && near(origin[1], top), "align {align:#x}: {origin:?}");
    }
}
