//! `page.picture`, the picture of a page that a program is handed, with no file and no window.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use diacraft_engine::file_access::{self, AutomationRoots};
use diacraft_engine::{EngineError, Session};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use crate::cmd::command_sweep::keys;
use crate::draw::copy::clip_picture::Image;
use crate::draw::shapeops::shapeops_cases::Dir;
use crate::draw::shapes::edit::id_of;
use crate::sheetview::sheet_cross_pages::session_of;
use crate::{blank_session, check_session, run, snapshot};

const WHITE: [u8; 4] = [255, 255, 255, 255];
const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];

/// What `page.picture` answers, with its PNG taken out of the base64 and decoded.
struct Shot {
    answer: Value,
    png: Vec<u8>,
    image: Image,
}

fn shot(s: &mut Session, params: Value) -> Shot {
    let answer = run(s, "page.picture", params);
    let png = STANDARD.decode(answer["png"].as_str().expect("the PNG in base64")).expect("base64 of the standard alphabet, padded");
    let image = Image::of(&png);
    Shot { answer, png, image }
}

/// The size of the picture, as the answer tells it, and as the PNG has it.
fn pixels_of(shot: &Shot) -> (u32, u32) {
    let told = (shot.answer["width"].as_u64().unwrap(), shot.answer["height"].as_u64().unwrap());
    assert_eq!(told, (u64::from(shot.image.width), u64::from(shot.image.height)), "the answer and the PNG disagree");
    (shot.image.width, shot.image.height)
}

/// A rectangle of `page` with its middle at (`x`, `y`), filled with `fill`.
fn filled(s: &mut Session, page: u32, (x, y): (f64, f64), fill: &str) -> u32 {
    let id = id_of(&run(s, "shape.drop", json!({"master": "rectangle", "page": page, "x": x, "y": y})));
    run(s, "shape.format", json!({"ids": [id], "fill": fill, "page": page}));
    id
}

/// A Letter page in portrait (8.5 by 11 in) with one red rectangle in its middle.
fn letter() -> Session {
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 8.5, "height": 11}));
    filled(&mut s, 1, (4.25, 5.5), "#ff0000");
    s
}

#[test]
fn a_letter_page_answers_a_picture_whose_longer_side_is_max_side() {
    let mut s = letter();
    let got = shot(&mut s, json!({}));
    assert_eq!(pixels_of(&got), (792, 1024), "791.27 pixels of width round up");
    assert_eq!(got.image.pixel(396, 512), RED);
    assert_eq!(got.image.pixel(0, 0), WHITE);
    assert_eq!(got.answer["page"]["id"], 1);
    assert_eq!(got.answer["page"]["name"], s.document().unwrap().pages.get(0).unwrap().name.to_string());
    assert_eq!(got.answer["bytes"].as_u64(), Some(got.png.len() as u64));
    assert_eq!(got.answer["skipped"], json!([]));
    let text = got.answer["png"].as_str().unwrap();
    assert!(text.len().is_multiple_of(4) && !text.contains(['\n', '\r', '-', '_']), "the standard alphabet, padded, on one line");

    assert_eq!(pixels_of(&shot(&mut s, json!({"max_side": 32}))), (25, 32));

    run(&mut s, "page.orientation", json!({"orientation": "landscape"}));
    assert_eq!(pixels_of(&shot(&mut s, json!({}))), (1024, 792));
}

#[test]
fn the_picture_has_the_pixels_of_the_png_export_at_the_same_scale() {
    let mut s = letter();
    run(&mut s, "shape.set_text", json!({"id": 1, "text": "A page"}));
    let dir = Dir::new();
    let path = dir.path("page.png");
    // 11 inches at 100 pixels to the inch is 1100 pixels, and 8.5 inches are 850.
    run(&mut s, "file.export", json!({"path": path, "dpi": 100}));
    let export = Image::of(&std::fs::read(&path).unwrap());
    let got = shot(&mut s, json!({"max_side": 1100}));
    assert_eq!(pixels_of(&got), (export.width, export.height));
    assert!(got.image.rgba == export.rgba, "the pixels of the picture and of the export differ");
}

