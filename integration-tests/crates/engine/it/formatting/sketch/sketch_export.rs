//! The picture of a sketched rectangle: it takes in the whole wobble and does not change with the place.

use diacraft_engine::Session;
use serde_json::json;

use crate::draw::copy::clip_picture::{Image, budget, bundled, picture};
use crate::draw::shapes::edit::drop_shape;
use crate::support::odg_build::Dir;
use crate::{blank_session, run};

/// The picture of a copy of the shape `id` alone, at 120 pixels to the inch.
fn copied(s: &mut Session, id: u32) -> Image {
    run(s, "edit.copy", json!({"ids": [id]}));
    Image::of(&picture(s).at_density(120.0).png(&budget()).unwrap())
}

/// The width and the height of the box round the pixels that hold ink.
fn ink(image: &Image) -> (u32, u32) {
    let inked: Vec<(u32, u32)> =
        (0..image.height).flat_map(|y| (0..image.width).map(move |x| (x, y))).filter(|&(x, y)| image.pixel(x, y)[3] != 0).collect();
    let span = |values: &[u32]| values.iter().max().unwrap() - values.iter().min().unwrap() + 1;
    (span(&inked.iter().map(|p| p.0).collect::<Vec<_>>()), span(&inked.iter().map(|p| p.1).collect::<Vec<_>>()))
}

fn set(s: &mut Session, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": cell, "formula": formula}));
}

#[test]
fn hd_v22_a_sketched_rectangle_is_whole_in_its_picture_and_does_not_change_with_the_place() {
    bundled();
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 5.0);
    for (cell, formula) in [("Width", "2 in"), ("Height", "1 in"), ("PinX", "3 in"), ("PinY", "5 in")] {
        set(&mut s, id, cell, formula);
    }
    let plain = copied(&mut s, id);
    run(&mut s, "shape.sketch", json!({"ids": [id], "seed": 100, "amount": 5, "line": 30, "fill": 30, "weight": 0}));
    let sketched = copied(&mut s, id);
    assert!(sketched.width > 240 && sketched.height > 120, "{} by {}", sketched.width, sketched.height);
    assert!(sketched.width > plain.width && sketched.height > plain.height, "larger than the {} by {} unsketched", plain.width, plain.height);

    // Its wobble whole inside it: the page holds no other ink, and its picture's ink is as large.
    let dir = Dir::new();
    let path = dir.path("page.png");
    run(&mut s, "file.export", json!({"path": path, "dpi": 120, "transparent": true}));
    let page = Image::of(&std::fs::read(&path).unwrap());
    let (of_page, of_copy) = (ink(&page), ink(&sketched));
    assert!(of_page.0.abs_diff(of_copy.0) <= 2 && of_page.1.abs_diff(of_copy.1) <= 2, "the page's ink {of_page:?}, the copy's {of_copy:?}");

    set(&mut s, id, "PinX", "4 in");
    let moved = copied(&mut s, id);
    assert_eq!((moved.width, moved.height), (sketched.width, sketched.height));
    // The same pixels, but for a rounding at an edge.
    assert!(moved.rgba.iter().zip(&sketched.rgba).all(|(a, b)| a.abs_diff(*b) <= 8), "the wobble does not change with the place");
}
