use diacraft_doc::{Document, Master, Shape, ShapeList};
use std::sync::Arc;

use super::*;

/// The bytes of an icon of clear pixels but the one at the top left, which is opaque red.
fn one_red_pixel() -> Vec<u8> {
    let mut rgba = vec![0_u8; 32 * ROW];
    rgba[..4].copy_from_slice(&[200, 10, 20, 255]);
    ico_of(&rgba)
}

/// The directory names one 32 by 32 picture of the right size, the pixels are written from the bottom row in blue, green, red and alpha, and a clear pixel has its mask bit set.
/// Catches rows the wrong way round, channels swapped and a mask that hides an opaque pixel.
#[test]
fn the_bytes_are_one_picture_of_32_by_32_from_the_bottom_row() {
    let ico = one_red_pixel();
    assert_eq!(ico.len(), 22 + 40 + 4096 + 128);
    assert_eq!(&ico[..6], &[0, 0, 1, 0, 1, 0]);
    assert_eq!((ico[6], ico[7]), (32, 32));
    // The top row of the picture is the last row of the pixels.
    assert_eq!(&ico[62 + 31 * ROW..62 + 31 * ROW + 4], &[20, 10, 200, 255]);
    let mask = &ico[62 + 4096..];
    assert_eq!(&mask[..4], &[0xFF; 4], "the bottom row is clear");
    assert_eq!(&mask[124..], &[0x7F, 0xFF, 0xFF, 0xFF], "the top left pixel is not clear");
}

/// A master with no shape, or with deleted shapes only, is not drawn, and one with more shapes than the most is not.
#[test]
fn a_master_with_nothing_to_draw_or_too_much_is_not_drawn() {
    let shape = |del: bool| Arc::new(Shape { id: 1, del, ..Shape::default() });
    assert!(!drawable(&ShapeList::from_vec(Vec::new())));
    assert!(!drawable(&ShapeList::from_vec(vec![shape(true)])));
    assert!(drawable(&ShapeList::from_vec(vec![shape(false)])));
    assert!(!drawable(&ShapeList::from_vec(vec![shape(false); MOST_SHAPES + 1])));
}

/// A save that has spent its frames, or had as many spoiled frames as it takes, draws no more. Catches a maker that goes on drawing after its budget is spent.
#[test]
fn a_maker_that_has_spent_its_frames_draws_nothing() {
    let master = Master { shapes: ShapeList::from_vec(vec![Arc::new(Shape { id: 1, ..Shape::default() })]), ..Master::default() };
    let mut maker = IconMaker::new(&Document::new_blank());
    maker.frames = 0;
    assert!(maker.icon_of(&master).is_none());
    assert_eq!(maker.masters, MOST_MASTERS, "a master is not taken from the count");
    maker.frames = MOST_FRAMES;
    maker.spoiled = MOST_SPOILED;
    assert!(maker.icon_of(&master).is_none());
    assert_eq!(maker.frames, MOST_FRAMES, "no frame is drawn");
}

/// The six patterns of single dashes differ only in how long their marks and gaps are, and each has an icon that shows it. Catches an icon drawn from the one piece that the master holds, which looks
/// the same for all six.
#[test]
fn the_icons_of_the_six_patterns_of_single_dashes_differ() {
    let mut doc = Document::new_blank();
    let ids = ["dashed", "dashed2", "dashedx2", "hidden", "hidden2", "hiddenx2"];
    let icons: Vec<String> = ids
        .iter()
        .map(|short| {
            let spec = crate::stencil::find_master(&format!("line-patterns.{short}")).unwrap();
            let master = crate::stencil::ensure_master(&mut doc, spec).unwrap();
            IconMaker::new(&doc).icon_of(doc.master(master).unwrap()).unwrap()
        })
        .collect();
    let same: Vec<(&str, &str)> = (0..ids.len())
        .flat_map(|k| (k + 1..ids.len()).map(move |other| (k, other)))
        .filter(|(k, other)| icons[*k] == icons[*other])
        .map(|(k, other)| (ids[k], ids[other]))
        .collect();
    assert!(same.is_empty(), "{same:?}");
}

/// The icon of a line pattern is counted in the frames and the work of its save, as any other: its piece is drawn first. Catches a line picture read from a master outside the save's limits.
#[test]
fn the_icon_of_a_line_pattern_is_counted_in_the_frames_of_its_save() {
    let mut doc = Document::new_blank();
    let spec = crate::stencil::find_master("line-patterns.dashed").unwrap();
    let master = crate::stencil::ensure_master(&mut doc, spec).unwrap();
    let mut maker = IconMaker::new(&doc);
    assert!(maker.icon_of(doc.master(master).unwrap()).is_some());
    assert!(maker.frames < MOST_FRAMES && maker.renderer.work_done() > 0, "{} frames left", maker.frames);
}
