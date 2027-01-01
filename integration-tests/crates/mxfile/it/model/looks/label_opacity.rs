//! `opacity` thins the fill and the line of a cell and not its label, which `textOpacity` alone thins: on a shape,
//! on a lane and on a connector, with `html=1` and without.

use std::sync::Arc;

use diacraft_doc::Shape;

use crate::model::mapping_vectors::shapes_model::{S, close, only, read_cells};
use crate::model::text_vectors::{ix_rows, labelled};

/// The styles of the three kinds of cell that hold a label, with `html=1` and without.
const BOXES: [&str; 4] = ["html=1;", "", "swimlane;html=1;", "swimlane;"];

/// `ColorTrans` of each `Character` row of `shape`, by its index; 0 where no cell says it.
fn letters(shape: &Shape) -> Vec<f64> {
    ix_rows(&shape.sheet, "Character").values().map(|row| row.get("ColorTrans").and_then(|cell| cell.num).unwrap_or(0.0)).collect()
}

/// The one shape that a box of `style` and the label `value` gives.
fn boxed(style: &str, value: &str) -> Arc<Shape> {
    only(&read_cells(&labelled("2", style, value, 0.0, 0.0, 120.0, 60.0)))
}

/// The one shape that a connector of `style` with the label `F` gives, its ends free.
fn connector(style: &str) -> Arc<Shape> {
    let cell = format!(
        "<mxCell id=\"2\" value=\"F\" style=\"{style}\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"100\" y=\"100\" as=\"sourcePoint\"/><mxPoint x=\"300\" y=\"100\" as=\"targetPoint\"/></mxGeometry></mxCell>"
    );
    only(&read_cells(&cell))
}

/// Holds the letters of `shape` to `trans`, `what` naming the case.
fn see_through(shape: &Shape, trans: f64, what: &str) {
    let rows = letters(shape);
    assert!(!rows.is_empty(), "{what}: a row of letters");
    for got in rows {
        close(got, trans, what);
    }
}

#[test]
fn opacity_does_not_thin_the_letters_of_a_box_or_a_lane() {
    for keys in BOXES {
        let shape = boxed(&format!("{keys}opacity=30;fillColor=#0050ef;strokeColor=#001dbc"), "A");
        see_through(&shape, 0.0, keys);
        close(S(&shape).n("FillForegndTrans"), 0.7, "the fill is thinned");
        close(S(&shape).n("LineColorTrans"), 0.7, "the line is thinned");
    }
}

#[test]
fn text_opacity_alone_thins_the_letters_of_a_box_or_a_lane() {
    for keys in BOXES {
        see_through(&boxed(&format!("{keys}textOpacity=30"), "C"), 0.7, keys);
        let both = boxed(&format!("{keys}opacity=30;textOpacity=50;fillColor=#0050ef"), "D");
        see_through(&both, 0.5, keys);
        close(S(&both).n("FillForegndTrans"), 0.7, "the fill is thinned by `opacity` alone");
    }
}

#[test]
fn opacity_does_not_thin_the_letters_of_a_connector() {
    for keys in ["html=1;", ""] {
        let shape = connector(&format!("{keys}opacity=30;strokeWidth=6"));
        see_through(&shape, 0.0, keys);
        close(S(&shape).n("LineColorTrans"), 0.7, "the line is thinned");
        see_through(&connector(&format!("{keys}textOpacity=30")), 0.7, keys);
        see_through(&connector(&format!("{keys}opacity=30;textOpacity=50")), 0.5, keys);
    }
}

/// A run that names its own colour is thinned by `textOpacity` alone, as the other letters are.
#[test]
fn opacity_does_not_thin_a_run_that_names_a_color() {
    let value = "&lt;font color=&quot;#ff0000&quot;&gt;red&lt;/font&gt; rest";
    let shape = boxed("html=1;opacity=30", value);
    assert_eq!(letters(&shape).len(), 2, "a row for each color");
    see_through(&shape, 0.0, "a run with a color of its own");
    see_through(&boxed("html=1;opacity=30;textOpacity=50", value), 0.5, "textOpacity");
}
