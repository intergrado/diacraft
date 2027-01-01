//! What writes a page out for good draws the PNG of every SVG picture that has none (`docs/commands/clipboard.md`): an open draws at
//! most 128 of them, so a drawing of 130 has two with none until something writes it.

use std::io::Cursor;
use std::time::{Duration, Instant};

use diacraft_doc::standin::StandIns;
use diacraft_engine::Session;
use diacraft_engine::draw::PictureBudget;
use diacraft_testkit::mxfile::{picture_place, svg_pictures};
use serde_json::{Value, json};

use crate::support::native_common::Dir;
use crate::{run, snapshot};

/// One past what an open draws, and one more.
const COUNT: usize = 130;
/// The 130th picture, which is magenta: past what an open draws.
const MARKED: usize = COUNT - 1;
const MAGENTA: [u8; 3] = [255, 0, 255];

/// A drawing of [`COUNT`] SVG pictures, opened.
fn many() -> (Session, Dir) {
    let dir = Dir::new();
    let path = dir.write("many.drawio", svg_pictures(COUNT, MARKED).as_bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    (s, dir)
}

/// The entries of `skipped` that say a picture was not drawn.
fn undrawn(answer: &Value) -> Vec<Value> {
    answer["skipped"].as_array().expect("skipped").iter().filter(|s| s["kind"] == "PictureUndecoded").cloned().collect()
}

/// The colour of the pixel of the PNG of a page at the middle of the picture at index `n`.
fn pixel(png: &[u8], n: usize) -> [u8; 3] {
    let mut reader = png::Decoder::new(Cursor::new(png)).read_info().unwrap();
    let mut out = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut out).unwrap();
    let (across, down) = picture_place(n);
    let (x, y) = ((across * f64::from(info.width)) as usize, (down * f64::from(info.height)) as usize);
    let at = (y * info.width as usize + x) * info.color_type.samples();
    [out[at], out[at + 1], out[at + 2]]
}

/// Whether `rgba`, the bitmap of a copy, holds the colour of the marked picture.
fn holds_the_marked(rgba: &[u8]) -> bool {
    rgba.as_chunks::<4>().0.iter().any(|p| p[..3] == MAGENTA && p[3] == 255)
}

fn budget() -> PictureBudget {
    PictureBudget { deadline: Instant::now() + Duration::from_secs(120), max_bytes: 64 * 1024 * 1024 }
}

/// The `ID` of the marked picture and the id of its page.
fn marked(s: &Session) -> (u32, u32) {
    let page = s.document().unwrap().pages.get(0).unwrap();
    (page.shapes.iter().nth(MARKED).unwrap().id, page.id)
}

#[test]
fn an_export_to_png_and_to_svg_draws_the_pictures_the_open_left() {
    let (mut s, dir) = many();
    let png = run(&mut s, "file.export", json!({ "path": dir.path("page.png") }));
    assert_eq!(undrawn(&png), Vec::<Value>::new(), "{png}");
    assert_eq!(pixel(&dir.read("page.png"), MARKED), MAGENTA, "picture 130 stands at its place");
    let svg = run(&mut s, "file.export", json!({ "path": dir.path("page.svg") }));
    assert_eq!(undrawn(&svg), Vec::<Value>::new(), "{svg}");
}

#[test]
fn a_pdf_of_a_page_and_a_published_pdf_draw_every_picture() {
    let (mut s, dir) = many();
    for (name, params) in [("one.pdf", json!({})), ("all.pdf", json!({ "scope": "all" }))] {
        let mut params = params;
        params["path"] = json!(dir.path(name));
        let answer = run(&mut s, "file.export", params);
        assert_eq!(undrawn(&answer), Vec::<Value>::new(), "{name}: {answer}");
    }
}

#[test]
fn a_web_page_a_presentation_and_a_metafile_draw_every_picture() {
    let (mut s, dir) = many();
    for name in ["pages.html", "slides.pptx", "page.emf"] {
        let answer = run(&mut s, "file.export", json!({ "path": dir.path(name) }));
        assert_eq!(undrawn(&answer), Vec::<Value>::new(), "{name}: {answer}");
    }
}

/// The page that an export names is the one whose pictures it draws, with its background and no more needed.
#[test]
fn an_export_of_a_named_page_draws_the_pictures_of_that_page() {
    let (mut s, dir) = many();
    let (_, page) = marked(&s);
    let answer = run(&mut s, "file.export", json!({ "path": dir.path("page.png"), "page": page }));
    assert_eq!(undrawn(&answer), Vec::<Value>::new(), "{answer}");
    assert_eq!(pixel(&dir.read("page.png"), MARKED), MAGENTA);
}

