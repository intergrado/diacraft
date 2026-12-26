//! The part of its box that a shape draw.io draws itself has its label in: turned and mirrored with the outline, and for a label that
//! does not wrap, where the text begins, ends or has its middle. Places are px from the box's top left, y down.

use std::sync::Arc;

use diacraft_doc::{Shape, Value};

use crate::model::mapping_vectors::shapes_model::read_cells;

const WRAP: &str = "html=1;whiteSpace=wrap;";
const LONG: &str = "A label that is far wider than its part";

/// A vertex at (100, 100) with a label.
fn labelled(id: &str, parent: &str, style: &str, label: &str, (w, h): (f64, f64)) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"{label}\" style=\"{style}\" vertex=\"1\" parent=\"{parent}\"><mxGeometry x=\"100\" y=\"100\" width=\"{w}\" height=\"{h}\" as=\"geometry\"/></mxCell>"
    )
}

/// The first shape of the page of `cells`.
fn first(cells: &str) -> Arc<Shape> {
    read_cells(cells).doc.pages.get(0).and_then(|p| p.shapes.iter().next().cloned()).expect("a shape")
}

fn num(shape: &Shape, cell: &str) -> Option<f64> {
    shape.sheet.cells.get(cell).and_then(|c| c.value.as_ref()).and_then(Value::number)
}

fn formula(shape: &Shape, cell: &str) -> Option<String> {
    shape.sheet.cells.get(cell).and_then(|c| c.formula.text()).map(str::to_owned)
}

/// The text block on the page, `[left, top, right, bottom]` in px from the box's top left, as wide as `across` px along its text when that is given (a label as wide as its text).
fn block(shape: &Shape, across: Option<f64>) -> [f64; 4] {
    let (w, h) = (num(shape, "Width").expect("a width"), num(shape, "Height").expect("a height"));
    let held = num(shape, "TxtWidth").unwrap_or(w);
    let wide = across.map_or(held, |px| px / 100.0);
    let high = num(shape, "TxtHeight").unwrap_or(h);
    let pin = (num(shape, "TxtPinX").unwrap_or(w / 2.0), num(shape, "TxtPinY").unwrap_or(h / 2.0));
    // The block's own pin across follows its width.
    let share = match formula(shape, "TxtLocPinX").as_deref() {
        Some("TxtWidth") => 1.0,
        None if num(shape, "TxtLocPinX") == Some(0.0) => 0.0,
        _ => 0.5,
    };
    let (flip_x, flip_y) = (num(shape, "FlipX") == Some(1.0), num(shape, "FlipY") == Some(1.0));
    let x = if flip_x { w - pin.0 } else { pin.0 };
    let y = if flip_y { h - pin.1 } else { pin.1 };
    let angle = num(shape, "TxtAngle").unwrap_or(0.0);
    let (left, right, low, top) = if angle.abs() < 1e-6 {
        (x - wide * share, x + wide * (1.0 - share), y - high / 2.0, y + high / 2.0)
    } else {
        // Upward on the page: the text begins below.
        (x - high / 2.0, x + high / 2.0, y - wide * share, y + wide * (1.0 - share))
    };
    [left, h - top, right, h - low].map(|side| side * 100.0)
}

#[track_caller]
fn covers(shape: &Shape, want: [f64; 4], what: &str) {
    let got = block(shape, None);
    assert!(got.iter().zip(want).all(|(a, b)| (a - b).abs() < 0.01), "{what}: {got:?} is not {want:?}");
}

