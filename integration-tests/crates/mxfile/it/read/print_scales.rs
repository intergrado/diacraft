//! A page of a draw.io file whose `pageScale` is draw.io's own print scale: the drawing is read 1 to 1 at every scale, and how the
//! page prints is kept beside it. A page with DiaCraft's mark (`diacraftScaled`) has a drawing scale.

use diacraft_doc::{Page, SectionKey, Shape, Sheet};
use diacraft_mxfile::Read;

use crate::model::mapping_vectors::shapes_model::{S, close, read_with, read_xml, top, vtx};

/// The print scales tried: the smallest and the largest that the reported files have, two between them and the largest a page takes.
const SCALES: [f64; 5] = [0.1, 0.5, 1.5, 2.0, 1_000.0];

/// The `User` rows of a page that keep a file's print scale and its paper.
const ROWS: [&str; 2] = ["drawio_print_scale", "drawio_paper"];

/// The cells that would say a drawing scale.
const DRAWING_SCALE: [&str; 3] = ["PageScale", "DrawingScale", "DrawingScaleType"];

const MARGINS: [&str; 4] = ["PageLeftMargin", "PageRightMargin", "PageTopMargin", "PageBottomMargin"];

/// The settings of a page of US Letter at `scale`.
fn letter(scale: f64) -> String {
    format!("pageWidth=\"850\" pageHeight=\"1100\" pageScale=\"{scale}\"")
}

/// A box with words of 18 px in a line of 3 px, and a connector with ends, inside the first sheet at every scale of [`SCALES`].
fn cells() -> String {
    let style = "rounded=0;whiteSpace=wrap;html=1;fontSize=18;strokeWidth=3;spacing=4;shadow=1;";
    let line = "<mxCell id=\"3\" value=\"way\" style=\"startArrow=classic;endArrow=block;startSize=4;endSize=9;fontSize=13;\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"10\" y=\"80\" as=\"sourcePoint\"/><mxPoint x=\"70\" y=\"80\" as=\"targetPoint\"/></mxGeometry></mxCell>";
    format!("{}{line}", vtx("2", "1", style, 10.0, 20.0, 60.0, 30.0).replace("value=\"\"", "value=\"Room\""))
}

/// The page at `at` of `read`.
fn page(read: &Read, at: usize) -> &Page {
    read.doc.pages.get(at).expect("the page")
}

/// The number the cell `name` of `sheet` itself holds.
fn number(sheet: &Sheet, name: &str) -> Option<f64> {
    sheet.cell(name)?.value.as_ref()?.number()
}

/// The text of the `User` row `name` of `sheet`.
fn row(sheet: &Sheet, name: &str) -> Option<String> {
    let row = sheet.section(&SectionKey::new("User", None))?.rows.iter().find(|row| row.name.as_deref() == Some(name))?;
    Some(row.cells.get("Value")?.value.as_ref()?.text().to_owned())
}

/// What a page with no scale of its own holds for the cells of a drawing scale.
fn unscaled() -> [Option<f64>; 3] {
    DRAWING_SCALE.map(|name| number(&page(&read_with(&letter(1.0), ""), 0).sheet, name))
}

#[test]
fn a_page_of_draw_io_has_no_drawing_scale_at_any_print_scale() {
    for scale in SCALES {
        let read = read_with(&letter(scale), &cells());
        let sheet = &page(&read, 0).sheet;
        assert_eq!(DRAWING_SCALE.map(|name| number(sheet, name)), unscaled(), "at {scale}");
        // The page is the part of the drawing that one sheet of the paper holds.
        close(number(sheet, "PageWidth").unwrap(), 8.5 * scale, "PageWidth");
        close(number(sheet, "PageHeight").unwrap(), 11.0 * scale, "PageHeight");
        // And it prints on that one sheet.
        for name in ["ScaleX", "ScaleY"] {
            close(number(sheet, name).unwrap_or_else(|| panic!("no {name} at {scale}")) * scale, 1.0, name);
        }
        assert_eq!(ROWS.map(|name| row(sheet, name)), [Some(scale.to_string()), Some("850 1100".to_owned())], "at {scale}");
    }
}

#[test]
fn a_page_with_the_print_scale_1_is_read_with_no_print_zoom() {
    for settings in ["", "pageWidth=\"850\" pageHeight=\"1100\"", &letter(1.0), &letter(1.000_01)] {
        let read = read_with(settings, &cells());
        let sheet = &page(&read, 0).sheet;
        assert_eq!(["ScaleX", "ScaleY"].map(|name| number(sheet, name)), [None, None], "{settings}");
        // The format that the file gives is kept, the sheet that Auto Size grows the page by.
        let format = settings.contains("pageWidth").then(|| "850 1100".to_owned());
        assert_eq!(ROWS.map(|name| row(sheet, name)), [None, format], "{settings}");
    }
}

