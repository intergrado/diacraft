//! **A picture that a PNG stands for, over save after save into one file**: each file shows the original with one PNG part and one part of DiaCraft's own, as
//! the first one did. The drawing keeps the picture as it was put there, by its bytes and with no relationship named, and each save has the file and the model that the save before it wrote.
//!
//! A session draws the PNG again for each save, so it is given anew each time: the same bytes, or others when the frame changed. Every input is built in code.

use std::sync::Arc;

use diacraft_doc::{Document, Media};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use diacraft_testkit::picture::{SVG_RED, webp_2x2};
use diacraft_vsdx::{OriginalBytes, WriteOptions, Written, write_with};

use crate::read_ok;
use crate::support::spliced::save_into;
use crate::write::model::model_writer::{NOW, new_picture_shape, parts, picture};

/// The further saves of each case.
const SAVES: u8 = 4;

/// The two kinds that a PNG stands for.
fn originals() -> [Arc<Media>; 2] {
    [("media/image1.svg", "image/svg+xml", SVG_RED.to_vec()), ("media/image1.webp", "image/webp", webp_2x2())]
        .map(|(part, kind, bytes)| Arc::new(Media { part: Arc::from(part), content_type: Arc::from(kind), bytes: Arc::from(bytes) }))
}

/// The bytes of a PNG as the reader tells one: its signature, and `n` after it.
fn png(n: u8) -> Vec<u8> {
    vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, n]
}

fn options() -> WriteOptions {
    WriteOptions { now: Some(NOW), ..WriteOptions::default() }
}

/// `doc` with the shape 20 of its first page showing `original`.
fn with_the_picture(mut doc: Document, original: &Arc<Media>) -> Document {
    Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.push(Arc::new(new_picture_shape(20, original)));
    doc
}

/// Saves `doc` into `before`, with a PNG of the bytes `png(n)` drawn for this save.
fn saved(doc: &Document, original: &Arc<Media>, n: u8, before: &(Vec<u8>, Document)) -> Written {
    let mut doc = doc.clone();
    doc.stand_ins.insert(Arc::clone(original), picture("", &png(n)), false);
    save_into(&doc, &OriginalBytes { bytes: &before.0, baseline: Some(&before.1) }, &options()).unwrap_or_else(|e| panic!("the save refused: {e}"))
}

/// What is wrong with `file`, which is to show `original` on the shape 20 with one picture part, `png(n)`, and one original beside it.
fn wrong(file: &[u8], original: &Media, n: u8) -> Vec<String> {
    let mut found = Vec::new();
    let (back, _) = read_ok(file);
    let page = back.pages.get(0).unwrap();
    let shown = page.shapes.iter().find(|s| s.id == 20).and_then(|s| s.foreign.as_ref()?.picture.clone());
    match shown {
        Some(shown) if (&shown.content_type, &shown.bytes) == (&original.content_type, &original.bytes) => {}
        Some(shown) => found.push(format!("the file shows {} of {} bytes", shown.content_type, shown.bytes.len())),
        None => found.push("the file shows no picture".to_owned()),
    }
    let parts = parts(file);
    let media: Vec<(&String, &Vec<u8>)> = parts.iter().filter(|(name, _)| name.contains("/media/")).collect();
    if media.iter().map(|(_, bytes)| (*bytes).clone()).collect::<Vec<_>>() != [png(n)] {
        found.push(format!("the picture parts are {:?}", media.iter().map(|(name, _)| name).collect::<Vec<_>>()));
    }
    let beside = parts.iter().filter(|(name, bytes)| name.contains("/blob") && ***bytes == *original.bytes).count();
    if beside != 1 {
        found.push(format!("{beside} parts hold the original"));
    }
    found
}

/// Four saves of the picture into `first`, with a box more before each when `changes`, and a PNG of other bytes for each when `redrawn`. Lists what is wrong after each.
fn four_saves(case: &str, doc: &Document, original: &Arc<Media>, first: Written, (changes, redrawn): (bool, bool)) -> Vec<String> {
    let mut doc = doc.clone();
    let mut before = (first.bytes, first.document);
    let mut found: Vec<String> = wrong(&before.0, original, 0).into_iter().map(|what| format!("{case}, the first file: {what}")).collect();
    for number in 1..=SAVES {
        if changes {
            let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
            page.shapes.push(Arc::new(diacraft_doc::Shape::new(100 + u32::from(number))));
        }
        let n = if redrawn { number } else { 0 };
        let written = saved(&doc, original, n, &before);
        found.extend(wrong(&written.bytes, original, n).into_iter().map(|what| format!("{case}, save {number}: {what}")));
        before = (written.bytes, written.document);
    }
    found
}

/// Every case of both kinds: no change, a box more, and with it another PNG for each save.
fn every_case(first: impl Fn(&Arc<Media>) -> (Document, Written)) {
    let mut found = Vec::new();
    for original in originals() {
        let (doc, _) = first(&original);
        for (name, how) in [("no change", (false, false)), ("a box more", (true, false)), ("a box more and the PNG redrawn", (true, true))] {
            let case = format!("{}, {name}", original.content_type);
            found.extend(four_saves(&case, &doc, &original, first(&original).1, how));
        }
    }
    assert!(found.is_empty(), "{} things are wrong:\n{}", found.len(), found.join("\n"));
}

#[test]
fn a_picture_that_a_png_stands_for_stays_the_original_over_four_saves_into_a_file_written_from_the_model() {
    every_case(|original| {
        let doc = with_the_picture(Document::new_blank(), original);
        let mut given = doc.clone();
        given.stand_ins.insert(Arc::clone(original), picture("", &png(0)), false);
        let first = write_with(&given, None, &options()).unwrap_or_else(|e| panic!("{e}"));
        (doc, first)
    });
}

#[test]
fn a_picture_that_a_png_stands_for_put_into_a_read_file_stays_the_original_over_four_saves() {
    let file = VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shape(6, ""))).page(PageSpec::new(2, "Q")).build();
    let (read, _) = read_ok(&file);
    every_case(|original| {
        let doc = with_the_picture(read.clone(), original);
        let first = saved(&doc, original, 0, &(file.clone(), read.clone()));
        (doc, first)
    });
}
