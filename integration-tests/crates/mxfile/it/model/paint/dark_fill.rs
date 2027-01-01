//! A stand-in whose fill is dark is drawn with its line and without its fill unless its words are light and inside its box; the fill colour stays in `FillForegnd`
//! with a `User` row for the save.

use crate::model::mapping_vectors::shapes_model::{S, only, read_cells, warning};

const SHAPE: &str = "mxgraph.signs.step";

/// A vertex of 100 by 60 px on the first layer with `style` and the label `value`.
fn labelled(style: &str, value: &str) -> String {
    format!(
        "<mxCell id=\"s\" value=\"{value}\" style=\"{style}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"0\" y=\"0\" width=\"100\" height=\"60\" as=\"geometry\"/></mxCell>"
    )
}

fn read(style: &str, value: &str) -> diacraft_mxfile::Read {
    read_cells(&labelled(style, value))
}

#[test]
fn a_dark_fill_of_a_stand_in_is_not_painted_and_its_colour_stays_for_the_save() {
    for (style, colour) in
        [("fillColor=#000000;", "#000000"), ("fillColor=#404040;", "#404040"), ("fillColor=black;", "#000000"), ("fillColor=strokeColor;", "#000000")]
    {
        let full = format!("shape={SHAPE};{style}");
        let read = read(&full, "");
        let shape = only(&read);
        let s = S(&shape);
        assert_eq!(s.o("FillPattern"), Some(0.0), "{full}: drawn without its fill");
        assert_eq!(s.t("FillForegnd").as_deref(), Some(colour), "{full}: the colour stays");
        assert_eq!(s.o("LinePattern"), Some(1.0), "{full}: it keeps its line");
        assert_eq!(s.user().get("drawio_dark_stand_in").map(String::as_str), Some("fill"), "{full}");
        assert_eq!(warning(&read, "drawio_shape_approximated").0, 1, "{full}");
    }
}

#[test]
fn a_stand_in_of_any_other_fill_and_a_shape_dia_craft_draws_do_not_change() {
    for style in [
        "shape=mxgraph.signs.step;fillColor=#505050;",
        "shape=mxgraph.signs.step;fillColor=#004100;",
        "shape=mxgraph.signs.step;fillColor=#000000;gradientColor=#ffffff;",
    ] {
        let read = read(style, "");
        let shape = only(&read);
        let s = S(&shape);
        assert_eq!(s.o("FillPattern"), Some(1.0), "{style}: its fill stays");
        assert_eq!(s.user().get("drawio_dark_stand_in"), None, "{style}");
    }
    for style in ["shape=ellipse;fillColor=#000000;", "fillColor=#000000;", "shape=mxgraph.flowchart.process;fillColor=#000000;"] {
        let read = read(style, "");
        let shape = only(&read);
        let s = S(&shape);
        assert_eq!(s.o("FillPattern"), Some(1.0), "{style}: not a stand-in");
        assert_eq!(s.user().get("drawio_dark_stand_in"), None, "{style}");
    }
}

#[test]
fn light_words_keep_the_fill_only_inside_the_box() {
    let inside = read("shape=mxgraph.signs.step;fillColor=#000000;fontColor=#ffffff;", "Words");
    let s = S(&only(&inside));
    assert_eq!(s.o("FillPattern"), Some(1.0), "light words inside keep the fill");
    assert_eq!(s.o("LinePattern"), Some(1.0));
    assert_eq!(s.user().get("drawio_dark_stand_in"), None);
    for more in ["verticalLabelPosition=bottom;", "labelPosition=left;", "verticalLabelPosition=top;"] {
        let style = format!("shape=mxgraph.signs.step;fillColor=#000000;fontColor=#ffffff;{more}");
        let read = read(&style, "Words");
        let shape = only(&read);
        let s = S(&shape);
        assert_eq!(s.o("FillPattern"), Some(0.0), "{style}: light words outside the box do not keep the fill");
        assert_eq!(s.user().get("drawio_dark_stand_in").map(String::as_str), Some("fill"), "{style}");
    }
}

#[test]
fn light_words_that_are_not_there_do_not_keep_the_fill_and_a_dark_gradient_is_dark() {
    for style in
        ["shape=mxgraph.signs.step;fillColor=#000000;fontColor=#ffffff;", "shape=mxgraph.signs.step;fillColor=#000000;gradientColor=#333333;"]
    {
        let read = read(style, "");
        let shape = only(&read);
        let s = S(&shape);
        assert_eq!(s.o("FillPattern"), Some(0.0), "{style}");
        assert_ne!(s.o("FillGradientEnabled"), Some(1.0), "{style}");
        assert_eq!(s.user().get("drawio_dark_stand_in").map(String::as_str), Some("fill"), "{style}");
    }
}

#[test]
fn a_dark_fill_with_no_line_gets_a_line_in_the_colour_of_the_fill() {
    let read = read("shape=mxgraph.signs.step;fillColor=#333333;strokeColor=none;", "");
    let shape = only(&read);
    let s = S(&shape);
    assert_eq!(s.o("FillPattern"), Some(0.0));
    assert_eq!(s.o("LinePattern"), Some(1.0), "a line is drawn so that something is seen");
    assert_eq!(s.t("LineColor").as_deref(), Some("#333333"));
    assert_eq!(s.user().get("drawio_dark_stand_in").map(String::as_str), Some("fill;line"));
}
