//! The margins of labels aligned to the top and of labels whose overflow hides their spacing.

use diacraft_doc::Shape;

use crate::model::edge_vectors::{edge, free, label_cell, only_connector};
use crate::model::mapping_vectors::shapes_model::{S, only, read_cells, read_xml, top, vtx};
use crate::model::text_vectors::{labelled, text};

const LABEL_MARGINS: [[f64; 4]; 29] = [
    [2.0, 2.0, 7.0, 2.0],
    [2.0, 2.0, 7.0, 2.0],
    [2.0, 2.0, 7.0, 2.0],
    [0.0, 0.0, 5.0, 0.0],
    [10.0, 10.0, 15.0, 10.0],
    [2.0, 2.0, 15.0, 5.0],
    [2.0, 2.0, 7.0, 2.0],
    [2.0, 2.0, 7.0, 2.0],
    [2.0, 2.0, 2.0, 2.0],
    [2.0, 2.0, 2.0, 2.0],
    [2.0, 2.0, 2.0, 2.0],
    [0.0, 0.0, 0.0, 0.0],
    [10.0, 10.0, 10.0, 10.0],
    [2.0, 2.0, 10.0, 5.0],
    [2.0, 2.0, 2.0, 2.0],
    [2.0, 2.0, 2.0, 2.0],
    [2.0, 2.0, 2.0, 2.0],
    [2.0, 2.0, 2.0, 2.0],
    [2.0, 2.0, 2.0, 2.0],
    [0.0, 0.0, 0.0, 0.0],
    [10.0, 10.0, 10.0, 10.0],
    [2.0, 2.0, 10.0, 5.0],
    [2.0, 2.0, 2.0, 2.0],
    [2.0, 2.0, 2.0, 2.0],
    [2.0, 2.0, 7.0, 2.0],
    [2.0, 2.0, 2.0, 2.0],
    [2.0, 2.0, 7.0, 2.0],
    [2.0, 2.0, 2.0, 2.0],
    [2.0, 2.0, 7.0, 2.0],
];

const SEVEN_MARGINS: [[f64; 4]; 22] = [
    [2.0, 2.0, 7.0, 2.0],
    [2.0, 2.0, 7.0, 2.0],
    [2.0, 2.0, 7.0, 2.0],
    [2.0, 2.0, 7.0, 2.0],
    [2.0, 2.0, 7.0, 2.0],
    [2.0, 2.0, 7.0, 2.0],
    [2.0, 2.0, 7.0, 2.0],
    [2.0, 2.0, 7.0, 2.0],
    [0.0, 0.0, 0.0, 0.0],
    [0.0, 0.0, 0.0, 0.0],
    [2.0, 2.0, 7.0, 2.0],
    [0.0, 0.0, 0.0, 0.0],
    [2.0, 2.0, 7.0, 2.0],
    [2.0, 2.0, -13.0, 2.0],
    [2.0, 2.0, 3.0, 2.0],
    [2.0, 2.0, 2.0, 2.0],
    [2.0, 2.0, 7.0, 2.0],
    [2.0, 2.0, 2.0, 2.0],
    [2.0, 2.0, 2.0, 2.0],
    [2.0, 2.0, 7.0, 2.0],
    [2.0, 2.0, 2.0, 2.0],
    [2.0, 2.0, 2.0, 2.0],
];

/// The left, right, top and bottom margins of `shape`, in px.
fn margins(shape: &Shape) -> [f64; 4] {
    let s = S(shape);
    ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"].map(|name| (s.n(name) * 10_000.0).round() / 100.0)
}

/// The margins of a 100 by 120 px box with `style` and the label "EH".
fn box_margins(style: &str) -> [f64; 4] {
    let read = read_cells(&labelled("b", style, "EH", 20.0, 20.0, 100.0, 120.0));
    margins(&only(&read))
}

