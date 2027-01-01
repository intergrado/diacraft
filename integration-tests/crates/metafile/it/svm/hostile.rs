//! Hostile StarView metafiles: a broken action of each family, and what goes past a cap.

use diacraft_metafile::{Detail, Picture, parse};

use super::build::*;

/// The actions of each family as they are meant, each with the fields it needs cut off by one byte.
fn families() -> Vec<(&'static str, Vec<u8>)> {
    let ring = [u16s(&[1]), polygon(&[[0, 0], [100, 0], [100, 100]])].concat();
    let gradient = block(1, &[u16s(&[0, 0x8000, 0, 0, 0, 0x8000, 0xFFFF, 0xFFFF, 0xFFFF, 0, 0, 50, 50, 100, 100, 0])].concat());
    let region = block(2, &[u16s(&[2, 1])].concat());
    let cut = |kind: u16, version: u16, fields: Vec<u8>| action(kind, version, &fields[..fields.len() - 1]);
    vec![
        ("pixel", cut(100, 1, [i32s(&[1, 1]), u32s(&[0])].concat())),
        ("rounded rectangle", cut(104, 1, [i32s(&[0, 0, 9, 9]), u32s(&[1, 1])].concat())),
        ("ellipse", cut(105, 1, i32s(&[0, 0, 9, 9]))),
        ("arc", cut(106, 1, i32s(&[0, 0, 9, 9, 1, 1, 2, 2]))),
        ("line", cut(102, 2, i32s(&[0, 0, 9, 9]))),
        ("polyline", cut(109, 1, polygon(&[[0, 0], [9, 9]]))),
        ("polygon", cut(110, 1, polygon(&[[0, 0], [9, 9], [0, 9]]))),
        ("polypolygon", cut(111, 1, ring.clone())),
        ("transparent", cut(142, 1, [ring.clone(), u16s(&[50])].concat())),
        ("text", cut(112, 1, [i32s(&[0, 0]), u16s(&[0, 0, 1])].concat())),
        ("text with places", cut(113, 1, [i32s(&[0, 0]), u16s(&[0, 0, 1]), u32s(&[0])].concat())),
        ("stretched text", cut(114, 1, [i32s(&[0, 0]), u16s(&[0]), u32s(&[9]), u16s(&[0, 1])].concat())),
        ("font", action(138, 1, &block(1, &u16s(&[0, 0])))),
        ("colour", cut(133, 1, [u32s(&[0]), vec![1]].concat())),
        ("map mode", action(137, 1, &u16s(&[1, 2]))),
        ("clip", cut(129, 1, i32s(&[0, 0, 9, 9]))),
        ("region clip", cut(130, 1, region.clone())),
        ("set clip", action(128, 1, &region)),
        ("move clip", cut(131, 1, i32s(&[1, 1]))),
        ("bitmap", cut(117, 1, packed_bitmap(2, 2, 24, 0, 16, &[0; 4]))),
        ("masked bitmap", action(120, 1, b"BM")),
        ("gradient", cut(125, 1, [i32s(&[0, 0, 9, 9]), gradient].concat())),
        ("hatch", cut(126, 1, [ring, block(1, &u16s(&[0, 0, 5, 0, 0]))].concat())),
        ("nested", cut(147, 1, file(&[]))),
        ("eps", action(143, 1, &block(2, &[u16s(&[0]), u32s(&[9])].concat()))),
    ]
}

/// A blue rectangle that is drawn after whatever came before it.
fn blue() -> Vec<Vec<u8>> {
    vec![fill_color(0x0000_00FF), rect(0, 0, 100, 100)]
}

fn paths(picture: &Picture) -> usize {
    picture.items.len()
}

