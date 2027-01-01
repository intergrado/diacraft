//! The size an inserted picture takes: the resolution its file states, in the ways in that read the file, and 96 pixels to the inch where nothing
//! about a file says more. What reads a picture's pixels or its proportions is not changed by the resolution.

use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Media, Owner, ShapeType};
use diacraft_engine::draw::units_per_inch;
use diacraft_engine::external::{self, Kind, Read};
use diacraft_engine::{ClipboardOffer, Session};
use diacraft_testkit::build::ShapeBuilder;
use serde_json::{Value as Json, json};

use crate::draw::copy::paste_scale::ids_of;
use crate::draw::relayout::org_cards::number;
use crate::draw::relayout::org_groups::group_position;
use crate::draw::shapes::edit::doc;
use crate::io::clipboard::excalidraw_write::saved;
use crate::io::clipboard::external_command::read_of;
use crate::io::formats::drawiofile::drawio_save_shapes::{boxed, letter, one_page};
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run};

/// 200 pixels to the inch across and 100 down, in pixels per metre.
const UNEVEN: (u32, u32) = (7_874, 3_937);
/// 300 pixels to the inch, in pixels per metre.
const SCAN: u32 = 11_811;

/// A PNG of `w` by `h` pixels that states `ppm` pixels per metre across and down.
fn png_at(w: u32, h: u32, ppm: (u32, u32)) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_pixel_dims(Some(png::PixelDimensions { xppu: ppm.0, yppu: ppm.1, unit: png::Unit::Meter }));
    encoder.write_header().unwrap().write_image_data(&vec![120; (w * h * 4) as usize]).unwrap();
    out
}

/// A JPEG's header: `w` by `h` pixels and a JFIF segment of `dpi` pixels to the inch across and down.
fn jpeg_at(w: u16, h: u16, dpi: (u16, u16)) -> Vec<u8> {
    let mut b = vec![0xFF, 0xD8, 0xFF, 0xE0, 0, 16, b'J', b'F', b'I', b'F', 0, 1, 1, 1];
    b.extend_from_slice(&dpi.0.to_be_bytes());
    b.extend_from_slice(&dpi.1.to_be_bytes());
    b.extend_from_slice(&[0, 0, 0xFF, 0xC0, 0, 17, 8]);
    b.extend_from_slice(&h.to_be_bytes());
    b.extend_from_slice(&w.to_be_bytes());
    b.extend_from_slice(&[3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1, 0xFF, 0xD9]);
    b
}

fn close(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() <= 1e-4, "{what}: {got}, not {want}");
}

/// The number a cell of shape `id` of page 1 holds.
fn cell(d: &Document, id: u32, name: &str) -> f64 {
    let at = d.find_shape(Owner::Page(1), id).expect("the shape");
    let shape = d.shape(&at).expect("the shape");
    shape.sheet.cells.get(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or_else(|| panic!("no {name}"))
}

/// The answer of an insertion of `bytes`, the file `name`, and the shape's `Width` and `Height` in drawing units.
fn insert(s: &mut Session, dir: &Dir, name: &str, bytes: &[u8], extra: &[(&str, f64)]) -> (Json, (f64, f64)) {
    let mut params = json!({ "path": dir.write(name, bytes) });
    for (key, value) in extra {
        params[*key] = json!(value);
    }
    let made = run(s, "insert.picture", params);
    check_session(s).unwrap();
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let size = (cell(doc(s), id, "Width"), cell(doc(s), id, "Height"));
    (made, size)
}

#[test]
fn a_file_that_states_a_resolution_is_inserted_at_it() {
    let (dir, mut s) = (Dir::new(), blank_session());
    let (made, (width, height)) = insert(&mut s, &dir, "scan.png", &png_at(240, 120, (SCAN, SCAN)), &[]);
    for (got, want) in [(width, 0.8), (height, 0.4), (made["width"].as_f64().unwrap(), 0.8), (made["height"].as_f64().unwrap(), 0.4)] {
        close(got, want, "300 to the inch");
    }
}

#[test]
fn one_side_alone_keeps_the_proportions_the_file_states() {
    let (dir, mut s) = (Dir::new(), blank_session());
    let bytes = jpeg_at(240, 120, (200, 100));
    let (_, (width, height)) = insert(&mut s, &dir, "wide.jpg", &bytes, &[("width", 2.0)]);
    close(width, 2.0, "the width asked");
    close(height, 2.0, "200 across and 100 down is a square");
    let (_, (width, _)) = insert(&mut s, &dir, "wide.jpg", &bytes, &[("height", 1.5)]);
    close(width, 1.5, "and from the height");
}

#[test]
fn a_page_with_a_drawing_scale_keeps_the_size_on_paper() {
    let (dir, mut s) = (Dir::new(), blank_session());
    run(&mut s, "page.scale", json!({ "paper": 1.0, "drawing": 48.0 }));
    let (made, (width, height)) = insert(&mut s, &dir, "scan.png", &png_at(240, 120, (SCAN, SCAN)), &[]);
    let k = units_per_inch(doc(&s), 1);
    close(made["width"].as_f64().unwrap(), 0.8, "on paper");
    close(width / k, 0.8, "the shape on paper");
    close(height / k, 0.4, "the shape on paper");
}

/// A blank drawing whose page is 8.5 by 11 in.
fn letter_page() -> Session {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({ "width": 8.5, "height": 11.0 }));
    s
}

