//! The ground of the words of an HTML label (vector V164): a label whose words all stand on one background color has it as its
//! `TextBkgnd`, on a shape and on a connector.

use crate::model::mapping_vectors::shapes_model::{S, only, read_cells};
use crate::model::text_vectors::labelled;

const CELL: &str = "html=1;whiteSpace=wrap;fontSize=12;";

/// The ground and its transparency of the label `value` (HTML, escaped here) of a shape of `style`.
fn shape_ground(style: &str, value: &str) -> (Option<String>, Option<f64>) {
    let escaped = value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
    let read = read_cells(&labelled("2", style, &escaped, 0.0, 0.0, 200.0, 100.0));
    let shape = only(&read);
    let cells = S(&shape);
    (cells.t("TextBkgnd"), cells.o("TextBkgndTrans"))
}

/// The ground of the label `value` of a connector of `style`.
fn line_ground(style: &str, value: &str) -> Option<String> {
    let escaped = value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
    let read = read_cells(&format!(
        "<mxCell id=\"e\" value=\"{escaped}\" style=\"{style}\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"100\" y=\"100\" as=\"sourcePoint\"/>\
         <mxPoint x=\"500\" y=\"100\" as=\"targetPoint\"/></mxGeometry></mxCell>"
    ));
    S(&only(&read)).t("TextBkgnd")
}

#[test]
fn words_that_all_stand_on_one_ground_give_the_label_its_ground() {
    for value in [
        "<span style=\"background-color: #1f2937; color: #ffffff\">light words</span>",
        "<div style=\"background-color:#1F2937;color:white\">light<br>words</div>",
        "<div><font style=\"background-color: rgb(31, 41, 55);\" color=\"#ffffff\">light words</font></div>",
        "<span style=\"background-color:#1f2937\">light</span> <span style=\"background-color:#1f2937\">words</span>",
        // Spaces, line breaks and empty paragraphs outside the element do not count against it.
        "  <br><div><br></div><div style=\"background-color:#1f2937\">light words</div><p></p>&nbsp;",
        "<table><tr><td style=\"background-color:#1f2937\">light</td><td style=\"background-color:#1f2937\">words</td></tr></table>",
        // An inner element with no ground of its own stands on the outer one's.
        "<div style=\"background-color:#1f2937\">light <b>words</b> <span style=\"background-color:transparent\">here</span></div>",
        // A `background` that is one color and no more, and a color written another way.
        "<div><br></div><div style=\"background:#1F2937\">light words</div>&nbsp;",
        "<span style=\"background-color:#1f2937\">light</span> <span style=\"background:rgb(31,41,55)\">words</span>",
        // Words that draw nothing are on no ground, and count against none.
        "<span style=\"background-color:#1f2937\">light words</span><span style=\"font-size:0px\">unseen</span>",
    ] {
        assert_eq!(shape_ground(CELL, value), (Some("#1F2937".to_owned()), None), "{value}");
    }
}

#[test]
fn a_ground_behind_a_part_of_the_label_or_two_grounds_or_a_clear_one_give_none() {
    for value in [
        "<span style=\"background-color:#1f2937\">light</span> words",
        "<div>words</div><div style=\"background-color:#1f2937\">light</div>",
        "<span style=\"background-color:#1f2937\">light</span><span style=\"background-color:#ff0000\">words</span>",
        "<div style=\"background-color:#1f2937\">light <span style=\"background-color:#ff0000\">words</span></div>",
        "<span style=\"background-color:transparent\">words</span>",
        "<span style=\"background-color:rgba(0,0,0,0)\">words</span>",
        "<span style=\"background-color:nonsense\">words</span>",
        "<div style=\"background:url(x) #1f2937\">words</div>",
        "<div style=\"background-color:#1f2937; background:none\">words</div>",
        "<span style=\"color:red\">words</span>",
    ] {
        assert_eq!(shape_ground(CELL, value), (None, None), "{value}");
    }
}

#[test]
fn the_ground_of_the_words_is_drawn_over_the_ground_of_the_style() {
    let styled = format!("{CELL}labelBackgroundColor=#00FF00;");
    assert_eq!(shape_ground(&styled, "<span style=\"background-color:#1f2937\">words</span>").0.as_deref(), Some("#1F2937"));
    assert_eq!(shape_ground(&styled, "words").0.as_deref(), Some("#00FF00"), "the style's own, where the words have none");
}

#[test]
fn a_half_clear_ground_is_half_transparent() {
    let (ground, trans) = shape_ground(CELL, "<span style=\"background-color:rgba(255,0,0,0.5)\">words</span>");
    assert_eq!(ground.as_deref(), Some("#FF0000"));
    assert!(trans.is_some_and(|t| (t - 0.5).abs() < 0.005), "{trans:?}");
}

#[test]
fn a_connectors_label_has_the_ground_of_its_words() {
    let value = "<span style=\"background-color:#1f2937;color:#ffffff\">light words</span>";
    for style in ["html=1;", "html=1;labelBackgroundColor=none;", "html=1;labelBackgroundColor=#00FF00;"] {
        assert_eq!(line_ground(style, value).as_deref(), Some("#1F2937"), "{style}");
    }
    assert_eq!(line_ground("html=1;", "words").as_deref(), Some("#FFFFFF"), "a label with none keeps the style's");
}