#[test]
fn top_aligned_labels_add_five_px_of_margin() {
    let cases: [(&str, [f64; 4]); 27] = [
        ("rounded=0;whiteSpace=wrap;html=1;verticalAlign=top;fontSize=12;", [2.0, 2.0, 7.0, 2.0]),
        ("rounded=0;whiteSpace=wrap;html=1;verticalAlign=top;fontSize=24;", [2.0, 2.0, 7.0, 2.0]),
        ("rounded=0;whiteSpace=wrap;html=1;verticalAlign=top;fontSize=40;", [2.0, 2.0, 7.0, 2.0]),
        ("rounded=0;whiteSpace=wrap;html=1;verticalAlign=top;spacing=0;", [0.0, 0.0, 5.0, 0.0]),
        ("rounded=0;whiteSpace=wrap;html=1;verticalAlign=top;spacing=10;", [10.0, 10.0, 15.0, 10.0]),
        ("rounded=0;whiteSpace=wrap;html=1;verticalAlign=top;spacingTop=8;spacingBottom=3;", [2.0, 2.0, 15.0, 5.0]),
        ("rounded=0;whiteSpace=wrap;html=1;verticalAlign=top;spacingTop=-20;", [2.0, 2.0, -13.0, 2.0]),
        ("rounded=0;whiteSpace=wrap;html=1;verticalAlign=top;spacingTop=-4;", [2.0, 2.0, 3.0, 2.0]),
        ("rounded=0;whiteSpace=wrap;verticalAlign=top;", [2.0, 2.0, 7.0, 2.0]),
        ("rounded=0;html=1;verticalAlign=top;", [2.0, 2.0, 7.0, 2.0]),
        ("rounded=0;whiteSpace=wrap;html=1;verticalAlign=middle;fontSize=24;", [2.0, 2.0, 2.0, 2.0]),
        ("rounded=0;whiteSpace=wrap;html=1;verticalAlign=bottom;spacing=10;", [10.0, 10.0, 10.0, 10.0]),
        ("rounded=0;whiteSpace=wrap;html=1;verticalLabelPosition=bottom;verticalAlign=top;", [2.0, 2.0, 7.0, 2.0]),
        ("rounded=0;whiteSpace=wrap;html=1;verticalLabelPosition=top;verticalAlign=bottom;", [2.0, 2.0, 2.0, 2.0]),
        ("text;html=1;verticalAlign=top;whiteSpace=wrap;strokeColor=#000000;", [2.0, 2.0, 7.0, 2.0]),
        ("text;html=1;verticalAlign=top;whiteSpace=nowrap;", [2.0, 2.0, 7.0, 2.0]),
        ("text;verticalAlign=top;", [2.0, 2.0, 7.0, 2.0]),
        ("swimlane;html=1;whiteSpace=wrap;startSize=40;", [2.0, 2.0, 2.0, 2.0]),
        ("swimlane;html=1;whiteSpace=wrap;startSize=40;verticalAlign=top;", [2.0, 2.0, 7.0, 2.0]),
        ("html=1;whiteSpace=wrap;verticalAlign=top;labelPosition=right;align=left;", [2.0, 2.0, 7.0, 2.0]),
        ("html=1;whiteSpace=wrap;verticalAlign=top;labelPosition=left;align=right;", [2.0, 2.0, 7.0, 2.0]),
        ("html=1;whiteSpace=wrap;verticalAlign=top;horizontal=0;", [2.0, 2.0, 7.0, 2.0]),
        ("swimlane;html=1;whiteSpace=wrap;horizontal=0;startSize=40;verticalAlign=top;", [2.0, 2.0, 7.0, 2.0]),
        ("html=1;whiteSpace=wrap;verticalAlign=top;overflow=hidden;", [2.0, 2.0, 7.0, 2.0]),
        ("shape=callout;html=1;whiteSpace=wrap;verticalAlign=top;perimeter=calloutPerimeter;size=30;", [2.0, 2.0, 7.0, 2.0]),
        ("html=1;whiteSpace=wrap;verticalAlign=top;spacingTop=8;spacingBottom=3;spacingLeft=4;spacingRight=5;", [6.0, 7.0, 15.0, 5.0]),
        ("rounded=0;html=1;verticalAlign=top;spacing=0;spacingTop=-2;", [0.0, 0.0, 3.0, 0.0]),
    ];
    for (style, want) in cases {
        assert_eq!(box_margins(style), want, "{style}");
    }
}

#[test]
fn overflow_fill_and_width_leave_no_margins() {
    for style in [
        "html=1;whiteSpace=wrap;verticalAlign=top;overflow=fill;",
        "html=1;whiteSpace=wrap;verticalAlign=top;overflow=width;",
        "html=1;whiteSpace=wrap;verticalAlign=middle;overflow=fill;",
        "html=1;whiteSpace=wrap;verticalAlign=bottom;overflow=width;",
        "whiteSpace=wrap;verticalAlign=top;overflow=fill;",
        "html=1;verticalAlign=top;overflow=fill;spacing=10;spacingTop=8;spacingBottom=3;spacingLeft=4;spacingRight=5;",
    ] {
        assert_eq!(box_margins(style), [0.0; 4], "{style}");
    }
}

