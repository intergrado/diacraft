//! The line of a `lineEllipse` and the bars of a `process2` and a `process`: which way the line runs, where the bars stand
//! and where the label stands between them. Places are px from the box's top left, y down.

use std::sync::Arc;

use diacraft_doc::Shape;
use diacraft_mxfile::library::Figure;

use super::label_parts::{covers, first, labelled};
use crate::model::mapping_vectors::shapes_model::{S, read_cells, warning};

const IGNORED: &str = "drawio_style_keys_ignored";

/// What a label of these shapes is read with, so that its text block has the part of the box alone.
const TEXT: &str = "html=1;whiteSpace=wrap;align=left;verticalAlign=top;spacing=0;";

fn shape(style: &str, (w, h): (f64, f64)) -> Arc<Shape> {
    first(&labelled("a", "1", &format!("{style}{TEXT}"), "Text", (w, h)))
}

/// The places of the lines of the section after the box, in px.
fn lines(shape: &Shape, (w, h): (f64, f64)) -> Vec<(f64, f64)> {
    let drawn = S(shape).geo()[1].draw();
    drawn.into_iter().map(|(x, y)| (x * w, y * h)).collect()
}

#[track_caller]
fn places(got: &[(f64, f64)], want: &[(f64, f64)], what: &str) {
    assert_eq!(got.len(), want.len(), "{what}: {got:?} is not {want:?}");
    assert!(got.iter().zip(want).all(|(a, b)| (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01), "{what}: {got:?} is not {want:?}");
}

/// Both bars of a shape whose box is `h` px high, from the top to the foot.
fn bars(left: f64, right: f64, h: f64) -> [(f64, f64); 4] {
    [(left, 0.0), (left, h), (right, 0.0), (right, h)]
}

#[test]
fn a_line_ellipse_has_an_upright_line_for_the_word_vertical_alone() {
    let size = (100.0, 60.0);
    let level = [(0.0, 30.0), (100.0, 30.0)];
    for (style, want) in [
        ("shape=lineEllipse;perimeter=ellipsePerimeter;", level),
        ("shape=lineEllipse;line=vertical;", [(50.0, 0.0), (50.0, 60.0)]),
        ("shape=lineEllipse;line=horizontal;", level),
        ("shape=lineEllipse;line=Vertical;", level),
        ("shape=lineEllipse;line=1;", level),
        ("shape=lineEllipse;line=none;", level),
        ("shape=lineEllipse;line=;", level),
        // Turned a quarter, the upright line is level and runs from the right to the left.
        ("shape=lineEllipse;line=vertical;direction=south;", [(100.0, 30.0), (0.0, 30.0)]),
    ] {
        places(&lines(&shape(style, size), size), &want, style);
        covers(&shape(style, size), [0.0, 0.0, 100.0, 60.0], style);
    }
}

#[test]
fn the_key_line_is_read_on_a_line_ellipse_alone() {
    let ignored = |style: &str| warning(&read_cells(&labelled("a", "1", style, "", (100.0, 60.0))), IGNORED).1;
    assert_eq!(ignored("shape=lineEllipse;line=vertical;"), Vec::<String>::new());
    assert_eq!(ignored("shape=lineEllipse;line=1;"), Vec::<String>::new());
    assert_eq!(ignored("shape=ellipse;line=vertical;"), ["line 1"]);
}

/// V176 and the vectors of the two shapes: the style, the box, the bars and the label's block. A `process` is the same shape as a `process2`.
#[test]
fn the_bars_are_a_share_of_the_width_or_px_and_the_label_is_between_them() {
    let size = (120.0, 60.0);
    for name in ["process2", "process"] {
        for (keys, (left, right), label) in [
            ("", (12.0, 108.0), Some([12.0, 0.0, 108.0, 60.0])),
            ("size=0.25;", (30.0, 90.0), Some([30.0, 0.0, 90.0, 60.0])),
            ("fixedSize=1;size=20;", (20.0, 100.0), Some([20.0, 0.0, 100.0, 60.0])),
            ("fixedSize=1;", (0.1, 119.9), Some([0.1, 0.0, 119.9, 60.0])),
            ("fixedSize=1;size=200;", (120.0, 0.0), None),
            ("size=0.7;", (84.0, 36.0), None),
            ("fixedSize=0;size=0.25;", (30.0, 90.0), Some([30.0, 0.0, 90.0, 60.0])),
            ("size=0.25;flipH=1;", (30.0, 90.0), Some([30.0, 0.0, 90.0, 60.0])),
        ] {
            let style = format!("shape={name};{keys}");
            let shape = shape(&style, size);
            places(&lines(&shape, size), &bars(left, right, 60.0), &style);
            if let Some(label) = label {
                covers(&shape, label, &style);
            }
        }
        let odd = shape(&format!("shape={name};"), (95.0, 60.0));
        places(&lines(&odd, (95.0, 60.0)), &bars(9.5, 85.5, 60.0), "95 by 60");
    }
}

#[test]
fn bars_turned_a_quarter_are_level_and_the_label_is_between_them() {
    let size = (60.0, 120.0);
    for name in ["process2", "process"] {
        let style = format!("shape={name};fixedSize=1;size=20;direction=south;");
        let turned = shape(&style, size);
        places(&lines(&turned, size), &[(60.0, 20.0), (0.0, 20.0), (60.0, 100.0), (0.0, 100.0)], &style);
        covers(&turned, [0.0, 20.0, 60.0, 100.0], &style);
    }
}

/// What the open builds for a shape keeps its px at any size: `px` of the second section's rows, along x, and of its label.
#[test]
fn a_resize_keeps_the_bars_in_px_with_fixed_size_and_as_a_share_without_it() {
    let built = |shape: &str, kept: Option<&str>, (w, h): (f64, f64)| {
        let figure = Figure { shape, kept, ..Figure::default() }.built(w / 100.0, h / 100.0).expect("a figure");
        let at = |row: &diacraft_doc::Row| {
            row.cells.get("X").and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).expect("a place") * 100.0
        };
        let places: Vec<f64> = figure.sections[1].rows.iter().map(|row| at(row)).collect();
        (places, figure.label.map(|sides| sides.map(|side| side * 100.0)))
    };
    let near = |a: &[f64], b: &[f64]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-6);
    let (fixed, label) = built("process2", Some("size=20;fixedSize=1"), (240.0, 120.0));
    assert!(near(&fixed, &[20.0, 20.0, 220.0, 220.0]), "{fixed:?}");
    assert!(label.is_some_and(|label| near(&label, &[20.0, 0.0, 20.0, 0.0])), "{label:?}");
    let (share, label) = built("process2", None, (240.0, 120.0));
    assert!(near(&share, &[24.0, 24.0, 216.0, 216.0]), "{share:?}");
    assert!(label.is_some_and(|label| near(&label, &[24.0, 0.0, 24.0, 0.0])), "{label:?}");
    let (upright, _) = built("lineEllipse", Some("line=vertical"), (200.0, 60.0));
    assert!(near(&upright, &[100.0, 100.0]), "{upright:?}");
}

#[test]
fn each_keeps_the_values_that_drew_it() {
    for (style, kept) in [
        ("shape=lineEllipse;line=vertical;", "line=vertical"),
        ("shape=process2;fixedSize=1;size=20;", "size=20;fixedSize=1"),
        ("shape=process2;fixedSize=1;", "fixedSize=1"),
    ] {
        let shape = shape(style, (120.0, 60.0));
        assert_eq!(S(&shape).user().get("drawio_library_values").map(String::as_str), Some(kept), "{style}");
    }
}
