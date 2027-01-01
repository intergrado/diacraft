//! A pen's stroke, `shape=stencil(…)` with `lineShape=1`, is filled with its `strokeColor`, whatever `fillColor` says; `strokeColor=none` leaves nothing, and on
//! another shape the key does nothing. The vector `pen.drawio` is a drawing of our own, read by hand in draw.io's viewer.

use std::sync::Arc;

use diacraft_doc::Shape;

use crate::model::mapping_vectors::shapes_model::{S, close, read_cells, read_xml, top, vtx, warning};
use crate::model::text_vectors::text;

/// The shapes of the vector, each with the label that names it.
fn shapes() -> Vec<Arc<Shape>> {
    top(&read_xml(include_str!("pen.drawio")))
}

fn labelled_shape<'a>(shapes: &'a [Arc<Shape>], label: &str) -> &'a Shape {
    shapes.iter().find(|shape| text(shape) == label).unwrap_or_else(|| panic!("no shape labelled {label}"))
}

/// The fill colour, the line colour and the two patterns of the shape labelled `label`.
fn paint(shapes: &[Arc<Shape>], label: &str) -> (Option<String>, Option<String>, Option<f64>, Option<f64>) {
    let s = S(labelled_shape(shapes, label));
    (s.t("FillForegnd"), s.t("LineColor"), s.o("FillPattern"), s.o("LinePattern"))
}

#[test]
fn a_pen_is_filled_with_its_line_color_whatever_its_fill_color_says() {
    let shapes = shapes();
    let solid = |colour: &str| (Some(colour.to_owned()), Some(colour.to_owned()), Some(1.0), Some(1.0));
    assert_eq!(paint(&shapes, "lineShape"), solid("#000000"));
    for label in ["red line", "red, green fill", "red, no fill"] {
        assert_eq!(paint(&shapes, label), solid("#FF0000"), "{label}");
    }
    assert_eq!(paint(&shapes, "blue 6 px, 50"), solid("#0000FF"));
    let blue = labelled_shape(&shapes, "blue 6 px, 50");
    close(S(blue).n("FillForegndTrans"), 0.5, "`opacity` thins the fill");
    close(S(blue).n("LineColorTrans"), 0.5, "and the line");
}

#[test]
fn a_pen_with_no_line_color_draws_nothing() {
    let shapes = shapes();
    assert_eq!(paint(&shapes, "no line, green"), (None, None, Some(0.0), Some(0.0)));
}

#[test]
fn the_key_does_nothing_on_another_shape_or_without_it() {
    let shapes = shapes();
    assert_eq!(paint(&shapes, "plain"), (Some("#FFFFFF".to_owned()), Some("#000000".to_owned()), Some(1.0), Some(1.0)));
    assert_eq!(paint(&shapes, "rect"), (Some("#00FF00".to_owned()), Some("#FF0000".to_owned()), Some(1.0), Some(1.0)));
}

/// A stencil reads the key; a box that code draws does not, and there it is named as a key that was not read.
#[test]
fn the_key_is_read_on_a_stencil_and_named_as_not_read_elsewhere() {
    let read = read_xml(include_str!("pen.drawio"));
    let (_, cases) = warning(&read, "drawio_style_keys_ignored");
    assert_eq!(
        cases.iter().filter(|case| case.starts_with("lineShape")).collect::<Vec<_>>(),
        ["lineShape 1"],
        "the plain rectangle alone: {cases:?}"
    );
}

/// A stencil of draw.io's flowchart library is a stencil too: its fill is that of the line, by `fillOpacity`, with no gradient, and `strokeColor=none` leaves none.
#[test]
fn the_pen_counts_on_a_stencil_of_the_flowchart_library() {
    let drawn = |keys: &str| {
        let cells = vtx("d", "1", &format!("shape=mxgraph.flowchart.decision;{keys}"), 100.0, 100.0, 80.0, 60.0);
        top(&read_cells(&cells))[0].clone()
    };
    let red = drawn("lineShape=1;fillColor=#00FF00;gradientColor=#0000FF;strokeColor=#FF0000;fillOpacity=40;strokeOpacity=20;");
    let red = S(&red);
    assert_eq!((red.t("FillForegnd"), red.o("FillPattern")), (Some("#FF0000".to_owned()), Some(1.0)));
    close(red.n("FillForegndTrans"), 0.6, "`fillOpacity`, and no part of `strokeOpacity`");
    let none = drawn("lineShape=1;fillColor=#00FF00;strokeColor=none;");
    assert_eq!(S(&none).o("FillPattern"), Some(0.0), "no line color");
    let plain = drawn("fillColor=#00FF00;strokeColor=#FF0000;");
    assert_eq!(S(&plain).t("FillForegnd"), Some("#00FF00".to_owned()), "without the key");
}
