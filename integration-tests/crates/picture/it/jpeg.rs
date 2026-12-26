//! The JPG writer: the markers of each kind of file, and what a reader gets back from it.

use diacraft_picture::write::{jpeg, picture};
use diacraft_picture::{Choices, Common, JpegChoices, JpegColor, JpegOperation, PictureError, Pixels};
use zune_core::bytestream::ZCursor;
use zune_core::colorspace::ColorSpace;
use zune_core::options::DecoderOptions;

const OPERATIONS: [JpegOperation; 2] = [JpegOperation::Baseline, JpegOperation::Progressive];

/// The frame markers of a baseline and of a progressive file.
const SOF0: u8 = 0xC0;
const SOF2: u8 = 0xC2;

/// The colours of the flat squares: red, green, blue, white and black.
const SQUARES: [[u8; 3]; 5] = [[255, 0, 0], [0, 255, 0], [0, 0, 255], [255, 255, 255], [0, 0, 0]];

/// The five squares of 16 pixels a side, in a row.
fn squares(ppi: (f64, f64)) -> Pixels {
    let mut rgba = Vec::new();
    for _ in 0..16 {
        for [r, g, b] in SQUARES {
            for _ in 0..16 {
                rgba.extend([r, g, b, 255]);
            }
        }
    }
    Pixels::new(80, 16, rgba, ppi).unwrap()
}

/// The `channels` samples of the pixel in the middle of square `at`.
fn middle(samples: &[u8], at: usize, channels: usize) -> Vec<u8> {
    samples[(8 * 80 + at * 16 + 8) * channels..][..channels].to_vec()
}

/// Detail that a low quality loses.
fn detail() -> Pixels {
    let mut rgba = Vec::new();
    for y in 0..64_u32 {
        for x in 0..64_u32 {
            let value = |n: u32| u8::try_from((x * n + y * y) % 256).unwrap();
            rgba.extend([value(7), value(13), value(29), 255]);
        }
    }
    Pixels::new(64, 64, rgba, (96.0, 96.0)).unwrap()
}

fn written(pixels: &Pixels, operation: JpegOperation, color: JpegColor, quality: u8) -> Vec<u8> {
    jpeg(pixels, &JpegChoices { operation, color, quality }).unwrap()
}

/// The marker and the data of each segment up to the first scan.
fn segments(bytes: &[u8]) -> Vec<(u8, &[u8])> {
    assert_eq!(bytes[..2], [0xFF, 0xD8], "the start of the image");
    let mut at = 2;
    let mut found = Vec::new();
    loop {
        assert_eq!(bytes[at], 0xFF, "a marker at {at}");
        let marker = bytes[at + 1];
        let length = usize::from(u16::from_be_bytes([bytes[at + 2], bytes[at + 3]]));
        found.push((marker, &bytes[at + 4..at + 2 + length]));
        if marker == 0xDA {
            return found;
        }
        at += 2 + length;
    }
}

/// The data of the segment of `marker`, if the file has one.
fn segment(bytes: &[u8], marker: u8) -> Option<&[u8]> {
    segments(bytes).into_iter().find(|&(found, _)| found == marker).map(|(_, data)| data)
}

/// The sampling factors of each component in the frame header of `marker`.
fn sampling(bytes: &[u8], marker: u8) -> Vec<u8> {
    let frame = segment(bytes, marker).unwrap_or_else(|| panic!("no frame of marker {marker:#x}"));
    frame[6..].chunks(3).take(usize::from(frame[5])).map(|component| component[1]).collect()
}

/// What a reader decodes, in `space`.
fn decoded(bytes: &[u8], space: ColorSpace) -> Vec<u8> {
    let options = DecoderOptions::default().jpeg_set_out_colorspace(space);
    zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(bytes), options).decode().unwrap()
}

fn assert_close(got: &[u8], wanted: &[u8], within: u8, what: &str) {
    assert_eq!(got.len(), wanted.len(), "{what}");
    assert!(got.iter().zip(wanted).all(|(&got, &wanted)| got.abs_diff(wanted) <= within), "{what}: {got:?} for {wanted:?}");
}

#[test]
fn quality_100_in_baseline_is_a_frame_of_sof0() {
    let file = written(&squares((96.0, 96.0)), JpegOperation::Baseline, JpegColor::Rgb, 100);
    assert!(segment(&file, SOF0).is_some());
    assert!(segment(&file, SOF2).is_none());
}

#[test]
fn a_quality_past_100_is_refused_and_one_of_0_is_the_encoders_least() {
    let pixels = squares((96.0, 96.0));
    let choices = JpegChoices { quality: 101, ..JpegChoices::default() };
    assert_eq!(jpeg(&pixels, &choices), Err(PictureError::Refused("JPG quality is 0 to 100".to_owned())));
    let least = written(&pixels, JpegOperation::Baseline, JpegColor::Rgb, 0);
    assert_eq!(least, written(&pixels, JpegOperation::Baseline, JpegColor::Rgb, 1));
}

