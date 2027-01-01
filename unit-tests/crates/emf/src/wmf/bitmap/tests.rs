use std::sync::Arc;

use diacraft_metafile::{BitmapItem, Image};
use kurbo::{BezPath, Rect};

use super::*;
use crate::wmf::units::Units;

const WHITE: [u8; 3] = [255, 255, 255];

fn units() -> Units {
    Units::new(1.0, 1.0)
}

/// A bitmap of `width` by `height` pixels whose quad is `quad`, in the picture's pixels.
fn item(width: u32, height: u32, rgba: &[u8], quad: [[f64; 2]; 3]) -> BitmapItem {
    BitmapItem { image: Image::Rgba { width, height, data: Arc::new(rgba.to_vec()) }, src: None, quad }
}

fn upright(w: f64, h: f64) -> [[f64; 2]; 3] {
    [[0.0, 0.0], [w, 0.0], [0.0, h]]
}

/// The picture `item` over `paper`, with nothing drawn before it.
fn place(item: &BitmapItem, units: Units, clip: &[(BezPath, bool)], tints: &[&Tint], paper: [u8; 3]) -> Result<Option<Placed>, ExportError> {
    place_with(item, units, clip, tints, paper, None)
}

/// The pixels of a 24-bit DIB, rows from the top, as red, green, blue.
fn rows(dib: &[u8], width: u32, height: u32) -> Vec<[u8; 3]> {
    let stride = (width as usize * 3).div_ceil(4) * 4;
    let mut out = Vec::new();
    for y in (0..height as usize).rev() {
        for x in 0..width as usize {
            let at = 40 + y * stride + x * 3;
            out.push([dib[at + 2], dib[at + 1], dib[at]]);
        }
    }
    out
}

#[test]
fn a_dib_has_a_40_byte_header_and_rows_from_the_bottom_padded_to_4_bytes() {
    let made = dib24(1, 2, &[1, 2, 3, 4, 5, 6]).unwrap();
    assert_eq!(made.len(), 40 + 8);
    assert_eq!(&made[..16], &[40, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 1, 0, 24, 0]);
    assert_eq!(&made[40..], &[6, 5, 4, 0, 3, 2, 1, 0]);
}

#[test]
fn an_upright_picture_keeps_its_pixels_over_the_paper() {
    let b = item(2, 1, &[255, 0, 0, 255, 0, 0, 255, 128], upright(96.0, 48.0));
    let made = place(&b, units(), &[], &[], WHITE).unwrap().unwrap();
    assert_eq!((made.width, made.height, made.dest), (2, 1, Rect::new(0.0, 0.0, 1440.0, 720.0)));
    assert_eq!(rows(&made.dib, 2, 1), [[255, 0, 0], [127, 127, 255]]);
    let made = place(&b, units(), &[], &[], [255, 255, 0]).unwrap().unwrap();
    assert_eq!(rows(&made.dib, 2, 1)[1], [127, 127, 128]);
}

#[test]
fn a_mirrored_picture_turns_its_pixels_and_keeps_a_positive_box() {
    let pixels = [1, 0, 0, 255, 2, 0, 0, 255, 3, 0, 0, 255, 4, 0, 0, 255];
    let b = item(2, 2, &pixels, [[96.0, 96.0], [0.0, 96.0], [96.0, 0.0]]);
    let made = place(&b, units(), &[], &[], WHITE).unwrap().unwrap();
    assert_eq!(made.dest, Rect::new(0.0, 0.0, 1440.0, 1440.0));
    let red: Vec<u8> = rows(&made.dib, 2, 2).iter().map(|p| p[0]).collect();
    assert_eq!(red, [4, 3, 2, 1]);
}

#[test]
fn only_the_source_rectangle_is_kept() {
    let pixels = [1, 0, 0, 255, 2, 0, 0, 255, 3, 0, 0, 255, 4, 0, 0, 255];
    let mut b = item(2, 2, &pixels, upright(96.0, 96.0));
    b.src = Some([1.0, 0.0, 1.0, 2.0]);
    let made = place(&b, units(), &[], &[], WHITE).unwrap().unwrap();
    assert_eq!((made.width, made.height), (1, 2));
    assert_eq!(rows(&made.dib, 1, 2), [[2, 0, 0], [4, 0, 0]]);
}

#[test]
fn a_see_through_pixel_is_a_tint_and_an_opaque_one_is_not() {
    assert_eq!(tint_color(&item(1, 1, &[0, 0, 255, 128], upright(1.0, 1.0))), Some([0, 0, 255, 128]));
    assert_eq!(tint_color(&item(1, 1, &[0, 0, 255, 255], upright(1.0, 1.0))), None);
    assert_eq!(tint_color(&item(2, 1, &[0; 8], upright(1.0, 1.0))), None);
}

#[test]
fn a_tint_is_mixed_in_within_its_clip() {
    let b = item(1, 1, &[255, 0, 0, 255], upright(96.0, 96.0));
    let half = Rect::new(720.0, 0.0, 1440.0, 1440.0);
    let tint = Tint { color: [0, 0, 255, 128], area: rect_path(Rect::new(0.0, 0.0, 1440.0, 1440.0)), clip: vec![(rect_path(half), false)] };
    let made = place(&b, units(), &[], &[&tint], WHITE).unwrap().unwrap();
    assert_eq!((made.width, made.height), (96, 96), "96 to the inch");
    let px = rows(&made.dib, 96, 96);
    assert_eq!(px[48 * 96 + 24], [255, 0, 0]);
    let mixed = px[48 * 96 + 72];
    assert!(mixed[0].abs_diff(127) <= 1 && mixed[1] == 0 && mixed[2].abs_diff(128) <= 1, "{mixed:?}");
}

fn rect_path(r: Rect) -> BezPath {
    kurbo::Shape::to_path(&r, 0.1)
}

#[test]
fn a_picture_cut_to_nothing_is_left_out() {
    let b = item(1, 1, &[255, 0, 0, 255], upright(96.0, 96.0));
    let far = vec![(rect_path(Rect::new(5000.0, 5000.0, 6000.0, 6000.0)), false), (rect_path(Rect::new(0.0, 0.0, 10.0, 10.0)), false)];
    assert!(place(&b, units(), &far, &[], WHITE).unwrap().is_none());
}

#[test]
fn a_very_large_picture_is_drawn_no_larger_than_the_caps() {
    // 40 in at 96 to the inch is 3,840 pixels a side, 14.7 million: within the cap. 100 in would be 92 million.
    let u = Units::new(100.0, 100.0);
    let b = item(1, 1, &[255, 0, 0, 255], [[0.0, 0.0], [9600.0, 0.0], [0.0, 9599.0]]);
    let turned = vec![(rect_path(Rect::new(0.0, 0.0, 32_000.0, 32_000.0)), false)];
    let skew = BitmapItem { quad: [[0.0, 0.0], [9600.0, 1.0], [0.0, 9599.0]], ..b };
    let made = place(&skew, u, &turned, &[], WHITE).unwrap().unwrap();
    let pixels = u64::from(made.width) * u64::from(made.height);
    assert!(pixels <= crate::limits::MAX_PICTURE_PIXELS && pixels > 15_000_000, "{} by {}", made.width, made.height);
}
