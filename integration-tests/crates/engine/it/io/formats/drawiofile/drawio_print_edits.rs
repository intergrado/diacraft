//! What an edit of a page that a draw.io file gave a print scale writes back: the paper and the print scale stay draw.io's until a person
//! changes the paper, the print zoom or the size of the page, and a drawing scale that a person sets is written as DiaCraft's own.

use diacraft_doc::RowKey;
use diacraft_engine::Session;
use diacraft_testkit::build::PageBuilder;
use diacraft_testkit::mxfile::mxfile;
use serde_json::{Value, json};

use super::drawio_print_setup::{boxed, on_page, page_of, paper, settings};
use super::drawio_save_shapes::{one_page, rect, save};
use crate::run;
use crate::support::native_common::{Dir, opened};

const LETTER: (&str, &str) = ("850", "1100");

/// A session with a page of Letter paper at the print scale `scale` and one box.
fn letter(dir: &Dir, scale: f64) -> Session {
    opened(&dir.write("made.drawio", mxfile(&[page_of(&paper(LETTER, scale), &boxed("a", (10.0, 10.0)))]).as_bytes()))
}

/// What the page of `s` is saved with, and whether the mark is on it.
fn saved(dir: &Dir, s: &mut Session) -> (String, bool) {
    settings(&text(dir, s)).swap_remove(0)
}

/// The file `s` is saved to.
fn text(dir: &Dir, s: &mut Session) -> String {
    run(s, "file.save_as", json!({ "path": dir.path("again.drawio") }));
    String::from_utf8(dir.read("again.drawio")).unwrap()
}

/// The settings of a page with no mark.
fn plain(size: (&str, &str), scale: f64) -> (String, bool) {
    (paper(size, scale), false)
}

/// Gives the cell `name` of the page the formula `formula`.
fn set(s: &mut Session, name: &str, formula: &str) {
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    run(s, "sheet.set_cell", json!({ "page": page, "cell": name, "formula": formula }));
}

/// The size of the page in inches.
fn size(s: &Session) -> (f64, f64) {
    let doc = s.document().unwrap();
    (on_page(doc, 0, "PageWidth").unwrap(), on_page(doc, 0, "PageHeight").unwrap())
}

#[test]
fn an_edit_of_the_shapes_leaves_the_paper_and_the_print_scale() {
    let dir = Dir::new();
    for scale in [0.1, 0.5, 1.5, 2.0] {
        let mut s = letter(&dir, scale);
        run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 0.5, "y": 0.5 }));
        assert_eq!(saved(&dir, &mut s), plain(LETTER, scale));
    }
}

#[test]
fn a_page_that_auto_size_made_larger_keeps_the_paper() {
    let dir = Dir::new();
    let mut s = letter(&dir, 2.0);
    run(&mut s, "page.auto_size", json!({ "on": true }));
    run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 25.0, "y": 10.0 }));
    assert!(size(&s).0 > 17.5, "the page grew: {:?}", size(&s));
    let xml = text(&dir, &mut s);
    assert_eq!(settings(&xml), [plain(LETTER, 2.0)]);
}

#[test]
fn a_page_of_whole_sheets_keeps_the_paper() {
    let dir = Dir::new();
    let mut s = letter(&dir, 0.5);
    run(&mut s, "page.size", json!({ "width": 12.75, "height": 11.0 }));
    assert_eq!(saved(&dir, &mut s), plain(LETTER, 0.5));
}

#[test]
fn another_printer_paper_is_the_paper_of_the_file() {
    let dir = Dir::new();
    for (choice, want) in [
        (json!({ "preset": "a4" }), ("826.77", "1169.29")),
        (json!({ "orientation": "landscape" }), ("1100", "850")),
        (json!({ "preset": "tabloid", "orientation": "landscape" }), ("1700", "1100")),
    ] {
        let mut s = letter(&dir, 2.0);
        let before = size(&s);
        run(&mut s, "page.paper", choice.clone());
        assert_eq!(size(&s), before, "{choice}: the page is as it was");
        assert_eq!(saved(&dir, &mut s), plain(want, 2.0), "{choice}");
    }
}

#[test]
fn a_page_that_is_turned_turns_the_paper_of_the_file() {
    let dir = Dir::new();
    for (size, turned) in [(LETTER, ("1100", "850")), (("827", "1169"), ("1169", "827")), (("1600", "900"), ("900", "1600"))] {
        let mut s = opened(&dir.write("made.drawio", mxfile(&[page_of(&paper(size, 1.5), &boxed("a", (10.0, 10.0)))]).as_bytes()));
        let way = if size.0.parse::<f64>().unwrap() > size.1.parse().unwrap() { ["portrait", "landscape"] } else { ["landscape", "portrait"] };
        run(&mut s, "page.orientation", json!({ "orientation": way[0] }));
        assert_eq!(saved(&dir, &mut s), plain(turned, 1.5), "{size:?}");
        // And back.
        run(&mut s, "page.orientation", json!({ "orientation": way[1] }));
        assert_eq!(saved(&dir, &mut s), plain(size, 1.5), "{size:?}");
    }
}

