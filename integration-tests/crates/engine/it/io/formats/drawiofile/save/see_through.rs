//! A see-through cell saved as a `.drawio` file keeps its look: the fill and the line stay see-through and the
//! letters are as see-through as `textOpacity` alone says, over three saves and in the text of Copy as draw.io Diagram.

use diacraft_doc::Document;
use diacraft_testkit::mxfile::{ROOT_CELLS, mxfile};
use serde_json::json;

use crate::io::formats::drawiofile::drawio_edge_glue::doc;
use crate::io::formats::drawiofile::drawio_save_shapes::{reopen, save};
use crate::{blank_session, run};

const PICTURE: &str =
    "shape=image;html=1;image=data:image/svg+xml,%3Csvg xmlns=%22http://www.w3.org/2000/svg%22 width=%2210%22 height=%2210%22%3E%3C/svg%3E;";

/// The label of a cell, its keys, and the keys `opacity`, `fillOpacity`, `strokeOpacity` and `textOpacity` that the saved file says of it, in that order.
type Case = (&'static str, String, [Option<&'static str>; 4]);

fn cases() -> Vec<Case> {
    let colours = "fillColor=#0050ef;strokeColor=#001dbc;fontSize=20;";
    let faded = |text| [None, Some("30"), Some("30"), text];
    vec![
        ("A", format!("html=1;opacity=30;{colours}"), faded(None)),
        ("B", format!("opacity=30;{colours}"), faded(None)),
        ("C", format!("html=1;textOpacity=30;{colours}"), [None, None, None, Some("30")]),
        ("D", format!("html=1;opacity=30;textOpacity=50;{colours}"), faded(Some("50"))),
        ("E", format!("swimlane;html=1;opacity=30;{colours}"), faded(None)),
        // A picture has no fill or line of its own: `opacity` fades it.
        ("P", format!("{PICTURE}opacity=30;{colours}"), [Some("30"), None, None, None]),
    ]
}

/// The drawing the cases give, one below the other, and a connector `F` with `opacity=30`.
fn drawing() -> Document {
    let mut cells = String::new();
    for (row, (label, style, _)) in cases().iter().enumerate() {
        let y = 20 + 100 * row;
        cells.push_str(&format!(
            "<mxCell id=\"c{row}\" value=\"{label}\" style=\"{style}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"40\" y=\"{y}\" width=\"120\" height=\"80\" as=\"geometry\"/></mxCell>"
        ));
    }
    cells.push_str(
        "<mxCell id=\"f\" value=\"F\" style=\"html=1;opacity=30;strokeWidth=6;\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"300\" y=\"60\" as=\"sourcePoint\"/><mxPoint x=\"500\" y=\"60\" as=\"targetPoint\"/></mxGeometry></mxCell>",
    );
    let page = format!(
        "<diagram id=\"p\" name=\"Page-1\"><mxGraphModel page=\"1\" pageScale=\"1\" pageWidth=\"850\" pageHeight=\"1100\"><root>{ROOT_CELLS}{cells}</root></mxGraphModel></diagram>"
    );
    reopen(&mxfile(&[page]))
}

/// The style of the cell of `xml` whose `value` is `label`.
fn style_with(xml: &str, label: &str) -> String {
    let marked = format!("value=\"{label}\"");
    let cell = xml.split("<mxCell ").find(|cell| cell.contains(&marked)).unwrap_or_else(|| panic!("no cell with {marked}: {xml}"));
    let cell = cell.split('>').next().unwrap_or_default();
    cell.split_once(" style=\"").and_then(|(_, rest)| rest.split('"').next()).unwrap_or_default().to_owned()
}

fn key(style: &str, name: &str) -> Option<String> {
    style.split(';').find_map(|piece| piece.split_once('=').filter(|(own, _)| *own == name).map(|(_, value)| value.to_owned()))
}

/// Holds the file `xml` to the keys of each case and of the connector `F`.
fn hold(xml: &str, when: &str) {
    let names = ["opacity", "fillOpacity", "strokeOpacity", "textOpacity"];
    let connector = [("F", [None, None, Some("30"), None])];
    for (label, wanted) in cases().iter().map(|case| (case.0, case.2)).chain(connector) {
        let style = style_with(xml, label);
        for (name, want) in names.iter().zip(wanted) {
            assert_eq!(key(&style, name).as_deref(), want, "{when}, cell {label}, {name}: {style}");
        }
    }
}

#[test]
fn a_see_through_cell_keeps_its_look_through_three_saves() {
    let mut doc = drawing();
    for round in 1..=3 {
        let (xml, _) = save(&doc);
        hold(&xml, &format!("save {round}"));
        doc = reopen(&xml);
    }
}

#[test]
fn copy_as_a_diagram_says_the_same_keys() {
    let mut session = blank_session();
    session
        .edit("build", |doc| {
            *doc = drawing();
            Ok(())
        })
        .unwrap();
    let ids: Vec<u32> = doc(&session).pages.get(0).expect("a page").shapes.iter().map(|shape| shape.id).collect();
    let answer = run(&mut session, "edit.copy_drawio", json!({"ids": ids, "page": 1}));
    hold(answer["xml"].as_str().expect("the text of the copy"), "the copy");
}
