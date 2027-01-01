//! How high the lines of an HTML label stand (S-R62). A pixel is a hundredth of an inch, and every cell here has letters of 12 pixels,
//! whose lines draw.io sets 14.4 pixels high, also where the letters on them are smaller.

use diacraft_testkit::mxfile::{ROOT_CELLS, mxfile};
use serde_json::json;

use crate::draw::shapes::edit::doc;
use crate::run;
use crate::support::odg_build::{Dir, open_bytes_in};

/// How high the lines of `label` stand in all, in pixels.
fn height(label: &str) -> f64 {
    let value = label.replace('<', "&lt;").replace('"', "&quot;");
    let style = "whiteSpace=wrap;html=1;fontSize=12;";
    let cell = format!(
        "<mxCell id=\"b\" value=\"{value}\" style=\"{style}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"40\" y=\"40\" width=\"200\" height=\"80\" as=\"geometry\"/></mxCell>"
    );
    let page = format!("<diagram id=\"p\" name=\"Page-1\"><mxGraphModel><root>{ROOT_CELLS}{cell}</root></mxGraphModel></diagram>");
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.drawio", mxfile(&[page]).as_bytes());
    let page = doc(&s).pages.get(0).unwrap();
    let place = json!({ "page": page.id, "id": page.shapes.get(0).unwrap().id, "formula": "TEXTHEIGHT(TheText,Width)-TopMargin-BottomMargin" });
    let answer = run(&mut s, "sheet.evaluate", place);
    100.0 * answer["value"].as_f64().unwrap_or_else(|| panic!("{label}: {answer}"))
}

#[test]
fn a_label_whose_breaks_have_the_size_of_the_letters_before_them_has_the_lines_of_draw_io() {
    for label in [
        "one<br>two",
        "<font style=\"font-size:8px\">one<br>two</font>",
        "<div><font style=\"font-size:8px\">one</font></div><div><font style=\"font-size:8px\">two</font></div>",
        "<div><font style=\"font-size:8px\">one</font></div><div>two</div>",
    ] {
        let high = height(label);
        assert!((high - 28.8).abs() < 0.02, "{label}: {high}");
    }
}

/// The `br` stands outside the `font`, so it has the 12 pixels of the cell and makes the first line 14.4 pixels high, which is draw.io's height of it: the two lines are 28.8 pixels. By the letters of 8
/// pixels alone the first line is 9.6 pixels high, and the two are 24.
#[test]
fn a_br_outside_the_font_of_the_letters_before_it_makes_their_line_as_high_as_draw_io_has_it() {
    let high = height("<font style=\"font-size:8px\">one</font><br>two");
    assert!((high - 28.8).abs() < 0.02, "{high}");
}
