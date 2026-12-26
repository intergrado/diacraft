//! What the actions of a file become in the display list: letters and their places, transparency, state and reports.

use std::io::Write;

use diacraft_metafile::{Detail, Drawn, Paint, Picture, Placement, VAlign, parse};
use flate2::Compression;
use flate2::write::ZlibEncoder;

use super::build::*;

/// Frame pixels of a length in hundredths of a millimeter.
fn px(units: f64) -> f64 {
    units * 96.0 / 2540.0
}

fn near(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - px(b[0])).abs() < 1e-6 && (a[1] - px(b[1])).abs() < 1e-6
}

fn texts(picture: &Picture) -> Vec<&diacraft_metafile::TextItem> {
    picture.items.iter().filter_map(|item| if let Drawn::Text(t) = &item.drawn { Some(&**t) } else { None }).collect()
}

fn read(actions: &[Vec<u8>]) -> Picture {
    parse(&file(actions)).unwrap()
}

fn text_font() -> Vec<u8> {
    font("Liberation Sans;Arial", 100, 0xFFFF)
}

/// Action 136: the point is the start of the baseline.
fn on_the_baseline() -> Vec<u8> {
    action(136, 1, &u16s(&[1]))
}

#[test]
fn each_letter_starts_where_the_place_before_it_ends() {
    let picture = read(&[on_the_baseline(), text_font(), placed_text([50, 150], "HIH", &[150, 250, 350])]);
    let [text] = texts(&picture)[..] else { panic!("{:?}", picture.items) };
    assert_eq!((text.text.as_str(), &*text.font.family, text.v_align), ("HIH", "Liberation Sans", VAlign::Baseline));
    let Placement::Origins(at) = &text.placement else { panic!("{:?}", text.placement) };
    assert!(near(at[0], [50.0, 150.0]) && near(at[1], [200.0, 150.0]) && near(at[2], [300.0, 150.0]), "{at:?}");
}

#[test]
fn a_right_to_left_run_ends_each_letter_where_the_ones_before_it_leave_off() {
    let picture = read(&[on_the_baseline(), text_font(), placed_text([100, 150], "\u{5D0}\u{5D1}", &[30, 100])]);
    let [text] = texts(&picture)[..] else { panic!("{:?}", picture.items) };
    let Placement::Origins(at) = &text.placement else { panic!("{:?}", text.placement) };
    // The first letter is 30 wide and ends on the right, at 100 + 100; the second, 70 wide, starts at the point.
    assert!(near(at[0], [170.0, 150.0]) && near(at[1], [100.0, 150.0]), "{at:?}");
}

#[test]
fn letters_past_a_short_list_of_places_follow_naturally_and_controls_keep_their_place() {
    let picture = read(&[on_the_baseline(), text_font(), placed_text([0, 100], "a\tbcd", &[10, 30, 60])]);
    let found = texts(&picture);
    let [placed, rest] = found[..] else { panic!("{:?}", picture.items) };
    assert_eq!((placed.text.as_str(), rest.text.as_str()), ("ab", "cd"));
    let Placement::Origins(at) = &placed.placement else { panic!("{:?}", placed.placement) };
    assert!(near(at[0], [0.0, 100.0]) && near(at[1], [30.0, 100.0]), "{at:?}");
    let Placement::Flow { origin, .. } = rest.placement else { panic!("{:?}", rest.placement) };
    assert!(near(origin, [60.0, 100.0]), "{origin:?}");
}

#[test]
fn a_font_switches_the_background_off_and_a_pop_brings_back_only_what_the_flags_name() {
    let background = action(135, 1, &[u32s(&[0x0000_FF00]), vec![1]].concat());
    let red_text = action(134, 1, &u32s(&[0x00FF_0000]));
    let picture = read(&[
        background.clone(),
        text_font(),
        placed_text([0, 100], "a", &[10]),
        background,
        action(139, 1, &u16s(&[0x8])),
        red_text,
        placed_text([0, 100], "b", &[10]),
        action(140, 1, &[]),
        placed_text([0, 100], "c", &[10]),
    ]);
    let found = texts(&picture);
    let seen: Vec<_> = found.iter().map(|t| (t.text.as_str(), t.color, t.background)).collect();
    let green = Some([0, 255, 0, 255]);
    assert_eq!(seen, [("a", [0, 0, 0, 255], None), ("b", [255, 0, 0, 255], green), ("c", [0, 0, 0, 255], green)]);
}