#[test]
fn v111_the_part_of_a_label_is_turned_and_mirrored_with_the_outline() {
    let keys = ["", "direction=south;", "direction=west;", "direction=north;", "flipH=1;", "flipV=1;"];
    for (style, size, parts) in [
        (
            "shape=cube;boundedLbl=1;",
            (120.0, 80.0),
            [
                [20.0, 20.0, 120.0, 80.0],
                [0.0, 20.0, 100.0, 80.0],
                [0.0, 0.0, 100.0, 60.0],
                [20.0, 0.0, 120.0, 60.0],
                [0.0, 20.0, 100.0, 80.0],
                [20.0, 0.0, 120.0, 60.0],
            ],
        ),
        (
            "shape=umlFrame;",
            (300.0, 200.0),
            [
                [0.0, 0.0, 60.0, 30.0],
                [270.0, 0.0, 300.0, 60.0],
                [240.0, 170.0, 300.0, 200.0],
                [0.0, 140.0, 30.0, 200.0],
                [240.0, 0.0, 300.0, 30.0],
                [0.0, 170.0, 60.0, 200.0],
            ],
        ),
        (
            "shape=callout;",
            (120.0, 80.0),
            [
                [0.0, 0.0, 120.0, 50.0],
                [30.0, 0.0, 120.0, 80.0],
                [0.0, 30.0, 120.0, 80.0],
                [0.0, 0.0, 90.0, 80.0],
                [0.0, 0.0, 120.0, 50.0],
                [0.0, 30.0, 120.0, 80.0],
            ],
        ),
        (
            "shape=umlLifeline;",
            (100.0, 300.0),
            [
                [0.0, 0.0, 100.0, 40.0],
                [60.0, 0.0, 100.0, 300.0],
                [0.0, 260.0, 100.0, 300.0],
                [0.0, 0.0, 40.0, 300.0],
                [0.0, 0.0, 100.0, 40.0],
                [0.0, 260.0, 100.0, 300.0],
            ],
        ),
    ] {
        for (key, part) in keys.into_iter().zip(parts) {
            for turned in ["", "horizontal=0;"] {
                let style = format!("{style}{WRAP}{key}{turned}");
                let alone = labelled("g", "1", &style, "Label", size);
                covers(&first(&alone), part, &style);
                let holding = format!("{alone}{}", labelled("k", "g", "", "", (5.0, 5.0)));
                let group = first(&holding);
                assert!(num(&group, "FlipX").is_none() && num(&group, "FlipY").is_none(), "{style}: a group has no flip cell");
                covers(&group, part, &format!("{style} with a member"));
            }
        }
    }
}

#[test]
fn v112_a_label_that_does_not_wrap_begins_ends_or_has_its_middle_where_its_part_does() {
    let tab = "shape=folder;boundedLbl=1;labelInHeader=1;tabWidth=70;tabHeight=30;";
    for (style, size, (left, right, middle), (top, bottom)) in [
        (tab.to_owned(), (200.0, 100.0), (130.0, 200.0, 165.0), (0.0, 30.0)),
        (format!("{tab}flipH=1;"), (200.0, 100.0), (0.0, 70.0, 35.0), (0.0, 30.0)),
        ("shape=folder;boundedLbl=1;tabHeight=30;".to_owned(), (200.0, 100.0), (0.0, 200.0, 100.0), (30.0, 100.0)),
        ("shape=cube;boundedLbl=1;".to_owned(), (120.0, 80.0), (20.0, 120.0, 70.0), (20.0, 80.0)),
        ("shape=umlLifeline;".to_owned(), (100.0, 300.0), (0.0, 100.0, 50.0), (0.0, 40.0)),
    ] {
        // As wide as a text of 260 px, which is wider than any of the parts.
        for (align, from, to) in [("left", left, left + 260.0), ("right", right - 260.0, right), ("center", middle - 130.0, middle + 130.0)] {
            let style = format!("{style}html=1;align={align};");
            let shape = first(&labelled("a", "1", &style, LONG, size));
            let width = formula(&shape, "TxtWidth").unwrap_or_default();
            assert!(width.starts_with("MAX(") && width.ends_with(",TEXTWIDTH(TheText))"), "{style}: {width}");
            let got = block(&shape, Some(260.0));
            assert!(got.iter().zip([from, top, to, bottom]).all(|(a, b)| (a - b).abs() < 0.01), "{style}: {got:?}, not {from} to {to}");
        }
    }
}

#[test]
fn v112_a_turned_label_that_does_not_wrap_begins_at_the_foot_of_its_part() {
    // The body of the callout is 50 px high: the text runs up from its foot, and past its top when it is longer.
    for (more, align, from, to) in
        [("", "left", 50.0, -210.0), ("", "right", 260.0, 0.0), ("", "center", 155.0, -105.0), ("flipV=1;", "left", 80.0, -180.0)]
    {
        let style = format!("shape=callout;horizontal=0;html=1;align={align};{more}");
        let got = block(&first(&labelled("a", "1", &style, LONG, (120.0, 80.0))), Some(260.0));
        assert!((got[3] - from).abs() < 0.01 && (got[1] - to).abs() < 0.01, "{style}: {got:?}, not {from} up to {to}");
        assert!(got[0].abs() < 0.01 && (got[2] - 120.0).abs() < 0.01, "{style}: across the body: {got:?}");
    }
}
