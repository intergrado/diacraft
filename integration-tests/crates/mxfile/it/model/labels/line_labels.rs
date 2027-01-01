//! What stands behind the label of a connector whose style says nothing of it (S-R7).

use crate::model::mapping_vectors::shapes_model::{S, only, read_cells};

#[test]
fn the_label_of_a_connector_with_the_default_background_hides_the_line_under_it() {
    let read = read_cells(
        "<mxCell id=\"e\" value=\"Yes\" style=\"\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"100\" y=\"100\" as=\"sourcePoint\"/><mxPoint x=\"500\" y=\"100\" as=\"targetPoint\"/></mxGeometry></mxCell>",
    );
    assert_eq!(S(&only(&read)).t("TextBkgnd").as_deref(), Some("#FFFFFF"), "labelBackgroundColor=default is white");
}

#[test]
fn the_label_of_a_connector_whose_background_is_none_says_so() {
    for keys in ["labelBackgroundColor=none;", "edgeStyle=orthogonalEdgeStyle;labelBackgroundColor=none;"] {
        let read = read_cells(&format!(
            "<mxCell id=\"e\" value=\"Yes\" style=\"{keys}\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"100\" y=\"100\" as=\"sourcePoint\"/><mxPoint x=\"500\" y=\"100\" as=\"targetPoint\"/></mxGeometry></mxCell>"
        ));
        assert_eq!(S(&only(&read)).t("TextBkgnd").as_deref(), Some("0"), "{keys}: with no cell, the next route gives white");
    }
}

#[test]
fn a_connector_with_no_label_has_the_ground_its_style_says() {
    for (keys, ground) in [("", "#FFFFFF"), ("labelBackgroundColor=#FFE6CC;", "#FFE6CC"), ("labelBackgroundColor=none;", "0")] {
        let read = read_cells(&format!(
            "<mxCell id=\"e\" style=\"{keys}\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"100\" y=\"100\" as=\"sourcePoint\"/><mxPoint x=\"500\" y=\"100\" as=\"targetPoint\"/></mxGeometry></mxCell>"
        ));
        assert_eq!(S(&only(&read)).t("TextBkgnd").as_deref(), Some(ground), "{keys}");
    }
}

#[test]
fn a_labelled_connector_keeps_the_ground_its_style_says() {
    for (keys, ground) in [("", "#FFFFFF"), ("labelBackgroundColor=#FFE6CC;", "#FFE6CC"), ("labelBackgroundColor=none;", "0")] {
        let read = read_cells(&format!(
            "<mxCell id=\"e\" value=\"Yes\" style=\"{keys}\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"100\" y=\"100\" as=\"sourcePoint\"/><mxPoint x=\"500\" y=\"100\" as=\"targetPoint\"/></mxGeometry></mxCell>"
        ));
        assert_eq!(S(&only(&read)).t("TextBkgnd").as_deref(), Some(ground), "{keys}");
    }
}