#[test]
fn a_picture_larger_than_the_page_keeps_its_size() {
    let (dir, mut s) = (Dir::new(), letter_page());
    let scan = jpeg_at(4_000, 3_000, (72, 72));
    let (made, (width, height)) = insert(&mut s, &dir, "scan.jpg", &scan, &[]);
    for (got, want) in [(width, 55.5556), (height, 41.6667), (made["width"].as_f64().unwrap(), 55.5556), (made["height"].as_f64().unwrap(), 41.6667)]
    {
        close(got, want, "4000 by 3000 pixels at 72 to the inch");
    }
    // A side the caller gives stays as given, and one side alone keeps the file's proportions.
    for (given, want) in
        [(&[("width", 60.0)][..], (60.0, 45.0)), (&[("height", 2.0)], (2.6667, 2.0)), (&[("width", 70.0), ("height", 1.0)], (70.0, 1.0))]
    {
        let (_, (width, height)) = insert(&mut s, &dir, "scan.jpg", &scan, given);
        close(width, want.0, "a given size");
        close(height, want.1, "a given size");
    }
}

#[test]
fn an_svg_larger_than_the_page_keeps_its_size_inserted_and_opened() {
    let (dir, mut s) = (Dir::new(), letter_page());
    let svg: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="3000" height="2000"><rect width="100" height="50"/></svg>"#;
    let (_, (width, height)) = insert(&mut s, &dir, "plan.svg", svg, &[]);
    close(width, 31.25, "3000 CSS pixels across");
    close(height, 20.8333, "2000 CSS pixels down");
    // Opened as a drawing, it is placed as `insert.picture` with no params places it.
    let mut opened = Session::isolated();
    run(&mut opened, "file.open", json!({ "path": dir.write("other.svg", svg) }));
    let page = doc(&opened).pages.get(0).expect("a page");
    let shape = page.shapes.iter().next().expect("the picture");
    for (name, want) in [("Width", 31.25), ("Height", 20.8333)] {
        let got = shape.sheet.cells.get(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).expect("a number");
        close(got, want, name);
    }
}

#[test]
fn a_big_bitmap_pasted_keeps_its_size_at_96() {
    let mut s = letter_page();
    s.receive_clipboard(ClipboardOffer::External(&read_of(Kind::Jpeg, &jpeg_at(4_000, 3_000, (300, 300))))).unwrap();
    let new = ids_of(&run(&mut s, "edit.paste_external", json!({ "page": 1, "x": 4.0, "y": 3.0 })))[0];
    close(cell(doc(&s), new, "Width"), 41.6667, "across");
    close(cell(doc(&s), new, "Height"), 31.25, "down");
}