#[test]
fn a_block_with_too_little_in_it_leaves_its_action_out_and_the_reader_goes_on() {
    let mut wrong = Vec::new();
    for (name, broken) in families() {
        let picture = parse(&file(&[vec![broken], blue()].concat())).unwrap();
        if picture.report.first().is_none_or(|d| d == Detail::CutShort) || paths(&picture) != 1 {
            wrong.push(format!("{name}: {} items, {:?}", paths(&picture), picture.report.entries()));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_block_that_claims_to_go_past_the_file_ends_the_drawing_with_what_came_before() {
    for (name, broken) in families() {
        let mut lying = broken.clone();
        lying[4..8].copy_from_slice(&0xFFFF_FFF0u32.to_le_bytes());
        let picture = parse(&file(&[blue(), vec![lying], vec![rect(0, 0, 50, 50)]].concat())).unwrap();
        assert_eq!(paths(&picture), 1, "{name}");
        assert_eq!(picture.report.first(), Some(Detail::CutShort), "{name}: {:?}", picture.report);
    }
}

#[test]
fn counts_that_ask_for_more_than_the_block_holds_break_their_action_only() {
    let lying = [
        action(109, 1, &u16s(&[0xFFFF])),
        action(111, 1, &u16s(&[0xFFFF])),
        action(113, 1, &[i32s(&[0, 0]), u16s(&[0, 0, 1]), u32s(&[u32::MAX])].concat()),
        action(112, 2, &[i32s(&[0, 0]), u16s(&[0, 0, 1, 0xFFFF])].concat()),
    ];
    for broken in lying {
        let picture = parse(&file(&[vec![line_color(0, 1), broken], blue()].concat())).unwrap();
        assert_eq!(picture.report.first(), Some(Detail::RecordSkipped), "{:?}", picture.report);
        assert_eq!(paths(&picture), 1);
    }
}

#[test]
fn pushes_past_the_cap_are_reported_and_their_pops_stay_paired() {
    let push = action(139, 1, &u16s(&[0xFFFF]));
    let pop = action(140, 1, &[]);
    let mut actions = vec![fill_color(0x00FF_0000)];
    actions.extend(std::iter::repeat_n(push, 1100));
    actions.push(fill_color(0x0000_00FF));
    actions.extend(std::iter::repeat_n(pop, 1100));
    actions.push(rect(0, 0, 100, 100));
    let picture = parse(&file(&actions)).unwrap();
    assert_eq!(picture.report.first(), Some(Detail::CapReached), "{:?}", picture.report);
    let diacraft_metafile::Drawn::Path(path) = &picture.items[0].drawn else { panic!("a path") };
    assert_eq!(path.fill.as_ref().unwrap().paint, diacraft_metafile::Paint::Solid([255, 0, 0, 255]));
}

#[test]
fn a_million_actions_are_read_and_no_more() {
    let nothing = action(0, 1, &[]);
    let mut actions = vec![fill_color(0x0000_00FF)];
    actions.extend(std::iter::repeat_n(nothing, 1_000_000));
    actions.push(rect(0, 0, 100, 100));
    let picture = parse(&file(&actions)).unwrap();
    assert_eq!((paths(&picture), picture.report.first()), (0, Some(Detail::CapReached)), "{:?}", picture.report);
}

#[test]
fn a_hatch_of_too_many_lines_fills_its_area() {
    let ring = [u16s(&[1]), polygon(&[[0, 0], [400, 0], [400, 300], [0, 300]])].concat();
    let hatch = block(1, &[u16s(&[2, 0x8000, 0, 0, 0]), i32s(&[1]), u16s(&[450])].concat());
    // A map mode step of a thousandth makes the frame a thousand times as wide in the units of the hatch.
    let step = action(137, 1, &map_mode(13, [0, 0], 1, 1000));
    let far = [u16s(&[1]), polygon(&[[0, 0], [400_000, 0], [400_000, 300_000], [0, 300_000]])].concat();
    let picture = parse(&file(&[step, action(126, 1, &[far, hatch.clone()].concat())])).unwrap();
    assert_eq!(picture.report.first(), Some(Detail::CapReached), "{:?}", picture.report);
    assert_eq!(paths(&picture), 1);
    let few = parse(&file(&[action(126, 1, &[ring, hatch].concat())])).unwrap();
    assert!(few.report.first().is_none(), "{:?}", few.report);
}

/// A stream asks for up to 255 pixels with two bytes, so the pixels are counted and not the bytes.
#[test]
fn the_runs_of_a_bitmap_set_no_more_pixels_than_it_has() {
    const RUNS_OF_8: u32 = 1;
    const RUNS_OF_4: u32 = 2;
    let (width, height) = (300, 4);
    let run: &[u8] = &[255, 7];
    let literals = [[0, 254].as_slice(), &[7; 254]].concat();
    let row_end: &[u8] = &[0, 0];
    let rows = [run, run, row_end].concat().repeat(4);
    let streams = [
        ("runs in one row", run.repeat(2000), 300),
        ("literals in one row", literals.repeat(100), 300),
        ("rows filled past their ends, and runs past the last row", [rows.clone(), run.repeat(2000)].concat(), 1200),
        ("rows that are ended for ever", [rows, [run, row_end].concat().repeat(2000)].concat(), 1200),
        ("a jump past the last row", [&[0, 2, 0, 255], &*run.repeat(2000)].concat(), 0),
    ];
    for (name, stream, pixels) in streams {
        for (bits, compression) in [(8, RUNS_OF_8), (4, RUNS_OF_4)] {
            let header = info_header(width, height, bits, compression, u32::try_from(stream.len()).unwrap(), 0);
            let bitmap = [b"BM".to_vec(), vec![0; 12], header, vec![0; 4 << bits], stream.clone()].concat();
            diacraft_metafile::work::reset();
            let picture = parse(&file(&[action(116, 1, &[bitmap, i32s(&[0, 0])].concat())])).unwrap();
            assert_eq!((paths(&picture), picture.report.first()), (1, None), "{name}, {bits} bits: {:?}", picture.report);
            assert_eq!(diacraft_metafile::work::pixels_of_runs(), pixels, "{name}, {bits} bits");
        }
    }
}