#[test]
fn tall_wide_and_long_thin_pages_keep_their_proportions() {
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = blank_session();
    for (width, height, pixels) in [(4.0, 20.0, (205, 1024)), (20.0, 4.0, (1024, 205)), (40.0, 1.0, (1024, 26)), (1.0, 40.0, (26, 1024))] {
        run(&mut s, "page.size", json!({"width": width, "height": height}));
        assert_eq!(pixels_of(&shot(&mut s, json!({}))), pixels, "a page of {width} by {height} inches");
    }
    run(&mut s, "page.size", json!({"width": 40, "height": 1}));
    assert_eq!(pixels_of(&shot(&mut s, json!({"max_side": 4096}))), (4096, 103));
}

#[test]
fn a_background_page_is_drawn_by_its_id_and_the_page_left_out_is_the_first_that_is_not_one() {
    let mut s = letter();
    let back = id_of(&run(&mut s, "page.add", json!({"background": true})));
    run(&mut s, "page.size", json!({"page": back, "width": 4, "height": 4}));
    filled(&mut s, back, (2.0, 2.0), "#0000ff");

    let got = shot(&mut s, json!({"page": back, "max_side": 100}));
    assert_eq!(got.answer["page"]["id"], back);
    assert_eq!(pixels_of(&got), (100, 100));
    assert_eq!(got.image.pixel(50, 50), BLUE);
    // The background page is the first in the file's order, and the page left out is not it.
    assert_eq!(shot(&mut s, json!({})).answer["page"]["id"], 1);

    run(&mut s, "page.background", json!({"page": 1, "background": back}));
    // The page's background is drawn under it: (2, 2) inches from the lower-left corner is (186, 838) at 1024 pixels to 11 inches.
    let got = shot(&mut s, json!({}));
    assert_eq!(got.image.pixel(186, 838), BLUE);
    assert_eq!(got.image.pixel(396, 512), RED, "the page's own shape is on top");
}

#[test]
fn a_hidden_layer_is_not_drawn() {
    let mut s = letter();
    run(&mut s, "layer.add", json!({"name": "Notes", "visible": false}));
    run(&mut s, "layer.assign", json!({"ids": [1], "layers": ["Notes"]}));
    assert_eq!(shot(&mut s, json!({})).image.pixel(396, 512), WHITE);
    run(&mut s, "layer.set", json!({"layer": "Notes", "visible": true}));
    assert_eq!(shot(&mut s, json!({})).image.pixel(396, 512), RED);
}

#[test]
fn a_picture_changes_nothing_in_a_new_a_saved_or_a_changed_drawing() {
    diacraft_engine::measure::use_bundled_fonts();
    let unchanged = |s: &mut Session, when: &str| {
        let (before, dirty) = (snapshot(s), s.is_dirty());
        shot(s, json!({}));
        assert_eq!(snapshot(s), before, "{when}: the drawing, its history or its journal");
        assert_eq!(s.is_dirty(), dirty, "{when}: the unsaved mark");
        assert_eq!(check_session(s), Ok(()));
    };
    let dir = Dir::new();
    let mut s = blank_session();
    unchanged(&mut s, "a new drawing");
    run(&mut s, "file.save_as", json!({"path": dir.path("drawing.diacraft")}));
    let saved = std::fs::read(dir.path("drawing.diacraft")).unwrap();
    unchanged(&mut s, "a saved drawing");
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3, "y": 3}));
    unchanged(&mut s, "a changed drawing");
    assert_eq!(std::fs::read(dir.path("drawing.diacraft")).unwrap(), saved, "no file is written");
}

