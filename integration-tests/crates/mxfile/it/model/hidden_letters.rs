//! Letters of size 0 or in a clear colour in an HTML label: hidden words of the shape's text, on a `Character` row that keeps their size of 0 or their
//! clear colour. Every file here is made in code.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Shape, TextPart};

use crate::model::mapping_vectors::shapes_model::{only, read_cells};
use crate::model::text_vectors::{C, ix_rows, labelled};

/// One stretch of a text: its words, whether they are hidden, and the `Size`, `ColorTrans` and `Color` of its `Character` row.
type Stretch = (String, bool, Option<f64>, Option<f64>, String);

fn escaped(html: &str) -> String {
    html.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The shape of a box of 12 px letters whose label is `html`.
fn shape(html: &str) -> Arc<Shape> {
    only(&read_cells(&labelled("2", "html=1;whiteSpace=wrap;fontSize=12;", &escaped(html), 40.0, 40.0, 200.0, 80.0)))
}

fn runs(shape: &Shape) -> Vec<Stretch> {
    let rows: BTreeMap<u32, BTreeMap<String, C>> = ix_rows(&shape.sheet, "Character");
    let parts = shape.text.as_ref().map(|text| text.parts.as_slice()).unwrap_or_default();
    let mut cp = 0;
    let mut out = Vec::new();
    for part in parts {
        let (words, hidden) = match part {
            TextPart::Cp(ix) => {
                cp = *ix;
                continue;
            }
            TextPart::Chars(words) => (words.to_string(), false),
            TextPart::Hidden(words) => (words.to_string(), true),
            _ => continue,
        };
        let row = &rows[&cp];
        let number = |name: &str| row.get(name).and_then(|cell| cell.num);
        let colour = row.get("Color").map(|cell| cell.text.clone()).unwrap_or_default();
        out.push((words, hidden, number("Size"), number("ColorTrans"), colour));
    }
    out
}

/// The words a shape shows.
fn shown(shape: &Shape) -> String {
    runs(shape).into_iter().filter(|run| !run.1).map(|run| run.0).collect()
}

#[test]
fn letters_of_no_size_are_hidden_words_on_a_row_of_size_0() {
    for size in ["0px", "0pt", "0em", "0"] {
        let got = runs(&shape(&format!("<span style=\"font-size: {size}\">code</span>Start")));
        let got: Vec<_> = got.iter().map(|r| (r.0.as_str(), r.1, r.2)).collect();
        assert_eq!(got, [("code", true, Some(0.0)), ("Start", false, Some(0.12))], "{size}");
    }
}

#[test]
fn letters_in_a_clear_colour_are_hidden_words_that_keep_their_size() {
    for colour in ["transparent", "rgba(0, 0, 0, 0)", "rgb(255 0 0 / 0%)", "#00000000", "hsla(0, 0%, 0%, 0)"] {
        let got = runs(&shape(&format!("<span style=\"color: {colour}\">code</span>Start")));
        assert_eq!((got[0].1, got[0].2, got[0].3), (true, Some(0.12), Some(1.0)), "{colour}: {got:?}");
        assert_eq!((got[1].1, got[1].2, got[1].3), (false, Some(0.12), None), "{colour}");
    }
    let both = runs(&shape("<span style=\"font-size: 0px; color: rgba(0, 0, 0, 0)\">code</span>Start"));
    assert_eq!((both[0].1, both[0].2, both[0].3), (true, Some(0.0), Some(1.0)), "{both:?}");
}

#[test]
fn a_line_of_hidden_letters_alone_is_no_line() {
    let code = "<div style=\"font-size: 0px\">code</div>";
    assert_eq!(shown(&shape(&format!("{code}<div>Start</div>"))), "Start");
    assert_eq!(shown(&shape(&format!("<div>Start</div>{code}"))), "Start");
    assert_eq!(shown(&shape(&format!("<div>Start</div>{code}<div>end</div>"))), "Start\nend");
    assert_eq!(shown(&shape(&format!("{code}{code}"))), "");
}

#[test]
fn a_half_clear_colour_is_half_transparent() {
    let got = runs(&shape("<span style=\"color: rgba(255, 0, 0, 0.5)\">half</span> whole"));
    let trans = got[0].3.expect("a transparency");
    assert!((trans - (1.0 - 128.0 / 255.0)).abs() < 1e-3, "{trans}");
    assert_eq!((got[0].1, got[0].2, got[0].4.as_str()), (false, Some(0.12), "#FF0000"));
    assert_eq!(got[1].3, None);
}

#[test]
fn a_very_small_size_that_is_not_0_is_held_as_before_and_a_font_colour_of_transparent_is_no_colour() {
    let got = runs(&shape("<span style=\"font-size: 0.1px\">tiny</span><font color=\"transparent\">seen</font>"));
    assert_eq!((got[0].1, got[0].2), (false, Some(0.01)), "1 px, the least a label is drawn at");
    assert_eq!((got[1].1, got[1].2, got[1].3), (false, Some(0.12), None), "a browser takes no colour from that attribute");
}