#[test]
fn a_size_past_the_largest_shape_on_a_page_with_a_drawing_scale_goes_back_to_96() {
    let (dir, mut s) = (Dir::new(), blank_session());
    // 1 in on paper stands for 10,000 in of the drawing: 240 in on paper is past the largest shape (1,000,000 in).
    run(&mut s, "page.scale", json!({ "paper": 1.0, "drawing": 10_000.0 }));
    let (made, (width, height)) = insert(&mut s, &dir, "huge.jpg", &jpeg_at(240, 120, (1, 1)), &[]);
    let k = units_per_inch(doc(&s), 1);
    close(made["width"].as_f64().unwrap(), 2.5, "on paper, at 96");
    close(width / k, 2.5, "the shape on paper");
    close(height / k, 1.25, "the shape on paper");
}

#[test]
fn a_picture_file_pasted_as_a_file_has_the_size_it_states() {
    let (dir, mut s) = (Dir::new(), blank_session());
    let path = dir.write("scan.png", &png_at(240, 120, (SCAN, SCAN)));
    let Ok(Read::Content(files)) = external::read(Kind::UriList, format!("file://{path}\r\n").as_bytes()) else { panic!("{path}") };
    s.receive_clipboard(ClipboardOffer::External(&Arc::new(*files))).unwrap();
    let new = ids_of(&run(&mut s, "edit.paste_external", json!({ "page": 1, "x": 4.0, "y": 3.0 })))[0];
    close(cell(doc(&s), new, "Width"), 0.8, "across");
    close(cell(doc(&s), new, "Height"), 0.4, "down");
}

#[test]
fn a_bitmap_on_the_clipboard_is_taken_at_96_whatever_it_states() {
    for (kind, bytes) in [(Kind::Png, png_at(240, 120, (SCAN, SCAN))), (Kind::Jpeg, jpeg_at(240, 120, (300, 300)))] {
        let mut s = blank_session();
        s.receive_clipboard(ClipboardOffer::External(&read_of(kind, &bytes))).unwrap();
        let new = ids_of(&run(&mut s, "edit.paste_external", json!({ "page": 1, "x": 4.0, "y": 3.0 })))[0];
        close(cell(doc(&s), new, "Width"), 2.5, "across");
        close(cell(doc(&s), new, "Height"), 1.25, "down");
    }
}

#[test]
fn a_position_of_an_organization_chart_keeps_its_box_and_the_proportions_of_the_pixels() {
    let dir = Dir::new();
    let f = group_position();
    let mut s = f.s;
    // 60 by 30 pixels, which is 2 by 1 by its pixels and a square by its resolution.
    let path = dir.write("face.png", &png_at(60, 30, UNEVEN));
    run(&mut s, "orgchart.picture_set", json!({ "id": f.group, "path": path }));
    check_session(&s).unwrap();
    close(number(doc(&s), f.members[1], "ImgWidth"), 0.4, "across the frame");
    close(number(doc(&s), f.members[1], "ImgHeight"), 0.2, "2 to 1 in the frame");
}

#[test]
fn a_copy_for_another_program_says_the_pixels_of_the_file() {
    let bytes = png_at(100, 100, (SCAN, SCAN));
    let media = Media { part: Arc::from("/media/image1.png"), content_type: Arc::from("image/png"), bytes: Arc::from(bytes) };
    let inches = |px: f64| (px / 96.0).to_string();
    // A box of 50 by 100 px that shows the middle half of the picture.
    let picture: ShapeBuilder = boxed(1, 0.5, 0.5, 50.0 / 96.0, 100.0 / 96.0)
        .cell("ImgOffsetX", &inches(-25.0))
        .cell("ImgOffsetY", "0")
        .cell("ImgWidth", &inches(100.0))
        .cell("ImgHeight", &inches(100.0))
        .kind(ShapeType::Foreign)
        .foreign(ForeignData { picture: Some(Arc::new(media)), ..ForeignData::default() });
    let made = saved(&one_page(letter().shape(picture)));
    let crop = &made.at(0, "image")["crop"];
    for (name, want) in [("x", 25.0), ("width", 50.0), ("height", 100.0), ("naturalWidth", 100.0), ("naturalHeight", 100.0)] {
        close(crop[name].as_f64().unwrap_or(f64::NAN), want, name);
    }
}
