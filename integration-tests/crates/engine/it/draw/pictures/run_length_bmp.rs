//! A BMP stored as run lengths, and a TIFF in fax compression, through the engine (BMP): an insertion says
//! whether it is drawn, and an export holds its pixels. The files are made in code.

use diacraft_picture::write::tiff;
use diacraft_picture::{ColorFormat, Pixels, Reduction, TiffChoices, TiffCompression};
use serde_json::{Value, json};

use super::bmp_alpha::{exported_pixel, with_picture};
use crate::draw::shapes::edit_foreign::Dir;
use crate::run;

/// A green bitmap of 4 by 4 pixels of 8 bits as run lengths, its table black and green. A negative `height` says it runs from the top.
fn green(height: i32) -> Vec<u8> {
    let data: Vec<u8> = [4, 1, 0, 0].repeat(4).into_iter().chain([0, 1]).collect();
    let mut out = b"BM".to_vec();
    out.extend(u32::try_from(62 + data.len()).unwrap().to_le_bytes());
    out.extend([0; 4]);
    for field in [62u32, 40, 4] {
        out.extend(field.to_le_bytes());
    }
    out.extend(height.to_le_bytes());
    out.extend([1, 0, 8, 0]);
    for field in [1u32, 0, 0, 0, 2, 0, 0, 0x00_FF00] {
        out.extend(field.to_le_bytes());
    }
    out.extend(data);
    out
}

#[test]
fn a_run_length_bmp_is_drawn_and_a_top_down_one_says_that_it_is_not() {
    let dir = Dir::new();
    let (mut s, _, answer) = with_picture(&dir, "green.bmp", &green(4));
    assert_eq!((&answer["drawn"], &answer["note"]), (&json!(true), &Value::Null), "{answer}");
    let out = dir.path("a.png");
    run(&mut s, "file.export", json!({"path": out, "dpi": 96}));
    assert_eq!(exported_pixel(&std::fs::read(&out).unwrap(), 2.0, 2.0), [0, 255, 0, 255]);
    let (_, _, answer) = with_picture(&dir, "down.bmp", &green(-4));
    assert_eq!(answer["drawn"], json!(false), "{answer}");
    let note = answer["note"].as_str().unwrap_or_default();
    assert!(note.contains("a BMP that DiaCraft does not draw"), "{answer}");
}

#[test]
fn a_tiff_in_fax_compression_is_drawn_and_has_no_note() {
    let black = [0, 0, 0, 255].repeat(16);
    let picture = Pixels::new(4, 4, black, (96.0, 96.0)).unwrap();
    let choices = TiffChoices { compression: TiffCompression::Group4, color: ColorFormat::Bilevel, reduction: Reduction::None };
    let dir = Dir::new();
    let (mut s, _, answer) = with_picture(&dir, "black.tif", &tiff(&picture, &choices).unwrap());
    assert_eq!((&answer["drawn"], &answer["note"]), (&json!(true), &Value::Null), "{answer}");
    let out = dir.path("a.png");
    run(&mut s, "file.export", json!({"path": out, "dpi": 96}));
    assert_eq!(exported_pixel(&std::fs::read(&out).unwrap(), 2.0, 2.0), [0, 0, 0, 255]);
}
