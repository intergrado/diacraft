//! Which labels keep their words whole: the shapes that get the row `User.DiaCraftWrap` 1, and that a drawing
//! holds it once however many of its shapes have it.

use std::sync::Arc;

use diacraft_doc::{Section, Shape};

use crate::model::mapping_vectors::shapes_model::{S, only, read_cells, top, vtx};

const ROW: &str = "DiaCraftWrap";

/// What the row of a shape says: `None` for a shape without it.
fn row(shape: &Shape) -> Option<String> {
    S(shape).user().get(ROW).cloned()
}

/// The row of a box of 60 by 60 px of the style `style`, labelled `label`.
fn of(style: &str, label: &str) -> Option<String> {
    let cell = vtx("a", "1", style, 10.0, 10.0, 60.0, 60.0).replacen("value=\"\"", &format!("value=\"{label}\""), 1);
    row(&only(&read_cells(&cell)))
}

fn section(shape: &Shape) -> Arc<Section> {
    shape.sheet.sections.iter().find(|s| s.name.as_str() == "User").cloned().expect("a User section")
}

#[test]
fn a_label_that_wraps_keeps_its_words_whole() {
    for style in ["whiteSpace=wrap;html=1;", "whiteSpace=wrap;", "whiteSpace=wrap;html=1;overflow=visible;", "swimlane;whiteSpace=wrap;html=1;"] {
        assert_eq!(of(style, "Data entry Applications").as_deref(), Some("1"), "{style}");
        // A person may type a label later.
        assert_eq!(of(style, "").as_deref(), Some("1"), "{style} with no label");
    }
}

#[test]
fn a_label_that_does_not_wrap_gets_no_row() {
    for style in ["html=1;", "", "whiteSpace=nowrap;html=1;"] {
        assert_eq!(of(style, "Data entry Applications"), None, "{style}");
    }
}

/// draw.io cuts what stands out of these, and DiaCraft clips no text: a word that stood out would show letters that draw.io hides.
#[test]
fn a_label_that_draw_io_cuts_at_its_box_gets_no_row() {
    for overflow in ["hidden", "fill", "width"] {
        assert_eq!(of(&format!("whiteSpace=wrap;html=1;overflow={overflow};"), "Applications"), None, "{overflow}");
    }
}

#[test]
fn the_text_block_is_as_it_was_for_a_label_that_fits() {
    let label = |style: &str| only(&read_cells(&vtx("a", "1", style, 10.0, 10.0, 60.0, 60.0)));
    let (whole, cut) = (label("whiteSpace=wrap;html=1;"), label("whiteSpace=wrap;html=1;overflow=hidden;"));
    for name in ["TxtWidth", "TxtHeight", "TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY", "LeftMargin", "RightMargin"] {
        assert_eq!((S(&whole).f(name), S(&whole).t(name)), (S(&cut).f(name), S(&cut).t(name)), "{name}");
    }
}

/// The connector `e` with a label cell of the style `style` and the width `width` px: the rows of the connector and of the shape its second label makes.
fn on_a_connector(style: &str, width: f64) -> Vec<Option<String>> {
    let label = |id: &str, x: f64| {
        format!(
            "<mxCell id=\"{id}\" value=\"Applications\" style=\"edgeLabel;{style}\" vertex=\"1\" connectable=\"0\" parent=\"e\"><mxGeometry x=\"{x}\" width=\"{width}\" height=\"20\" relative=\"1\" as=\"geometry\"/></mxCell>"
        )
    };
    let read = read_cells(&format!(
        "<mxCell id=\"e\" value=\"\" style=\"\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"100\" y=\"100\" as=\"sourcePoint\"/><mxPoint x=\"500\" y=\"100\" as=\"targetPoint\"/></mxGeometry></mxCell>{}{}",
        label("t", 0.0),
        label("u", 0.5)
    ));
    top(&read).iter().map(|shape| row(shape)).collect()
}

#[test]
fn a_connectors_label_keeps_its_words_whole_where_it_has_a_width_to_wrap_at() {
    assert_eq!(on_a_connector("whiteSpace=wrap;html=1;", 60.0), [Some("1".to_owned()), Some("1".to_owned())]);
    // As wide as its text, it breaks no word.
    assert_eq!(on_a_connector("whiteSpace=wrap;html=1;", 0.0), [None, None]);
    assert_eq!(on_a_connector("html=1;", 60.0), [None, None]);
}

#[test]
fn five_thousand_shapes_hold_the_row_once() {
    let cells: String = (0..5_000).map(|i| vtx(&format!("v{i}"), "1", "whiteSpace=wrap;html=1;", 10.0, 10.0, 60.0, 60.0)).collect();
    let shapes = top(&read_cells(&cells));
    assert_eq!(shapes.len(), 5_000);
    let first = section(&shapes[0]);
    assert!(shapes.iter().all(|shape| Arc::ptr_eq(&section(shape), &first)));
    // A stand-in has rows of its own beside it, and shares the row.
    let kept: String = (0..2).map(|i| vtx(&format!("v{i}"), "1", "shape=mxgraph.nothing.known;whiteSpace=wrap;", 10.0, 10.0, 60.0, 60.0)).collect();
    let shapes = top(&read_cells(&kept));
    let rows: Vec<_> = shapes.iter().map(|shape| section(shape).rows.iter().find(|r| r.name.as_deref() == Some(ROW)).cloned().unwrap()).collect();
    assert!(Arc::ptr_eq(&rows[0], &rows[1]));
    assert!(section(&shapes[0]).rows.len() > 1, "the stand-in's own rows");
}
