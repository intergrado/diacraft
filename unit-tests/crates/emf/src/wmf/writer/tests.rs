use super::*;

fn square() -> Vec<Vec<[i16; 2]>> {
    vec![vec![[0, 0], [10, 0], [10, 10], [0, 10]]]
}

/// The records after both headers, as function and parameter words.
fn records(bytes: &[u8]) -> Vec<(u16, Vec<u16>)> {
    let word = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
    let mut out = Vec::new();
    let mut at = 40;
    while at < bytes.len() {
        let size = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
        assert!(size >= 3, "a record of {size} words at {at}");
        out.push((word(at + 4), (3..size).map(|i| word(at + 2 * i)).collect()));
        at += 2 * size;
    }
    out
}

#[test]
fn the_headers_state_the_size_the_objects_and_the_largest_record() {
    let mut w = Writer::new([20, 10], 1 << 20).unwrap();
    w.fill(&square(), false, 0x0000_00FF).unwrap();
    let bytes = w.finish(1440).unwrap();
    let word = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
    assert_eq!([word(0), word(2)], [0xCDD7, 0x9AC6]);
    assert_eq!([word(6), word(8), word(10), word(12), word(14)], [0, 0, 20, 10, 1440]);
    assert_eq!(word(20), (0..10).fold(0, |sum, i| sum ^ word(2 * i)));
    assert_eq!(usize::from(word(28)) * 2, bytes.len() - 22);
    assert_eq!(word(32), 3, "the null pen, the null brush and the brush");
    let largest = records(&bytes).iter().map(|(_, p)| p.len() + 3).max().unwrap();
    assert_eq!(usize::from(word(34)), largest);
    assert_eq!(records(&bytes).last().unwrap().0, 0);
}

#[test]
fn a_brush_is_replaced_in_the_slot_of_the_one_before() {
    let mut w = Writer::new([20, 10], 1 << 20).unwrap();
    for color in [1, 2, 2, 3] {
        w.fill(&square(), false, color).unwrap();
    }
    let recs = records(&w.finish(1440).unwrap());
    assert_eq!(recs.iter().filter(|(f, _)| *f == 0x02FC).count(), 4, "the null brush and three colours");
    assert_eq!(recs.iter().filter(|(f, _)| *f == 0x01F0).count(), 3, "two replaced and the last at the end");
    assert!(recs.iter().filter(|(f, _)| *f == 0x01F0).all(|(_, p)| p == &[2]));
}

#[test]
fn a_clip_is_saved_and_restored_once_for_the_items_under_it() {
    let mut w = Writer::new([20, 10], 1 << 20).unwrap();
    w.clip_to(Some([1, 2, 3, 4])).unwrap();
    w.fill(&square(), false, 1).unwrap();
    w.clip_to(Some([1, 2, 3, 4])).unwrap();
    w.fill(&square(), false, 1).unwrap();
    w.clip_to(None).unwrap();
    w.fill(&square(), false, 1).unwrap();
    let recs = records(&w.finish(1440).unwrap());
    let of = |f: u16| recs.iter().filter(|(g, _)| *g == f).count();
    assert_eq!((of(0x001E), of(0x0127)), (1, 1));
    let cut = recs.iter().find(|(f, _)| *f == 0x0416).unwrap();
    assert_eq!(cut.1, [4, 3, 2, 1], "bottom, right, top, left");
    assert_eq!(recs.iter().find(|(f, _)| *f == 0x0127).unwrap().1, [0xFFFF]);
    // The brush selected inside the clip is selected again after it.
    let after = recs.iter().position(|(f, _)| *f == 0x0127).unwrap();
    assert!(recs[after..].iter().any(|(f, p)| *f == 0x012D && p == &[2]));
}

#[test]
fn a_clip_still_open_is_restored_at_the_end() {
    let mut w = Writer::new([20, 10], 1 << 20).unwrap();
    w.clip_to(Some([1, 2, 3, 4])).unwrap();
    w.fill(&square(), false, 1).unwrap();
    let recs = records(&w.finish(1440).unwrap());
    assert!(recs.iter().any(|(f, _)| *f == 0x0127));
}

#[test]
fn a_file_stops_at_the_byte_cap() {
    let mut w = Writer::new([20, 10], 200).unwrap();
    let long: Vec<[i16; 2]> = (0..100).map(|i| [i, i % 7]).collect();
    let why = w.fill(&[long], false, 1).unwrap_err();
    assert!(matches!(&why, ExportError::TooLarge(words) if words == "the WMF picture would pass 200 bytes"), "{why:?}");
}

#[test]
fn the_table_holds_65535_objects_and_no_more() {
    let mut w = Writer::new([20, 10], 1 << 20).unwrap();
    w.slots = vec![true; 65_534];
    assert_eq!(w.alloc().unwrap(), 65_534);
    let why = w.alloc().unwrap_err();
    assert!(matches!(&why, ExportError::TooLarge(words) if words == "the WMF picture would hold more than 65,535 objects"), "{why:?}");
}

#[test]
fn a_figure_past_what_a_record_counts_is_written_in_pieces() {
    let mut w = Writer::new([20, 10], 1 << 24).unwrap();
    let long: Vec<[i16; 2]> = (0..40_000).map(|i: i32| [i16::try_from(i % 100).unwrap(), i16::try_from(i / 100).unwrap()]).collect();
    w.stroke(&[(long, true)], Pen { style: 0, width: 1, color: 0 }).unwrap();
    let recs = records(&w.finish(1440).unwrap());
    let lines: Vec<usize> = recs.iter().filter(|(f, _)| *f == 0x0325).map(|(_, p)| usize::from(p[0])).collect();
    assert_eq!(lines, [32_767, 7_235], "each starts where the one before ends, and the last returns to the start");
}
