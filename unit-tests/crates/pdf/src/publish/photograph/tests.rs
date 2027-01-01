use super::*;

/// The segment `marker` that holds `content`.
fn segment(marker: u8, content: &[u8]) -> Vec<u8> {
    let length = u16::try_from(content.len() + 2).expect("a short segment").to_be_bytes();
    [&[0xff, marker][..], &length, content].concat()
}

/// The header of a frame of 8 by 8 pixels with components of these names.
fn frame(names: &[u8]) -> Vec<u8> {
    let count = u8::try_from(names.len()).expect("a few components");
    let components = names.iter().flat_map(|name| [*name, 0x11, 0]);
    segment(0xc0, &[8, 0, 8, 0, 8, count].into_iter().chain(components).collect::<Vec<u8>>())
}

/// The first scan, with a 0xff of the picture and a mark where it starts anew in it.
fn scan() -> Vec<u8> {
    [segment(0xda, &[1, 1, 0, 0, 63, 0]), vec![0x12, 0xff, 0x00, 0x34, 0xff, 0xd0, 0x56]].concat()
}

fn table() -> Vec<u8> {
    segment(0xdb, &[7; 65])
}

/// A `JFIF` segment with a small copy of the picture of `side` by `side` pixels.
fn jfif(side: u8) -> Vec<u8> {
    let copy = vec![9; 3 * usize::from(side) * usize::from(side)];
    segment(0xe0, &[&b"JFIF\0"[..], &[1, 2, 1, 0, 96, 0, 96, side, side], &copy[..]].concat())
}

fn file(segments: &[Vec<u8>]) -> Vec<u8> {
    [&START[..], &segments.concat()[..], &END].concat()
}

#[test]
fn what_is_said_about_a_photograph_is_left_out_and_the_picture_is_kept() {
    let place = segment(0xe1, b"Exif\0\0 taken at 48.8584 N, 2.2945 E");
    let owner = segment(0xed, b"Photoshop 3.0\0 by A. Writer");
    let remark = segment(0xfe, b"camera 1234567");
    let whole = file(&[place, jfif(2), owner, table(), remark, frame(&[1, 2, 3]), segment(0xc4, &[1; 30]), scan(), segment(0xfe, b"more"), scan()]);
    let after_the_end = [whole, b"a film of what went on around it".to_vec()].concat();
    let expected = file(&[jfif(0), table(), frame(&[1, 2, 3]), segment(0xc4, &[1; 30]), scan(), scan()]);
    assert_eq!(bare(&after_the_end), Some(expected.clone()));
    assert_eq!(bare(&expected).as_ref(), Some(&expected), "nothing is left to leave out");
}

#[test]
fn an_adobe_segment_is_kept_as_long_as_it_is_to_be() {
    let words = [&b"Adobe"[..], &[0, 100, 0, 0, 0, 0, 1]].concat();
    let longer = segment(0xee, &[&words[..], b"and more"].concat());
    let found = bare(&file(&[longer, table(), frame(&[1, 2, 3]), scan()]));
    assert_eq!(found, Some(file(&[segment(0xee, &words), table(), frame(&[1, 2, 3]), scan()])));
}

#[test]
fn only_colours_that_all_readers_agree_on_are_kept() {
    let of = |segments: &[Vec<u8>]| bare(&file(segments)).is_some();
    assert!(of(&[frame(&[1]), scan()]), "a grey");
    assert!(of(&[frame(&[1, 2, 3]), scan()]));
    assert!(!of(&[frame(&[1, 2, 3, 4]), scan()]), "the four inks of a print");
    assert!(!of(&[frame(b"RGB"), scan()]), "red, green and blue with no word of it");
    assert!(of(&[segment(0xee, b"Adobe\0\x64\0\0\0\0\0"), frame(b"RGB"), scan()]), "and with one");
    let mut deep = frame(&[1]);
    deep[4] = 12;
    assert!(!of(&[deep, scan()]), "12 bits");
}

#[test]
fn a_file_that_is_cut_short_or_out_of_order_is_none() {
    let whole = file(&[jfif(1), table(), frame(&[1, 2, 3]), scan()]);
    assert!(bare(&whole).is_some());
    for length in 0..whole.len() {
        assert_eq!(bare(&whole[..length]), None, "the first {length} bytes");
    }
    assert_eq!(bare(&file(&[scan(), frame(&[1])])), None, "a scan before its frame");
    assert_eq!(bare(&file(&[frame(&[1]), frame(&[1]), scan()])), None, "two frames");
    assert_eq!(bare(&file(&[frame(&[1])])), None, "no scan");
    let mut progressive_by_arithmetic = frame(&[1]);
    progressive_by_arithmetic[1] = 0xca;
    assert_eq!(bare(&file(&[progressive_by_arithmetic, scan()])), None);
    assert_eq!(bare(&[0xff, 0xd8, 0xff, 0xe1, 0, 0]), None, "a segment shorter than its own length");
    assert_eq!(bare(&[&START[..], &[0xff; 9_000]].concat()), None, "marks and no marker");
}

#[test]
fn a_marker_may_stand_after_more_than_one_0xff() {
    let whole = [&START[..], &[0xff, 0xff], &frame(&[1])[..], &scan()[..], &[0xff], &END[..]].concat();
    assert_eq!(bare(&whole), Some(file(&[frame(&[1]), scan()])));
}
