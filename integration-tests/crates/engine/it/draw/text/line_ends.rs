//! **A shape that grows with its words gets the height of the lines that are drawn**, which the rule of the run's language ends (`TEXTHEIGHT(TheText,Width)`).

use diacraft_doc::Owner;
use diacraft_engine::Session;
use diacraft_fonts::FontDb;
use diacraft_render::{TextFit, with_text_measurer};
use serde_json::json;

use crate::run;
use crate::support::native_common::pinned;
use crate::support::odg_build::{Dir, Drawing, id_of, open_drawing, rect_on};

/// The height of the shape `id` after its words are `text`.
fn height_of(s: &mut Session, id: u64, text: &str) -> f64 {
    run(s, "shape.set_text", json!({ "id": id, "text": text }));
    let page = s.document().unwrap().pages.get(0).unwrap();
    let shape = page.shapes.iter().find(|shape| u64::from(shape.id) == id).unwrap();
    shape.sheet.cell("Height").unwrap().value.as_ref().unwrap().number().unwrap()
}

#[test]
fn a_shape_that_grows_with_a_date_and_a_time_takes_the_height_of_three_lines() {
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = pinned();
    let id = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 4.0, "y": 5.0 }))["id"].as_u64().unwrap();
    // A room of 0.8 inch between margins of 4 points, in Arial of 12 points.
    run(&mut s, "text.format", json!({ "ids": [id], "font": "Arial", "size": 12 }));
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "Width", "formula": "0.911111 in" }));
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "Height", "formula": "TEXTHEIGHT(TheText,Width)" }));
    let one = height_of(&mut s, id, "x");
    let two = height_of(&mut s, id, "x\nx");
    let grown = height_of(&mut s, id, "2026-12-27 08:30-09:45");
    let lines = 1.0 + (grown - one) / (two - one);
    assert!((lines - 3.0).abs() < 1e-6, "{lines} lines, {grown} high, {one} for one line");
}

/// How the words `text` lie in a frame of 4.2 ideographs of 12 points, opened from an `.odg` whose default style states the western language `en-US` and, where
/// `asian` is not empty, the Asian language it names.
fn fit_of_an_odg(text: &str, asian: &str) -> TextFit {
    diacraft_engine::measure::use_bundled_fonts();
    let mut drawing = Drawing::new().common(&format!(
        "<style:default-style style:family=\"graphic\"><style:text-properties fo:font-size=\"12pt\" style:font-size-asian=\"12pt\" fo:language=\"en\" \
         fo:country=\"US\"{asian}/></style:default-style>"
    ));
    drawing.auto.push_str(
        "<style:style style:name=\"gr3\" style:family=\"graphic\"><style:graphic-properties draw:fill=\"none\" draw:stroke=\"none\" fo:padding=\"0cm\" \
         fo:wrap-option=\"wrap\" draw:auto-grow-height=\"false\" draw:auto-grow-width=\"false\"/></style:style>",
    );
    let drawing = drawing.page(&rect_on("gr3", "words", (2.0, 2.0, 1.778, 5.0), text));
    let dir = Dir::new();
    let session: Session = open_drawing(&dir, &drawing);
    let doc = session.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let at = doc.find_shape(Owner::Page(page), id_of(doc, 0, "words")).unwrap();
    with_text_measurer(doc, &FontDb::bundled(), |measurer| measurer.fit(&at, &[], 1.0)).unwrap()
}

#[test]
fn a_row_of_ideographs_in_an_odg_ends_its_lines_between_them() {
    let words = "ab 漢漢漢漢漢漢";
    // With the Asian language the run is Chinese, and a line ends between two ideographs.
    assert!(!fit_of_an_odg(words, " style:language-asian=\"zh\" style:country-asian=\"CN\"").broken_word);
    // With none the run is in the western language of the style, which nobody said of these letters: they end their lines as Chinese ones do.
    assert!(!fit_of_an_odg(words, "").broken_word);
    // A row of Hangul is one word under Korean too.
    assert!(fit_of_an_odg("가나다라마바사아자차카타파하거너", " style:language-asian=\"ko\" style:country-asian=\"KR\"").broken_word);
}