#[test]
fn a_box_and_its_words_are_as_large_as_with_no_print_scale() {
    let shapes = |scale: f64| -> Vec<(Shape, f64)> {
        let read = read_with(&letter(scale), &cells());
        let height = number(&page(&read, 0).sheet, "PageHeight").unwrap();
        top(&read).iter().map(|shape| (Shape::clone(shape), height)).collect()
    };
    let plain = shapes(1.0);
    assert_eq!(plain.len(), 2);
    for scale in SCALES {
        let at_scale = shapes(scale);
        assert_eq!(at_scale.len(), plain.len());
        for ((got, height), (want, plain_height)) in at_scale.iter().zip(&plain) {
            assert_eq!(got.sheet.sections, want.sheet.sections, "letters and outlines at {scale}");
            assert_eq!(got.sheet.cells.len(), want.sheet.cells.len(), "at {scale}");
            for (name, cell) in want.sheet.cells.iter() {
                let name = name.as_str();
                if let (true, Some(from_top)) = (["PinY", "BeginY", "EndY"].contains(&name), S(want).o(name)) {
                    // Places are measured from the bottom of the page, which is lower on a larger one.
                    close(height - S(got).n(name), plain_height - from_top, &format!("{name} from the top at {scale}"));
                } else {
                    assert_eq!(got.sheet.cell(name), Some(cell), "{name} at {scale}");
                }
            }
        }
    }
}

#[test]
fn each_page_has_a_print_scale_of_its_own() {
    let model = |settings: &str| {
        format!(
            "<diagram name=\"P\"><mxGraphModel {settings}><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{}</root></mxGraphModel></diagram>",
            cells()
        )
    };
    let sideways = "pageWidth=\"1169\" pageHeight=\"826.77\" pageScale=\"0.1\"";
    let marked = format!("{} diacraftScaled=\"1\"", letter(2.0));
    let read = read_xml(&format!("<mxfile>{}{}{}</mxfile>", model(&letter(2.0)), model(sideways), model(&letter(1.0))));
    let rows = |at: usize| ROWS.map(|name| row(&page(&read, at).sheet, name));
    assert_eq!(rows(0), [Some("2".to_owned()), Some("850 1100".to_owned())]);
    assert_eq!(rows(1), [Some("0.1".to_owned()), Some("1169 826.77".to_owned())]);
    assert_eq!(rows(2), [None, Some("850 1100".to_owned())]);
    let zooms: Vec<Option<f64>> = (0..3).map(|at| number(&page(&read, at).sheet, "ScaleX")).collect();
    assert_eq!(zooms, [Some(0.5), Some(10.0), None]);
    // A page with the mark beside one with none.
    let read = read_xml(&format!("<mxfile>{}{}</mxfile>", model(&marked), model(&letter(2.0))));
    let scales: Vec<f64> = (0..2).map(|at| number(&page(&read, at).sheet, "DrawingScale").unwrap_or(1.0)).collect();
    assert_eq!(scales, [2.0, 1.0]);
}

#[test]
fn a_page_with_diacrafts_mark_has_a_drawing_scale_and_no_print_zoom() {
    for scale in SCALES {
        let read = read_with(&format!("{} diacraftScaled=\"1\"", letter(scale)), &cells());
        let sheet = &page(&read, 0).sheet;
        assert_eq!(DRAWING_SCALE.map(|name| number(sheet, name)), [Some(1.0), Some(scale), Some(3.0)], "at {scale}");
        close(number(sheet, "PageWidth").unwrap(), 8.5 * scale, "PageWidth");
        assert_eq!(["ScaleX", "ScaleY"].map(|name| number(sheet, name)), [None, None], "at {scale}");
        assert_eq!(ROWS.map(|name| row(sheet, name)), [None, None], "at {scale}");
    }
}

/// draw.io lays the sheets of a page edge to edge, and a print shares a band as wide as both margins between two sheets: a page has none, of one sheet or of several.
#[test]
fn a_page_of_draw_io_has_no_margins() {
    // Shapes on the first sheet and one on the second.
    let far = |scale: f64| cells() + &vtx("4", "1", "", 900.0 * scale, 10.0, 10.0, 10.0);
    let margins = |settings: &str, cells: &str| MARGINS.map(|name| number(&page(&read_with(settings, cells), 0).sheet, name));
    let of_a_drawing_scale = margins(&format!("{} diacraftScaled=\"1\"", letter(1.0)), &cells());
    assert_ne!(of_a_drawing_scale, [Some(0.0); 4], "a page with the mark keeps the margins it began with");
    for scale in [0.5, 1.0, 2.0] {
        assert_eq!(margins(&letter(scale), &far(scale)), [Some(0.0); 4], "two sheets at {scale}");
        assert_eq!(margins(&letter(scale), &cells()), [Some(0.0); 4], "one sheet at {scale}");
        assert_eq!(margins(&format!("{} diacraftScaled=\"1\"", letter(scale)), &far(scale)), of_a_drawing_scale, "a drawing scale of {scale}");
    }
}

/// The page that a colour adds is no sheet of draw.io's: it holds no print scale, and pages of one colour share it whatever theirs are.
#[test]
fn the_page_of_a_colour_has_no_print_scale() {
    let model = |scale: f64| {
        format!(
            "<diagram name=\"P\"><mxGraphModel {} background=\"#FFCC00\"><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/></root></mxGraphModel></diagram>",
            letter(scale)
        )
    };
    let read = read_xml(&format!("<mxfile>{}{}</mxfile>", model(2.0), model(0.5)));
    assert_eq!(read.doc.pages.len(), 3);
    let colour = page(&read, 2);
    assert!(colour.background);
    assert_eq!(ROWS.map(|name| row(&colour.sheet, name)), [None, None]);
    assert_eq!(DRAWING_SCALE.map(|name| number(&colour.sheet, name)), unscaled());
    assert_eq!([0, 1].map(|at| page(&read, at).back_page), [Some(colour.id); 2]);
}