#[test]
fn each_kind_of_file_has_its_frame_and_its_components() {
    let pixels = squares((96.0, 96.0));
    let kinds: [(JpegColor, &[u8]); 4] = [
        (JpegColor::Rgb, &[0x11, 0x11, 0x11]),
        (JpegColor::Ycc, &[0x22, 0x11, 0x11]),
        (JpegColor::Gray, &[0x11]),
        (JpegColor::Cmyk, &[0x11, 0x11, 0x11, 0x11]),
    ];
    for operation in OPERATIONS {
        let (marker, other) = if operation == JpegOperation::Baseline { (SOF0, SOF2) } else { (SOF2, SOF0) };
        for (color, wanted) in kinds {
            let file = written(&pixels, operation, color, 75);
            assert_eq!(sampling(&file, marker), wanted, "{operation:?} {color:?}");
            assert!(segment(&file, other).is_none(), "{operation:?} {color:?}");
        }
    }
}

#[test]
fn one_and_three_components_hold_the_resolution_in_a_jfif_segment() {
    let pixels = squares((300.0, 120.0));
    for color in [JpegColor::Rgb, JpegColor::Ycc, JpegColor::Gray] {
        let file = written(&pixels, JpegOperation::Baseline, color, 75);
        let jfif = segment(&file, 0xE0).expect("a JFIF segment");
        assert_eq!(&jfif[..5], b"JFIF\0");
        // The unit is the inch, then across and down.
        assert_eq!(jfif[7..12], [1, 1, 44, 0, 120], "{color:?}");
        assert!(segment(&file, 0xE1).is_none() && segment(&file, 0xEE).is_none(), "{color:?}");
    }
}

#[test]
fn a_cmyk_file_has_the_adobe_mark_an_exif_resolution_and_no_jfif() {
    for operation in OPERATIONS {
        let file = written(&squares((300.0, 120.0)), operation, JpegColor::Cmyk, 75);
        assert!(segment(&file, 0xE0).is_none(), "a JFIF segment describes one or three components only");
        let adobe = segment(&file, 0xEE).expect("an APP14 segment");
        assert_eq!(&adobe[..5], b"Adobe");
        assert_eq!(adobe[11], 0, "no colour transform");
        let exif = segment(&file, 0xE1).expect("an Exif segment");
        assert_eq!(&exif[..8], b"Exif\0\0MM");
        let rationals: Vec<u32> = exif[exif.len() - 16..].as_chunks::<4>().0.iter().map(|&four| u32::from_be_bytes(four)).collect();
        assert_eq!(rationals, [300, 1, 120, 1]);
    }
}

#[test]
fn flat_squares_come_back_within_3_levels_in_rgb_color() {
    for operation in OPERATIONS {
        let samples = decoded(&written(&squares((96.0, 96.0)), operation, JpegColor::Rgb, 100), ColorSpace::RGB);
        for (at, wanted) in SQUARES.iter().enumerate() {
            assert_close(&middle(&samples, at, 3), wanted, 3, &format!("{operation:?} square {at}"));
        }
    }
}

#[test]
fn grayscale_is_the_lightness_by_299_587_and_114() {
    for operation in OPERATIONS {
        let samples = decoded(&written(&squares((96.0, 96.0)), operation, JpegColor::Gray, 100), ColorSpace::Luma);
        for (at, wanted) in [76, 150, 29, 255, 0].into_iter().enumerate() {
            assert_close(&middle(&samples, at, 1), &[wanted], 2, &format!("{operation:?} square {at}"));
        }
    }
}

#[test]
fn cmyk_white_is_no_ink_and_black_is_black_ink_alone() {
    // A reader of an Adobe file gets the ink amounts as they are stored: inverted, so 255 is no ink.
    let samples = decoded(&written(&squares((96.0, 96.0)), JpegOperation::Baseline, JpegColor::Cmyk, 100), ColorSpace::CMYK);
    let wanted = [[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255], [255, 255, 255, 255], [255, 255, 255, 0]];
    for (at, wanted) in wanted.iter().enumerate() {
        assert_close(&middle(&samples, at, 4), wanted, 2, &format!("square {at}"));
    }
}

#[test]
fn quality_10_75_and_100_give_files_of_rising_size() {
    let sizes = [10, 75, 100].map(|quality| written(&detail(), JpegOperation::Baseline, JpegColor::Rgb, quality).len());
    assert!(sizes[0] < sizes[1] && sizes[1] < sizes[2], "{sizes:?}");
}

#[test]
fn the_same_picture_gives_the_same_bytes() {
    let choices = JpegChoices { operation: JpegOperation::Progressive, color: JpegColor::Cmyk, quality: 75 };
    assert_eq!(jpeg(&detail(), &choices).unwrap(), jpeg(&detail(), &choices).unwrap());
}

#[test]
fn a_jpg_has_no_see_through_pixel_and_shows_the_background() {
    let yellow = Common { background: [255, 255, 0], ..Common::default() };
    let see_through = Common { transparent_color: Some([255, 0, 0]), ..Common::default() };
    let choices = Choices::Jpeg(JpegChoices::default());
    let holed = Pixels::new(2, 1, vec![0, 0, 0, 0, 255, 0, 0, 255], (96.0, 96.0)).unwrap();
    let filled = Pixels::new(2, 1, vec![255, 255, 0, 255, 255, 0, 0, 255], (96.0, 96.0)).unwrap();
    let under = picture(holed.clone(), &yellow, &choices).unwrap();
    assert_eq!(under, picture(filled.clone(), &yellow, &choices).unwrap());
    assert_eq!(picture(filled.clone(), &see_through, &choices).unwrap(), picture(filled, &Common::default(), &choices).unwrap());
}