#[test]
fn edge_label_cells_take_the_top_align_of_their_named_style() {
    let inside = free((100.0, 100.0), (400.0, 100.0));
    let cells = format!(
        "{}{}",
        edge("e", "edgeStyle=none;html=1;endArrow=none;", "", "", &inside),
        label_cell("l", "e", "Tied", 0.5, 10.0).replace("style=\"text;\"", "style=\"edgeLabel;html=1;align=center;resizable=0;points=[];\""),
    );
    let read = read_cells(&cells);
    let shape = only_connector(&read);
    assert_eq!(text(&shape), "Tied");
    assert_eq!(margins(&shape), [2.0, 2.0, 7.0, 2.0], "a label cell with edgeLabel and no verticalAlign of its own");
}

#[test]
fn edge_labels_on_connectors_add_five_px_at_the_top() {
    let cells = [
        vtx("a", "1", "", 100.0, 100.0, 40.0, 40.0),
        "<mxCell id=\"e\" value=\"EH\" style=\"edgeStyle=none;html=1;endArrow=none;verticalAlign=top;\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"100\" y=\"400\" as=\"sourcePoint\"/><mxPoint x=\"200\" y=\"400\" as=\"targetPoint\"/></mxGeometry></mxCell>".to_owned(),
        "<mxCell id=\"f\" value=\"EH\" style=\"edgeStyle=none;html=1;endArrow=none;verticalAlign=top;spacing=0;spacingTop=-4;\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"100\" y=\"500\" as=\"sourcePoint\"/><mxPoint x=\"200\" y=\"500\" as=\"targetPoint\"/></mxGeometry></mxCell>".to_owned(),
    ]
    .concat();
    let read = read_cells(&cells);
    let edges: Vec<_> = top(&read).into_iter().filter(|s| s.sheet.cells.contains_key("BeginX")).collect();
    assert_eq!(edges.len(), 2);
    assert_eq!(margins(&edges[0]), [2.0, 2.0, 7.0, 2.0], "a connector's own label");
    assert_eq!(margins(&edges[1]), [0.0, 0.0, 1.0, 0.0], "a connector's own label with negative spacingTop");
}

#[test]
fn library_icon_label_below_adds_five_px_at_the_top() {
    let style = "shape=mxgraph.aws4.resourceIcon;resIcon=mxgraph.aws4.lambda;fillColor=#ED7100;strokeColor=#ffffff;verticalLabelPosition=bottom;verticalAlign=top;aspect=fixed;html=1;";
    let read = read_cells(&labelled("i", style, "Resize", 20.0, 20.0, 78.0, 78.0));
    let shape = only(&read);
    assert_eq!(margins(&shape), [2.0, 2.0, 7.0, 2.0]);
    assert_eq!(S(&shape).f("TxtPinY").as_deref(), Some("-Height*0.5"), "the label is below the icon");
}

#[test]
fn the_boxes_of_the_labels_drawing_have_the_margins_of_the_rule() {
    let read = read_xml(include_str!("top_labels.drawio"));
    let shapes = top(&read);
    assert_eq!(shapes.len(), LABEL_MARGINS.len());
    for (ix, (shape, want)) in shapes.iter().zip(LABEL_MARGINS).enumerate() {
        assert_eq!(text(shape), "EH", "box s{ix}");
        assert_eq!(margins(shape), want, "box s{ix}");
    }
}

#[test]
fn the_boxes_of_the_seven_cases_drawing_have_the_margins_of_the_rule() {
    let read = read_xml(include_str!("top_seven_cases.drawio"));
    let labelled: Vec<_> = top(&read).into_iter().filter(|shape| !text(shape).is_empty()).collect();
    assert_eq!(labelled.len(), SEVEN_MARGINS.len());
    for (ix, (shape, want)) in labelled.iter().zip(SEVEN_MARGINS).enumerate() {
        assert_eq!(text(shape), "EH", "labelled shape {ix}");
        assert_eq!(margins(shape), want, "labelled shape {ix}");
    }
}