#[test]
fn a_print_draws_every_picture() {
    let (mut s, dir) = many();
    let answer = run(&mut s, "file.print", json!({ "path": dir.path("print.pdf") }));
    assert_eq!(undrawn(&answer), Vec::<Value>::new(), "{answer}");
}

#[test]
fn a_copy_of_picture_130_shows_it() {
    let (mut s, _dir) = many();
    let (id, page) = marked(&s);
    run(&mut s, "edit.copy", json!({ "ids": [id], "page": page }));
    let picture = s.clipboard_picture().unwrap().raster(&budget()).unwrap();
    assert!(holds_the_marked(&picture.rgba));
}

/// A drawing of `count` SVG pictures, the last of them magenta, with no PNG of any: as one whose pictures nothing has drawn yet.
fn with_no_png(count: usize) -> (Session, Dir) {
    let dir = Dir::new();
    let path = dir.write("few.drawio", svg_pictures(count, count - 1).as_bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s.edit("Forget the PNGs", |doc| {
        doc.stand_ins = StandIns::default();
        // A change of content, so that the step is kept.
        doc.title = "no PNG".into();
        Ok(())
    })
    .unwrap();
    (s, dir)
}

#[test]
fn a_copy_of_the_whole_page_draws_the_pictures_it_lacks() {
    let (mut s, _dir) = with_no_png(3);
    run(&mut s, "edit.copy", json!({}));
    let picture = s.clipboard_picture().unwrap().raster(&budget()).unwrap();
    assert!(holds_the_marked(&picture.rgba));
}

#[test]
fn the_picture_of_a_page_draws_the_pictures_it_lacks() {
    let (s, _dir) = with_no_png(3);
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let picture = s.page_picture(page).unwrap().raster(&budget()).unwrap();
    assert!(holds_the_marked(&picture.rgba));
}

/// A copy and a page's picture draw no more than an open does, 128 pictures: the last of 130 is a box, so that no copy waits for them all.
#[test]
fn a_copy_and_a_picture_of_a_page_draw_no_more_pictures_than_an_open_does() {
    let (mut s, _dir) = with_no_png(COUNT);
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let picture = s.page_picture(page).unwrap().raster(&budget()).unwrap();
    assert!(!holds_the_marked(&picture.rgba), "the picture of the page");
    run(&mut s, "edit.copy", json!({}));
    let picture = s.clipboard_picture().unwrap().raster(&budget()).unwrap();
    assert!(!holds_the_marked(&picture.rgba), "a copy of the page");
}

#[test]
fn a_cut_puts_the_pictures_of_the_shapes_on_the_clipboard() {
    let (mut s, _dir) = many();
    let (id, page) = marked(&s);
    run(&mut s, "edit.cut", json!({ "ids": [id], "page": page }));
    let picture = s.clipboard_picture().unwrap().raster(&budget()).unwrap();
    assert!(holds_the_marked(&picture.rgba));
}

#[test]
fn a_process_document_draws_every_picture() {
    let (mut s, dir) = many();
    let answer = run(&mut s, "process.document", json!({ "path": dir.path("report.html"), "pages": "all" }));
    assert_eq!(undrawn(&answer), Vec::<Value>::new(), "{answer}");
}

#[test]
fn a_drawing_saved_inside_a_picture_shows_every_picture_in_it() {
    let (mut s, dir) = many();
    let answer = run(&mut s, "file.save_as", json!({ "path": dir.path("inside.drawio.png") }));
    assert_eq!(undrawn(&answer), Vec::<Value>::new(), "{answer}");
}

/// The PNGs that an export draws are a cache and no content: no undo step, the drawing stays as it was and is not unsaved.
#[test]
fn an_export_that_draws_pictures_changes_nothing_in_the_drawing() {
    let (mut s, dir) = many();
    let before = (snapshot(&s), s.is_dirty());
    run(&mut s, "file.export", json!({ "path": dir.path("page.png") }));
    run(&mut s, "file.print", json!({ "path": dir.path("print.pdf") }));
    let after = (snapshot(&s), s.is_dirty());
    assert_eq!(
        (after.0.document, after.0.undo_steps, after.0.redo_steps, after.0.revision, after.1),
        (before.0.document, before.0.undo_steps, before.0.redo_steps, before.0.revision, before.1)
    );
}

/// Two exports of a drawing whose pictures all have their PNG give the same bytes.
#[test]
fn an_export_of_pictures_that_are_all_drawn_gives_the_same_bytes() {
    let dir = Dir::new();
    let path = dir.write("few.drawio", svg_pictures(3, 2).as_bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    for name in ["a.png", "b.png", "a.svg", "b.svg"] {
        run(&mut s, "file.export", json!({ "path": dir.path(name) }));
    }
    assert_eq!(dir.read("a.png"), dir.read("b.png"));
    assert_eq!(dir.read("a.svg"), dir.read("b.svg"));
}
