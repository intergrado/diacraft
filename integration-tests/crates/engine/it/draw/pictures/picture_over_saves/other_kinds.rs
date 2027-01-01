//! **The pictures that a VSDX file holds as they are**, over the saves into one `.vsdx`: a PNG, a JPEG, a GIF, a BMP, a TIFF and an EMF keep their bytes and their type in one part each,
//! and nothing of DiaCraft's own stands beside them.

use serde_json::json;

use super::{Change, Desk, FILE, Picture, a_box_on_the_page, assert_nothing, nothing, two_pages};
use crate::draw::pictures::gif_tiff::solid_tiff;
use crate::draw::pictures::pictures::{bmp_whole, emf_header, gif_header, jpeg_header, real_png};

/// The pictures, by their types.
fn all() -> Vec<Picture> {
    [
        ("image/png", real_png(6, 4)),
        ("image/jpeg", jpeg_header(192, 96)),
        ("image/gif", gif_header(96, 96)),
        ("image/bmp", bmp_whole(6, 4)),
        ("image/tiff", solid_tiff(4, [0, 255, 0])),
        ("image/x-emf", emf_header(5_080, 2_540)),
    ]
    .map(|(kind, bytes)| (kind.to_owned(), bytes))
    .to_vec()
}

/// Puts `picture` on the first page of `desk`, its middle at (`x`, 6).
fn put(desk: &mut Desk, picture: &Picture, x: f64) {
    let path = desk.dir.write("picture", &picture.1);
    desk.run("insert.picture", json!({"path": path, "page": 1, "x": x, "y": 6.0, "width": 1.0, "height": 1.0}));
}

/// Notes a file whose picture parts are not the bytes `want`, or that holds an original of DiaCraft's own.
fn look_at_the_parts(desk: &mut Desk, said: &str, want: &[Picture]) {
    let mut held = desk.media();
    held.sort();
    let mut bytes: Vec<Vec<u8>> = want.iter().map(|(_, bytes)| bytes.clone()).collect();
    bytes.sort();
    if held != bytes {
        desk.note(said, "the picture parts are not the pictures' bytes");
    }
    if !desk.originals().is_empty() {
        desk.note(said, "an original of DiaCraft's own stands beside a picture that needs none");
    }
}

#[test]
fn a_picture_that_the_file_holds_as_it_is_keeps_its_bytes_and_its_one_part() {
    let mut found = Vec::new();
    for picture in all() {
        for (name, change) in [("no change", nothing as Change), ("a box more", a_box_on_the_page)] {
            for of_a_file in [false, true] {
                let case = format!("{}, {name}, {}", picture.0, if of_a_file { "an opened file" } else { "a new drawing" });
                let mut desk = if of_a_file { Desk::of_file(case, &two_pages()) } else { Desk::new(case) };
                put(&mut desk, &picture, 3.0);
                let want = [picture.clone()];
                desk.save_as(FILE, &want, 1);
                desk.four_saves(&want, 1, change);
                look_at_the_parts(&mut desk, "at the end", &want);
                found.extend(desk.ended());
            }
        }
    }
    assert_nothing(&found);
}

#[test]
fn the_six_kinds_on_one_page_keep_their_bytes_and_one_part_each() {
    let want = all();
    let mut desk = Desk::new("all six");
    for (picture, x) in want.iter().zip([1.0, 2.5, 4.0, 5.5, 7.0, 8.5]) {
        put(&mut desk, picture, x);
    }
    desk.save_as(FILE, &want, want.len());
    desk.four_saves(&want, want.len(), a_box_on_the_page);
    look_at_the_parts(&mut desk, "at the end", &want);
    assert_nothing(&desk.ended());
}