#[test]
fn another_print_zoom_is_the_print_scale_of_the_file() {
    let dir = Dir::new();
    for (zoom, scale) in [("0.8", 1.25), ("1", 1.0), ("0.0001", 1_000.0), ("5000", 0.001), ("0.3", 3.3333)] {
        let mut s = letter(&dir, 2.0);
        set(&mut s, "ScaleX", zoom);
        set(&mut s, "ScaleY", zoom);
        assert_eq!(saved(&dir, &mut s), plain(LETTER, scale), "Adjust to {zoom}");
    }
}

#[test]
fn a_fit_to_sheets_is_written_as_the_zoom_it_gives() {
    let dir = Dir::new();
    let mut s = letter(&dir, 2.0);
    // A page from a .drawio file has no margins: the test gives it the margins that the fit is counted with.
    for name in ["PageLeftMargin", "PageRightMargin", "PageTopMargin", "PageBottomMargin"] {
        set(&mut s, name, "0.25");
    }
    for (name, value) in [("OnPage", "1"), ("PagesX", "1"), ("PagesY", "1")] {
        set(&mut s, name, value);
    }
    // 17 inches inside the margins of a sheet of 8.5: 8 over 17.
    assert_eq!(saved(&dir, &mut s), plain(LETTER, 2.125));
}

#[test]
fn a_page_of_another_size_is_as_large_in_the_file() {
    let dir = Dir::new();
    let mut s = letter(&dir, 2.0);
    run(&mut s, "page.size", json!({ "width": 10.0, "height": 8.0 }));
    assert_eq!(saved(&dir, &mut s), plain(("500", "400"), 2.0));
    // And with another print zoom.
    set(&mut s, "ScaleX", "0.8");
    assert_eq!(saved(&dir, &mut s), plain(("800", "640"), 1.25));
}

#[test]
fn a_drawing_scale_that_is_set_is_written_with_the_mark_and_one_that_is_taken_off_leaves_the_print_scale() {
    let dir = Dir::new();
    // 1 to 2 is the number of the print scale too: it is a drawing scale all the same.
    for k in [50.0, 2.0] {
        let mut s = letter(&dir, 2.0);
        run(&mut s, "page.scale", json!({ "paper": 1.0, "drawing": k }));
        let xml = text(&dir, &mut s);
        assert_eq!(settings(&xml), [(paper(("1700", "2200"), k), true)], "1 to {k}");
        assert!(xml.contains(&format!("fontSize={};", 18.0 * k)) && xml.contains(&format!("strokeWidth={};", 3.0 * k)), "1 to {k}: {xml}");
        run(&mut s, "page.scale", json!({ "preset": "none" }));
        assert_eq!(saved(&dir, &mut s), plain(LETTER, 2.0), "after 1 to {k}");
    }
}

/// A row of the page that is no print scale, or no paper, is not taken for one: the page is written as it is.
#[test]
fn rows_that_say_no_print_scale_are_not_followed() {
    let dir = Dir::new();
    for (row, value) in [
        ("drawio_paper", "\"850\""),
        ("drawio_paper", "\"0 1100\""),
        ("drawio_paper", "\"NaN inf\""),
        ("drawio_print_scale", "\"-2\""),
        ("drawio_print_scale", "\"two\""),
    ] {
        let mut s = letter(&dir, 2.0);
        set(&mut s, &format!("User.{row}"), value);
        assert_eq!(saved(&dir, &mut s), plain(("1700", "2200"), 1.0), "{row} = {value}");
    }
}

/// A page may hold its print scale as its drawing scale, with the row that says so and no paper: it goes back to the file it came from.
#[test]
fn a_page_that_holds_its_print_scale_as_a_scale_is_written_with_no_mark() {
    let page = PageBuilder::new()
        .cell("PageWidth", "17")
        .cell("PageHeight", "22")
        .cell("PageScale", "1")
        .cell("DrawingScale", "2")
        .row_cell("User", None, RowKey::name("drawio_print_scale"), "Value", "2")
        .shape(rect(1, 10.0, 20.0, 2.0, 1.0));
    let (xml, _) = save(&one_page(page));
    assert_eq!(settings(&xml), [plain(LETTER, 2.0)], "{xml}");
}

/// What the page says of itself after the edits, for a person who reads Page Setup.
#[test]
fn the_page_setup_says_no_drawing_scale() {
    let dir = Dir::new();
    let mut s = letter(&dir, 2.0);
    let setup: Value = run(&mut s, "page.setup", json!({}));
    assert_eq!((&setup["scale"]["paper"], &setup["scale"]["drawing"]), (&json!(1.0), &json!(1.0)), "{setup}");
    assert_eq!((setup["width"].as_f64(), setup["height"].as_f64()), (Some(17.0), Some(22.0)), "{setup}");
}
