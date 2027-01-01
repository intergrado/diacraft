//! The words of the three measures (S-R9, its vector SV3): the length in the page's drawing unit, a space and the unit's short name with its
//! period, with the decimals the value has and no zeros after them. Every test drives the public commands.

use diacraft_doc::{CellAddr, RowKey};
use serde_json::json;

use super::super::dims::tests::shown;
use super::{AT, cell, drawing, drop_at, held, run};
use crate::Session;

const MEASURES: [&str; 3] = ["drawing-tools.measure-tool", "drawing-tools.horizontal-measure", "drawing-tools.vertical-measure"];

const MM_PER_INCH: f64 = 25.4;

/// A measure tool whose end stands `length` drawing inches to the right of its begin. A command takes paper inches, `per_inch` drawing inches to each.
fn measure_of_length(s: &mut Session, length: f64, per_inch: f64) -> u32 {
    let id = drop_at(s, "drawing-tools.measure-tool", AT);
    let end_x = (cell(s, id, "BeginX") + length) / per_inch;
    run(s, "shape.set_end", json!({"id": id, "end": "end", "x": end_x}));
    id
}

fn evaluated(s: &mut Session, id: u32, formula: &str) -> f64 {
    run(s, "sheet.evaluate", json!({"id": id, "page": 1, "formula": formula}))["value"].as_f64().unwrap()
}

#[test]
fn a_fresh_measure_says_its_length_a_space_and_the_unit_with_its_period() {
    let mut s = drawing("metric");
    for master in MEASURES {
        let id = drop_at(&mut s, master, AT);
        assert_eq!(shown(&s, id), "30 mm.", "{master}");
    }
}

#[test]
fn a_measure_has_the_decimals_of_its_length_at_most_four_and_no_zeros_after_them() {
    let mut s = drawing("metric");
    let cases = [
        (30.5 / MM_PER_INCH, "30.5 mm."),
        (30.25 / MM_PER_INCH, "30.25 mm."),
        (0.001 / MM_PER_INCH, "0.001 mm."),
        (33.333 / MM_PER_INCH, "33.333 mm."),
        (33.5 / MM_PER_INCH, "33.5 mm."),
        (1234.5 / MM_PER_INCH, "1234.5 mm."),
        (1.0, "25.4 mm."),
        (1.0 / 3.0, "8.4667 mm."),
    ];
    for (length, words) in cases {
        let id = measure_of_length(&mut s, length, 1.0);
        assert_eq!(shown(&s, id), words, "{length} in");
    }
}

#[test]
fn a_measure_names_the_unit_of_the_page_and_reads_a_scaled_page() {
    // The scale (paper, then drawing), the length in drawing inches and the words.
    let cases = [
        (("in", 1.0), ("in", 1.0), 1.18, "1.18 in."),
        (("in", 1.0), ("ft", 1.0), 30.0, "2.5 ft."),
        (("mm", 1.0), ("cm", 1.0), 350.0 / MM_PER_INCH, "35 cm."),
        (("mm", 1.0), ("m", 1.0), 30_000.0 / MM_PER_INCH, "30 m."),
        (("mm", 100.0), ("km", 1.0), 2_000_000.0 / MM_PER_INCH, "2 km."),
        (("in", 1.0), ("mi", 1.0), 3.0 * 63_360.0, "3 mi."),
        (("mm", 1.0), ("mm", 100.0), 3000.0 / MM_PER_INCH, "3000 mm."),
    ];
    for ((paper_unit, paper), (drawing_unit, on_drawing), length, words) in cases {
        let mut s = drawing("metric");
        run(&mut s, "page.scale", json!({"paper": paper, "paper_unit": paper_unit, "drawing": on_drawing, "drawing_unit": drawing_unit}));
        let ruler = drop_at(&mut s, "rectangle", AT);
        let per_inch = evaluated(&mut s, ruler, "ThePage!DrawingScale/ThePage!PageScale");
        let id = measure_of_length(&mut s, length, per_inch);
        assert_eq!(shown(&s, id), words, "{paper} {paper_unit} = {on_drawing} {drawing_unit}");
    }
}

#[test]
fn a_fresh_measure_holds_its_words_at_12_point_in_one_line_of_its_block_in_the_face_of_the_theme() {
    let mut s = drawing("metric");
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    let plain = drop_at(&mut s, "rectangle", AT);
    run(&mut s, "shape.set_text", json!({"id": plain, "text": "30 mm."}));
    for master in MEASURES {
        let id = drop_at(&mut s, master, AT);
        assert_eq!(shown(&s, id), "30 mm.", "{master}");
        let size = held(&s, id, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")).unwrap_or(f64::NAN);
        assert!((size - 12.0 / 72.0).abs() < 1e-9, "{master}: its words are {size} in tall");
        // The block is M6's, never narrower than its words, and the words take one line of it.
        let block = cell(&s, id, "TxtWidth");
        assert!(block >= 0.6465 - 1e-4, "{master}: the block is {block} in");
        let (in_block, on_one_line) = (evaluated(&mut s, id, "TEXTHEIGHT(TheText,TxtWidth)"), evaluated(&mut s, id, "TEXTHEIGHT(TheText)"));
        assert!(
            (in_block - on_one_line).abs() < 1e-9,
            "{master}: the words take {in_block} in of height in the block and {on_one_line} in on a line"
        );
        let doc = s.document().unwrap();
        let page = doc.pages.get(0).unwrap().id;
        let faces: Vec<Option<String>> = crate::formatting::look_of(doc, page, &[plain, id]).unwrap().into_iter().map(|look| look.font).collect();
        assert_eq!(faces[1], faces[0], "{master}: the face of the theme");
    }
}
