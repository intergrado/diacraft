use std::sync::Arc;

use diacraft_doc::{Media, RawAttrs};

use super::*;

/// A metafile in memory with the records `records`.
fn metafile(records: &[Vec<u8>]) -> Vec<u8> {
    let body = records.concat();
    let words = u32::try_from(9 + body.len() / 2).unwrap();
    let head = [1u16, 9, 0x300].iter().flat_map(|v| v.to_le_bytes()).chain(words.to_le_bytes()).chain([0, 0, 7, 0, 0, 0, 0, 0]);
    head.chain(body).collect()
}

fn record(function: u16, args: &[i16]) -> Vec<u8> {
    let words = u32::try_from(args.len()).unwrap() + 3;
    let args = args.iter().flat_map(|arg| arg.to_le_bytes());
    words.to_le_bytes().into_iter().chain(function.to_le_bytes()).chain(args).collect()
}

/// A metafile whose window is `wide` by `high` units from the corner `at`.
fn windowed(at: [i16; 2], wide: i16, high: i16) -> Vec<u8> {
    metafile(&[record(0x020B, &[at[1], at[0]]), record(0x020C, &[high, wide]), record(0, &[])])
}

/// The record for a box and its units to the inch, before `rest`.
fn placed(corners: [i16; 4], units: u16, rest: &[u8]) -> Vec<u8> {
    let mut out = vec![0xD7, 0xCD, 0xC6, 0x9A, 0, 0];
    corners.iter().for_each(|corner| out.extend(corner.to_le_bytes()));
    out.extend(units.to_le_bytes());
    out.extend([0; 4]);
    let sum = out.as_chunks::<2>().0.iter().fold(0u16, |sum, word| sum ^ u16::from_le_bytes(*word));
    out.extend(sum.to_le_bytes());
    out.extend(rest);
    out
}

#[test]
fn the_record_goes_with_the_size_it_says_and_comes_back_as_it_was() {
    for (at, wide, high, units, extents) in [
        ([0, 0], 1000, 500, 500, [5080, 2540]),
        ([-40, 25], 1440, 720, 1440, [2540, 1270]),
        ([0, 0], 12_345, 6_789, 1000, [31_356, 17_244]),
        ([0, 0], 32_767, 16_000, 2540, [32_767, 16_000]),
    ] {
        let plain = windowed(at, wide, high);
        let file = placed([at[0], at[1], at[0] + wide, at[1] + high], units, &plain);
        assert_eq!(without_record(&file), Some((&plain[..], extents)), "{wide} by {high} at {units}");
        assert_eq!(with_record(&plain, extents).as_deref(), Some(&file[..]), "{wide} by {high} at {units}");
    }
}

#[test]
fn a_size_that_is_not_the_windows_gets_a_box_of_its_own() {
    let plain = windowed([0, 0], 1000, 1000);
    for extents in [[5080, 2540], [2_540_000, 1_270_000], [1, 1]] {
        let file = with_record(&plain, extents).expect("a record");
        let (rest, back) = without_record(&file).expect("the record");
        assert_eq!(rest, plain);
        for (was, is) in extents.into_iter().zip(back) {
            assert!(f64::from(was.abs_diff(is)) <= (f64::from(was) * 0.01).max(3.0), "{extents:?} came back as {back:?}");
        }
    }
}

#[test]
fn a_metafile_that_sets_no_window_stays_as_it_is() {
    let no_window = metafile(&[record(0x0213, &[10, 10]), record(0, &[])]);
    assert_eq!(without_record(&placed([0, 0, 1000, 500], 500, &no_window)), None, "its record is all that places it");
    assert_eq!(with_record(&no_window, [5080, 2540]), None, "no box is known for a record");
}

#[test]
fn hostile_bytes_have_no_other_form() {
    let plain = windowed([0, 0], 1000, 500);
    let whole = placed([0, 0, 1000, 500], 500, &plain);
    for cut in 0..whole.len().min(60) {
        let _ = without_record(&whole[..cut]);
        let _ = with_record(&plain[..cut.min(plain.len())], [5080, 2540]);
    }
    for (corners, units) in [([0, 0, 0, 500], 500), ([0, 0, 1000, 500], 0)] {
        assert_eq!(without_record(&placed(corners, units, &plain)), None, "a box of {corners:?} at {units}");
    }
    assert_eq!(without_record(&plain), None, "no record");
    assert_eq!(with_record(&whole, [5080, 2540]), None, "a record is there");
    assert_eq!(with_record(b"\x89PNG", [5080, 2540]), None);
    assert_eq!(with_record(&plain, [u32::MAX, 1]).and_then(|file| without_record(&file).map(|_| ())), None, "a size past what a record says");
}

#[test]
fn the_extents_are_a_size_for_two_mapping_modes_and_a_metafile_with_no_record() {
    let plain = windowed([0, 0], 1000, 500);
    let foreign = |bytes: &[u8], attrs: &[(&str, &str)]| ForeignData {
        attrs: RawAttrs::from_pairs(attrs.iter().copied()),
        picture: Some(Arc::new(Media { part: Arc::from("image1.emf"), content_type: Arc::from("image/x-emf"), bytes: Arc::from(bytes) })),
        ..ForeignData::default()
    };
    let size = |mode, x, y| [("MappingMode", mode), ("ExtentX", x), ("ExtentY", y)];
    assert_eq!(stated_inches(&foreign(&plain, &size("8", "5080", "2540"))), Some((2.0, 1.0)));
    assert_eq!(stated_extents(&foreign(&plain, &size("7", "5080", "2540"))), Some([5080, 2540]));
    for attrs in [size("1", "5080", "2540"), size("8", "0", "2540"), size("8", "-5", "2540"), size("8", "x", "2540"), size("", "5080", "2540")] {
        assert_eq!(stated_extents(&foreign(&plain, &attrs)), None, "{attrs:?}");
    }
    let whole = placed([0, 0, 1000, 500], 500, &plain);
    assert_eq!(stated_extents(&foreign(&whole, &size("8", "10", "10"))), None, "the record says the size");
    assert_eq!(stated_extents(&ForeignData::default()), None);
}