#[test]
fn the_picture_is_of_the_document_in_front_a_master_window_included() {
    diacraft_engine::measure::use_bundled_fonts();
    // A page and a master's page, each with a size of its own.
    let box_shape = ShapeBuilder::new(1).cell("Width", "2").cell("Height", "1").cell("PinX", "1").cell("PinY", "0.5");
    let master = MasterBuilder::new().name("Box").cell("PageWidth", "2").cell("PageHeight", "1").shape(box_shape);
    let instance = ShapeBuilder::new(10).master(1).cell("PinX", "3").cell("PinY", "5");
    let page = PageBuilder::new().cell("PageWidth", "8.5").cell("PageHeight", "11").shape(instance);
    let mut s = session_of(DocBuilder::new().master(1, master).page(1, page).build());
    let of_drawing = shot(&mut s, json!({}));
    run(&mut s, "master.edit", json!({"master": "Box"}));
    let window = run(&mut s, "document.inspect", json!({}));
    let got = shot(&mut s, json!({}));
    assert_eq!(got.answer["page"]["id"], window["pages"][0]["id"]);
    assert_eq!(got.answer["page"]["name"], window["pages"][0]["name"]);
    assert_eq!((pixels_of(&of_drawing), pixels_of(&got)), ((792, 1024), (1024, 512)), "the size of each page");
    assert_ne!(got.png, of_drawing.png, "the master's page is not the drawing's");
}

#[test]
fn it_needs_no_folder_granted_and_reads_no_file() {
    let mut s = letter();
    let dir = Dir::new();
    std::fs::create_dir(dir.path("granted")).unwrap();
    // Roots in force that grant no folder to read: only an empty folder to write.
    let roots = AutomationRoots::new(&[], &[dir.path("granted").as_ref()]).unwrap().expect("roots in force");
    let (picture, export) = file_access::confine_automation(Some(&roots), || {
        (s.execute("page.picture", &json!({})), s.execute("file.export", &json!({"path": dir.path("outside.png")})))
    });
    assert!(picture.is_ok(), "{picture:?}");
    assert!(export.is_err(), "the roots are in force: a file outside them is not written");
}

#[test]
fn two_pictures_of_one_drawing_are_the_same_bytes() {
    let mut s = letter();
    run(&mut s, "shape.set_text", json!({"id": 1, "text": "The same"}));
    assert_eq!(shot(&mut s, json!({})).png, shot(&mut s, json!({})).png);
}

/// Runs the command, which must refuse in `words` and leave the session as it was.
fn refused(s: &mut Session, params: &Value, words: &str) {
    let before = snapshot(s);
    let e = s.execute("page.picture", params).expect_err("a refusal");
    assert!(e.to_string().contains(words), "{params}: {e}");
    assert_eq!(snapshot(s), before, "{params}: a refusal changes nothing");
    assert_eq!(s.panics_caught(), 0, "{params}: {e}");
}

#[test]
fn each_value_it_cannot_take_is_refused_in_words() {
    let mut s = letter();
    let max_side = "`max_side` must be a whole number from 32 to 4096";
    for bad in [json!(31), json!(4097), json!(100.5), json!(-1), json!("1024"), json!(1e300), json!(true)] {
        refused(&mut s, &json!({"max_side": bad}), max_side);
    }
    refused(&mut s, &json!({"page": 99}), "no page has id 99");
    for bad in [json!("1"), json!(1.5), json!(-1)] {
        refused(&mut s, &json!({"page": bad}), "`page` must be a whole number");
    }
}

#[test]
fn a_page_with_no_size_is_refused_in_words() {
    let mut s = session_of(DocBuilder::new().page(1, PageBuilder::new()).build());
    refused(&mut s, &json!({}), "the page has no size");
}

#[test]
fn no_document_and_a_batch_are_refused_in_words() {
    let e = Session::isolated().execute("page.picture", &json!({})).expect_err("no document");
    assert!(matches!(&e, EngineError::Disabled { reason, .. } if reason == "no document open"), "{e}");

    let mut s = letter();
    let before = snapshot(&s);
    let e = s.execute("command.batch", &json!({"commands": [{"command": "page.picture"}]})).expect_err("a batch");
    assert!(e.to_string().contains("`page.picture` cannot run inside a batch"), "{e}");
    assert_eq!(snapshot(&s), before);
}

#[test]
fn its_parameters_are_the_page_and_the_longer_side() {
    assert_eq!(keys("page.picture"), ["page", "max_side"]);
}
