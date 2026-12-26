//! StarView metafiles: each test vector of the page drawn in a picture box of 4 by 3 inches, so 100 units of
//! its header are an inch, and its colours sampled.

use diacraft_render::SkipKind;
use diacraft_testkit_base::tsv;

use crate::painting::picture::pictures::{foreign, picture};
use crate::support::*;

const VECTORS: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../integration-tests/crates/metafile/it/svm/vectors.tsv"));

fn draw_svm(hex: &str) -> Pic {
    let bytes = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect();
    draw(&one_page(vec![picture(0.0, 0.5, 4.0, 3.0, foreign("EnhMetaFile", "image/x-svm", bytes))]))
}

/// The paper inches of a point in the header's units from the frame's left upper corner.
fn paper(u: f64, v: f64) -> (f64, f64) {
    (u / 100.0, 3.5 - v / 100.0)
}

/// Whether a vector's point lies within half a hairline of an outline. A hairline is one unit of the model wide, which is
/// 26 units of these headers: the point at x = 90 lies 10 from an outline on each side.
fn in_a_hairline(name: &str, u: f64) -> bool {
    name == "V3" && u == 90.0
}

#[test]
fn a_hairline_is_one_unit_of_the_model_wide() {
    let row = tsv::rows(VECTORS).into_iter().find(|row| row.get("name") == "V3").unwrap();
    let pic = draw_svm(row.get("bytes"));
    let (x, y) = paper(90.0, 150.0);
    assert!(pic.is(x, y, (0, 0, 255), 10), "{:?}", pic.at(x, y));
}

#[test]
fn every_vector_of_the_page_shows_its_colours() {
    let mut wrong = Vec::new();
    for row in tsv::rows(VECTORS) {
        let Some(colors) = row.option("colors") else { continue };
        let pic = draw_svm(row.get("bytes"));
        for point in colors.split(' ') {
            let mut parts = point.split(',');
            let u: f64 = parts.next().unwrap().parse().unwrap();
            let v: f64 = parts.next().unwrap().parse().unwrap();
            let rgb = u32::from_str_radix(parts.next().unwrap(), 16).unwrap().to_be_bytes();
            let (x, y) = paper(u, v);
            if in_a_hairline(row.get("name"), u) {
                continue;
            }
            if !pic.is(x, y, (rgb[1], rgb[2], rgb[3]), 10) {
                wrong.push(format!("{} at ({u}, {v}): {:?}, expected {:?}", row.get("name"), pic.at(x, y), &rgb[1..]));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_old_form_is_shown_as_a_picture_that_is_not_read() {
    let old = tsv::rows(VECTORS).into_iter().find(|row| row.get("name") == "V26").unwrap();
    let pic = draw_svm(old.get("bytes"));
    assert_eq!(pic.r.count(SkipKind::MetafilePlaceholder), 1, "{:?}", pic.r.skipped);
}
