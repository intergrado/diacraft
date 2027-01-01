//! A pen's stroke saved as a `.drawio` file keeps its look: the stencil is written filled with the color of its line, and without the key, over three saves.

use diacraft_doc::Document;

use crate::io::formats::drawiofile::drawio_save_shapes::{reopen, save};

/// The label of a cell of the vector and the `strokeColor` and `fillColor` that the saved file says of it.
const CASES: [(&str, [&str; 2]); 8] = [
    ("plain", ["#000000", "#FFFFFF"]),
    ("lineShape", ["#000000", "#000000"]),
    ("red line", ["#FF0000", "#FF0000"]),
    ("red, green fill", ["#FF0000", "#FF0000"]),
    ("no line, green", ["none", "none"]),
    ("red, no fill", ["#FF0000", "#FF0000"]),
    ("blue 6 px, 50", ["#0000FF", "#0000FF"]),
    ("rect", ["#FF0000", "#00FF00"]),
];

/// The drawing that the pen vector opens as.
fn vector() -> Document {
    reopen(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../integration-tests/crates/mxfile/it/model/looks/pen.drawio")))
}

/// The style of the cell of `xml` whose `value` is `label`.
fn style_with(xml: &str, label: &str) -> String {
    let marked = format!("value=\"{label}\"");
    let cell = xml.split("<mxCell ").find(|cell| cell.contains(&marked)).unwrap_or_else(|| panic!("no cell with {marked}: {xml}"));
    cell.split_once(" style=\"").and_then(|(_, rest)| rest.split('"').next()).unwrap_or_default().to_owned()
}

fn key<'a>(style: &'a str, name: &str) -> Option<&'a str> {
    style.split(';').find_map(|piece| piece.split_once('=').filter(|(own, _)| *own == name).map(|(_, value)| value))
}

/// The stroke and the fill of the cell labelled `label`, and no `lineShape`.
fn hold(xml: &str, label: &str, [stroke, fill]: [&str; 2], when: &str) {
    let style = style_with(xml, label);
    assert_eq!([key(&style, "strokeColor"), key(&style, "fillColor")], [Some(stroke), Some(fill)], "{when}, cell {label}: {style}");
    assert_eq!(key(&style, "lineShape"), None, "{when}, cell {label}: {style}");
}

#[test]
fn a_pen_is_saved_filled_with_its_line_color_over_three_saves() {
    let mut doc = vector();
    for round in 1..=3 {
        let (xml, _) = save(&doc);
        for (label, wanted) in CASES {
            hold(&xml, label, wanted, &format!("save {round}"));
        }
        let blue = style_with(&xml, "blue 6 px, 50");
        assert_eq!((key(&blue, "fillOpacity"), key(&blue, "strokeOpacity")), (Some("50"), Some("50")), "save {round}: {blue}");
        doc = reopen(&xml);
    }
}

/// A pen on a stencil of draw.io's flowchart library is saved so too.
#[test]
fn a_pen_on_a_flowchart_stencil_is_saved_filled_with_its_line_color() {
    let cell = "<mxCell id=\"d\" value=\"decision\" style=\"shape=mxgraph.flowchart.decision;lineShape=1;fillColor=#00FF00;strokeColor=#FF0000;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"100\" y=\"100\" width=\"80\" height=\"60\" as=\"geometry\"/></mxCell>";
    let file = format!(
        "<mxfile><diagram id=\"a\" name=\"p\"><mxGraphModel><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{cell}</root></mxGraphModel></diagram></mxfile>"
    );
    let mut doc = reopen(&file);
    for round in 1..=3 {
        let (xml, _) = save(&doc);
        hold(&xml, "decision", ["#FF0000", "#FF0000"], &format!("save {round}"));
        doc = reopen(&xml);
    }
}