#[test]
fn text_with_no_colour_draws_nothing_and_white_text_is_white() {
    let none = action(134, 1, &u32s(&[0xFFFF_FFFF]));
    let white = action(134, 1, &u32s(&[0x00FF_FFFF]));
    let picture = read(&[text_font(), none, placed_text([0, 100], "a", &[10]), white, placed_text([0, 100], "b", &[10])]);
    let found = texts(&picture);
    assert_eq!(found.iter().map(|t| (t.text.as_str(), t.color)).collect::<Vec<_>>(), [("b", [255, 255, 255, 255])]);
}

#[test]
fn a_text_without_a_wide_copy_is_read_by_the_font_s_character_set() {
    // Action 112 of version 1: the point, the bytes, the index and the length.
    let fields = |bytes: &[u8]| [i32s(&[0, 100]), u16s(&[u16::try_from(bytes.len()).unwrap()]), bytes.to_vec(), u16s(&[0, 0xFFFF])].concat();
    let picture = read(&[font("x", 100, 76), action(112, 1, &fields("é".as_bytes())), font("x", 100, 1), action(112, 1, &fields(&[0xE9]))]);
    assert_eq!(texts(&picture).iter().map(|t| t.text.as_str()).collect::<Vec<_>>(), ["é", "é"]);
}

#[test]
fn a_dash_pattern_of_too_many_pieces_is_a_solid_line() {
    let line = |distance: i32| {
        // A line block of version 2: dashed, width 0, one dash of 1 and no dot.
        let style = block(2, &[u16s(&[2]), i32s(&[0]), u16s(&[1]), i32s(&[1]), u16s(&[0]), i32s(&[0, distance])].concat());
        action(102, 2, &[i32s(&[0, 0, 400, 300]), style].concat())
    };
    let dashes = |picture: Picture| {
        let [item] = &picture.items[..] else { panic!("{:?}", picture.items) };
        let Drawn::Path(path) = &item.drawn else { panic!("a path") };
        path.stroke.as_ref().unwrap().dashes.len()
    };
    assert_eq!(dashes(read(&[line_color(0, 1), line(10)])), 2);
    // No gap: solid.
    assert_eq!(dashes(read(&[line_color(0, 1), line(0)])), 0);
}

#[test]
fn a_bitmap_stream_that_unpacks_past_its_stated_size_is_broken_and_no_larger_buffer_is_made() {
    // A gigabyte of zeros, packed to a few megabytes, behind a header of 2 by 2 pixels of 24 bits.
    let mut packer = ZlibEncoder::new(Vec::new(), Compression::fast());
    let chunk = vec![0u8; 1 << 20];
    for _ in 0..1024 {
        packer.write_all(&chunk).unwrap();
    }
    let stream = packer.finish().unwrap();
    let bitmap = packed_bitmap(2, 2, 24, 0, 16, &stream);
    let draw = action(116, 1, &[bitmap, i32s(&[0, 0])].concat());
    diacraft_metafile::work::reset();
    let picture = read(&[draw, fill_color(0x0000_00FF), rect(0, 0, 100, 100)]);
    assert_eq!(picture.report.first(), Some(Detail::BitmapUndecodable), "{:?}", picture.report);
    assert_eq!(picture.items.len(), 1, "the rectangle after it is drawn");
    assert_eq!(diacraft_metafile::work::bytes_unpacked(), 16);
}

#[test]
fn a_transparent_polypolygon_fades_its_fill_and_its_line() {
    let ring = [u16s(&[1]), polygon(&[[0, 0], [100, 0], [100, 100]])].concat();
    let picture = read(&[fill_color(0x00FF_0000), line_color(0x0000_00FF, 1), action(142, 1, &[ring, u16s(&[75])].concat())]);
    let [item] = &picture.items[..] else { panic!("{:?}", picture.items) };
    let Drawn::Path(path) = &item.drawn else { panic!("a path") };
    assert_eq!(path.fill.as_ref().unwrap().paint, Paint::Solid([255, 0, 0, 63]));
    assert_eq!(path.stroke.as_ref().unwrap().paint, Paint::Solid([0, 0, 255, 63]));
}

#[test]
fn drawing_by_exclusive_or_is_left_out_and_reported_and_black_draws_black() {
    let rop = |value: u16| action(141, 1, &u16s(&[value]));
    let picture = read(&[fill_color(0x00FF_0000), rop(1), rect(0, 0, 100, 100), rop(2), rect(0, 0, 50, 50)]);
    assert_eq!(picture.report.first(), Some(Detail::RecordSkipped), "{:?}", picture.report);
    let [item] = &picture.items[..] else { panic!("{:?}", picture.items) };
    let Drawn::Path(path) = &item.drawn else { panic!("a path") };
    assert_eq!(path.fill.as_ref().unwrap().paint, Paint::Solid([0, 0, 0, 255]));
}
