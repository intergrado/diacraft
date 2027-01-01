//! Where Insert, Pictures puts a picture: its middle in the middle of what the window shows, held to the page, by the chooser and by a path. And the size a picture larger than
//! the page keeps when it is dropped on the window.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use diacraft_engine::draw::read_setup;
use diacraft_ui_egui::FilePicker;
use serde_json::json;

use crate::edit::text::editing::{edit_window, edit_window_with, shape_ids};
use crate::insert::insert_tab::png_file;
use crate::support::{Rest, TempDir, Window, run_command};

/// The page's size, in paper inches.
fn page_size(w: &Window) -> (f64, f64) {
    let doc = w.state().session().document().expect("a drawing");
    let setup = read_setup(doc, doc.pages.get(0).expect("a page").id).expect("the page's setup");
    (setup.width, setup.height)
}

/// The middle of what the drawing area shows, held to the page.
fn middle_of_the_view(w: &Window) -> (f64, f64) {
    let (view, _) = w.state().shown_view().expect("the drawing is shown");
    let (width, height) = page_size(w);
    (view.center.0.clamp(0.0, width), view.center.1.clamp(0.0, height))
}

/// The middle of the newest shape of the page.
fn middle_of_the_picture(w: &Window) -> (f64, f64) {
    let id = *shape_ids(w).last().expect("a shape");
    let doc = w.state().session().document().expect("a drawing");
    let shape = doc.pages.get(0).expect("a page").shapes.iter().find(|s| s.id == id).expect("the picture");
    let number = |name: &str| shape.sheet.cells.get(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).expect("a number");
    (number("PinX"), number("PinY"))
}

#[track_caller]
fn assert_at(got: (f64, f64), want: (f64, f64)) {
    assert!((got.0 - want.0).abs() < 1e-4 && (got.1 - want.1).abs() < 1e-4, "the picture is at {got:?}, the view's middle at {want:?}");
}

fn pan(w: &mut Window, dx: f64, dy: f64) {
    run_command(w, "view.zoom", json!({"percent": 200}));
    run_command(w, "view.pan", json!({"dx": dx, "dy": dy}));
    w.rest();
}

fn chooser(path: PathBuf) -> FilePicker {
    let answer = Mutex::new(Some(path));
    Arc::new(move || answer.lock().unwrap().take())
}

#[test]
fn after_a_scroll_the_picture_is_put_in_the_middle_of_what_the_window_shows() {
    let dir = TempDir::new("picture-place");
    let file = png_file(&dir, "a.png", 96, 48);
    let mut w = edit_window([1400.0, 900.0]);
    pan(&mut w, -300.0, 200.0);
    let middle = middle_of_the_view(&w);
    let (width, height) = page_size(&w);
    assert!((middle.0 - width / 2.0).abs() > 0.5 && (middle.1 - height / 2.0).abs() > 0.5, "the view left the middle of the page: {middle:?}");
    run_command(&mut w, "window.insertPicture", json!({"path": file.to_str().unwrap()}));
    w.rest();
    assert_at(middle_of_the_picture(&w), middle);
}

#[test]
fn the_chooser_puts_the_picture_there_too() {
    let dir = TempDir::new("picture-place-chooser");
    let file = png_file(&dir, "a.png", 96, 48);
    let mut w = edit_window_with([1400.0, 900.0], |app| app.with_picture_picker(chooser(file)));
    pan(&mut w, -300.0, 200.0);
    let middle = middle_of_the_view(&w);
    run_command(&mut w, "window.insertPicture", json!({}));
    w.rest();
    assert_at(middle_of_the_picture(&w), middle);
}

#[test]
fn a_view_that_shows_ground_beside_the_page_holds_the_picture_to_the_page() {
    let dir = TempDir::new("picture-place-beside");
    let file = png_file(&dir, "a.png", 96, 48);
    let mut w = edit_window([1400.0, 900.0]);
    pan(&mut w, -3_000.0, 3_000.0);
    let (view, _) = w.state().shown_view().expect("the drawing is shown");
    let (width, height) = page_size(&w);
    assert!(view.center.0 > width && view.center.1 > height, "the view is past the page's corner: {:?}", view.center);
    run_command(&mut w, "window.insertPicture", json!({"path": file.to_str().unwrap()}));
    w.rest();
    assert_at(middle_of_the_picture(&w), (width, height));
}

/// The `Width` and `Height` of the newest shape of the page, in drawing units.
fn size_of_the_picture(w: &Window) -> (f64, f64) {
    let id = *shape_ids(w).last().expect("a shape");
    let doc = w.state().session().document().expect("a drawing");
    let shape = doc.pages.get(0).expect("a page").shapes.iter().find(|s| s.id == id).expect("the picture");
    let number = |name: &str| shape.sheet.cells.get(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).expect("a number");
    (number("Width"), number("Height"))
}

/// A JPEG's header of 4,000 by 3,000 pixels at 72 to the inch, and an SVG of 3,000 by 2,000 CSS pixels, in `dir`, each with its size in paper inches.
fn large_files(dir: &TempDir) -> [(PathBuf, (f64, f64)); 2] {
    let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE0, 0, 16, b'J', b'F', b'I', b'F', 0, 1, 1, 1, 0, 72, 0, 72, 0, 0];
    // The frame: 8 bits, 3,000 down and 4,000 across, three components.
    jpeg.extend_from_slice(&[0xFF, 0xC0, 0, 17, 8, 0x0B, 0xB8, 0x0F, 0xA0, 3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1, 0xFF, 0xD9]);
    let scan = dir.file("scan.jpg");
    std::fs::write(&scan, jpeg).unwrap();
    let plan = dir.file("plan.svg");
    std::fs::write(&plan, r#"<svg xmlns="http://www.w3.org/2000/svg" width="3000" height="2000"><rect width="100" height="50"/></svg>"#).unwrap();
    [(scan, (55.5556, 41.6667)), (plan, (31.25, 20.8333))]
}

#[test]
fn a_picture_larger_than_the_page_keeps_its_size_when_it_is_dropped() {
    let dir = TempDir::new("picture-drop-large");
    let mut w = edit_window([1400.0, 900.0]);
    run_command(&mut w, "page.size", json!({"width": 8.5, "height": 11.0}));
    for (file, want) in large_files(&dir) {
        run_command(&mut w, "window.dropFiles", json!({"paths": [file.to_str().unwrap()]}));
        let got = size_of_the_picture(&w);
        assert!((got.0 - want.0).abs() < 1e-4 && (got.1 - want.1).abs() < 1e-4, "{}: {got:?}, not {want:?}", file.display());
    }
}
