use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use diacraft_doc::{Document, Media};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::json;
use web_time::Instant;

use super::*;
use crate::draw::pictures::{self, Where};
use crate::draw::{ClipboardPicture, PictureBudget, copy_shapes};

/// A drawing of one page whose shape 2 is a box, and whose second shape is a magenta SVG picture with no PNG: the drawing, the picture's `ID` and its media.
fn page_with_a_picture() -> (Document, u32, Arc<Media>) {
    let cells = [("PinX", "2"), ("PinY", "5"), ("Width", "1"), ("Height", "1"), ("LocPinX", "0.5"), ("LocPinY", "0.5")];
    let square = cells.iter().fold(ShapeBuilder::new(2), |shape, (name, value)| shape.cell(name, value));
    let page = PageBuilder::new().cell("PageWidth", "8.5").cell("PageHeight", "11").shape(square);
    let mut doc = DocBuilder::new().page(1, page).build();
    let taken = pictures::read_picture(diacraft_testkit::mxfile::svg_square(1, true).into_bytes()).unwrap();
    let inch = Where { width: Some(1.0), height: Some(1.0), ..Where::default() };
    let made = pictures::insert_picture(&mut doc, 1, &taken.info, Arc::clone(&taken.bytes), &inch, 0).unwrap();
    let shape = doc.page(1).unwrap().shapes.iter().find(|shape| shape.id == made.id).unwrap();
    let media = Arc::clone(shape.foreign.as_ref().unwrap().picture.as_ref().unwrap());
    (doc, made.id, media)
}

/// A copy of a shape that shows no picture draws none, however many pictures of its page lack their PNG; a copy of the picture draws it.
#[test]
fn a_copy_draws_the_pictures_of_the_shapes_it_takes_and_no_other() {
    let (doc, picture, media) = page_with_a_picture();
    let mut budget = Budget::new(OPEN);
    copy_shapes(&doc, 1, &[2]).unwrap().drawn_within(&mut budget);
    assert_eq!(budget.drawn, 0, "the box has no picture");
    let mut budget = Budget::new(OPEN);
    copy_shapes(&doc, 1, &[picture]).unwrap().drawn_within(&mut budget);
    assert_eq!(budget.drawn, 1);
    assert!(doc.stand_ins.png(&media).is_none(), "the drawing copied from has none still");
}

/// The command itself: the copy of a box holds no PNG of the picture beside it, in what it took or in its picture.
#[test]
fn the_copy_command_of_a_box_draws_no_picture_of_its_page() {
    let (doc, _, media) = page_with_a_picture();
    let mut s = crate::Session::isolated();
    s.execute("file.new", &json!({})).unwrap();
    s.edit("Build", |drawing| {
        *drawing = doc.clone();
        Ok(())
    })
    .unwrap();
    s.execute("edit.copy", &json!({ "ids": [2], "page": 1 })).unwrap();
    let clip = s.clipboard().unwrap();
    assert!(clip.contents.from.stand_ins.png(&media).is_none(), "beside the shapes");
    assert!(clip.contents.taken.as_ref().unwrap().view.stand_ins.png(&media).is_none(), "in the picture");
}

/// A page's picture whose time runs out has a box where the picture is, and no error.
#[test]
fn a_page_picture_whose_time_runs_out_has_a_box_and_no_error() {
    static READS: AtomicU64 = AtomicU64::new(0);
    static START: OnceLock<Instant> = OnceLock::new();
    // The clock is read once as the call begins, and every later read finds the whole time of the call spent.
    fn clock() -> Instant {
        let start = *START.get_or_init(Instant::now);
        if READS.fetch_add(1, Ordering::SeqCst) == 0 { start } else { start + OPEN.total }
    }
    let (doc, ..) = page_with_a_picture();
    let picture = ClipboardPicture::of_page(&doc, 1).unwrap().drawn_within(&mut Budget::timed(OPEN, clock));
    let budget = PictureBudget { deadline: Instant::now() + Duration::from_secs(120), max_bytes: 64 * 1024 * 1024 };
    let raster = picture.raster(&budget).unwrap();
    assert!(!raster.rgba.as_chunks::<4>().0.iter().any(|p| p[..3] == [255, 0, 255]), "a box and not the picture");
}
