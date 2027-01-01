//! The outline that an end of a connector meets, and where on it (S-R63, vectors). The places are
//! draw.io's viewer's, in page px with y down.

use crate::model::edge_vectors::{begin, edge, end, glue_of, only_connector};
use crate::model::mapping_vectors::shapes_model::{read_cells, vtx};

/// How near an end is to draw.io's, in px.
const NEAR: f64 = 0.5;

#[rustfmt::skip]
const V39: &[Row] = &[
    ("", (320.0, 227.14), (320.0, 210.0), (320.0, 200.0)),
    ("perimeter=ellipsePerimeter", (317.12, 227.76), (299.69, 210.0), (302.43, 211.72)),
    ("perimeter=rhombusPerimeter", (305.41, 230.27), (275.0, 210.0), (290.0, 220.0)),
    ("perimeter=trianglePerimeter", (296.52, 232.17), (230.0, 210.0), (280.0, 226.67)),
    ("perimeter=hexagonPerimeter2", (311.69, 228.92), (297.5, 210.0), (260.0, 240.0)),
    ("perimeter=parallelogramPerimeter", (311.3, 229.01), (317.0, 210.0), (260.0, 240.0)),
    ("perimeter=trapezoidPerimeter", (305.1, 230.34), (299.0, 210.0), (260.0, 240.0)),
    ("perimeter=stepPerimeter", (313.16, 228.61), (302.0, 210.0), (260.0, 240.0)),
    ("perimeter=centerPerimeter", (260.0, 240.0), (260.0, 240.0), (260.0, 240.0)),
    ("perimeter=orthogonalPerimeter", (320.0, 210.0), (320.0, 210.0), (290.0, 200.0)),
    ("perimeter=none", (260.0, 240.0), (260.0, 240.0), (260.0, 240.0)),
    ("perimeter=madeUpPerimeter", (260.0, 240.0), (260.0, 240.0), (260.0, 240.0)),
    ("shape=ellipse", (320.0, 227.14), (320.0, 210.0), (320.0, 200.0)),
    ("shape=document", (320.0, 227.14), (320.0, 210.0), (320.0, 200.0)),
    ("shape=rhombus", (320.0, 227.14), (320.0, 210.0), (320.0, 200.0)),
    ("ellipse", (317.12, 227.76), (299.69, 210.0), (302.43, 211.72)),
    ("perimeter=parallelogramPerimeter;direction=south", (320.0, 227.14), (275.0, 210.0), (260.0, 240.0)),
    ("perimeter=trapezoidPerimeter;direction=north", (320.0, 227.14), (320.0, 210.0), (260.0, 240.0)),
    ("perimeter=trapezoidPerimeter;flipV=1", (311.3, 229.01), (317.0, 210.0), (260.0, 240.0)),
    ("perimeter=stepPerimeter;fixedSize=1;size=30", (311.69, 228.92), (297.5, 210.0), (260.0, 240.0)),
    ("perimeterSpacing=10", (330.0, 225.0), (330.0, 210.0), (330.0, 190.0)),
    ("rotation=30", (318.35, 227.5), (318.35, 227.5), (331.96, 235.36)),
    ("rotation=90", (300.0, 231.43), (300.0, 210.0), (300.0, 300.0)),
];

/// What V39 expects of a shape of one set of keys: on the line to the middle, in line, and fixed at (290, 220) with its perimeter on.
type Row = (&'static str, (f64, f64), (f64, f64), (f64, f64));

fn free(name: &str, at: (f64, f64)) -> String {
    format!("<mxPoint x=\"{}\" y=\"{}\" as=\"{name}\"/>", at.0, at.1)
}

fn near(got: (f64, f64), want: (f64, f64)) -> bool {
    (got.0 - want.0).abs() <= NEAR && (got.1 - want.1).abs() <= NEAR
}

/// The begin of a connector of `keys` from a shape of `shape`, 120 by 80 px at (200, 200), to the free point (400, 210).
fn begin_of(shape: &str, keys: &str) -> (f64, f64) {
    let cells = format!("{}{}", vtx("a", "1", shape, 200.0, 200.0, 120.0, 80.0), edge("e", keys, "a", "", &free("targetPoint", (400.0, 210.0))));
    begin(&only_connector(&read_cells(&cells)))
}

/// The rows of V39 where `column` of the connector keys is off.
fn off(keys: &str, column: fn(&Row) -> (f64, f64)) -> Vec<String> {
    V39.iter()
        .filter_map(|row| {
            let got = begin_of(row.0, keys);
            let want = column(row);
            (!near(got, want)).then(|| format!("{:?}: {got:?} is not {want:?}", row.0))
        })
        .collect()
}

#[test]
fn v39_an_end_on_the_line_to_the_middle_meets_the_outline_that_the_perimeter_names() {
    let failed = off("", |row| row.1);
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn v39_an_end_in_line_meets_the_outline_on_the_level_or_upright_line() {
    let failed = off("orthogonal=1;", |row| row.2);
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn v39_a_fixed_end_with_its_perimeter_on_is_moved_along_the_line_from_the_middle() {
    let failed = off("exitX=0.75;exitY=0.25;", |row| row.3);
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn v40_two_bars_of_messages_are_joined_level_with_the_middle_of_the_source() {
    let cells = format!(
        "{}{}{}",
        vtx("a", "1", "perimeter=orthogonalPerimeter", 100.0, 100.0, 10.0, 80.0),
        vtx("b", "1", "perimeter=orthogonalPerimeter", 300.0, 120.0, 10.0, 100.0),
        edge("e", "", "a", "b", "")
    );
    let read = read_cells(&cells);
    let c = only_connector(&read);
    assert!(near(begin(&c), (110.0, 140.0)) && near(end(&c), (300.0, 140.0)), "{:?} to {:?}", begin(&c), end(&c));
}

#[test]
fn v40_an_end_on_a_waypoint_shape_is_at_its_middle_with_any_edge_style() {
    for keys in ["", "edgeStyle=orthogonalEdgeStyle;"] {
        let cells = format!(
            "{}{}",
            vtx("a", "1", "shape=waypoint;perimeter=centerPerimeter", 300.0, 300.0, 20.0, 20.0),
            edge("e", keys, "", "a", &free("sourcePoint", (100.0, 100.0)))
        );
        let c = only_connector(&read_cells(&cells));
        assert!(near(end(&c), (310.0, 310.0)), "{keys}: {:?}", end(&c));
    }
}

#[test]
fn v40_the_perimeter_spacing_of_the_source_is_added_to_its_box() {
    let cells = format!(
        "{}{}",
        vtx("a", "1", "", 200.0, 200.0, 120.0, 80.0),
        edge("e", "sourcePerimeterSpacing=6;", "a", "", &free("targetPoint", (400.0, 240.0)))
    );
    let c = only_connector(&read_cells(&cells));
    assert!(near(begin(&c), (326.0, 240.0)), "{:?}", begin(&c));
}

/// The glue of V157: a floating end is glued to the whole shape, and a fixed end that goes to the middle of its shape to a row at its middle.
#[test]
fn v157_a_floating_end_is_glued_to_the_whole_shape_and_a_fixed_end_at_the_middle_to_a_row_there() {
    let read = |keys: &str| {
        let cells = format!(
            "{}{}",
            vtx("a", "1", "perimeter=hexagonPerimeter2", 200.0, 200.0, 120.0, 80.0),
            edge("e", keys, "a", "", &free("targetPoint", (400.0, 210.0)))
        );
        read_cells(&cells)
    };
    let floating = read("");
    let c = only_connector(&floating);
    assert_eq!(glue_of(&floating, c.id).iter().find(|g| g.0 == "BeginX").map(|g| g.4), Some(3));
    let fixed = read("exitX=0.75;exitY=0.25;");
    let c = only_connector(&fixed);
    let glue = glue_of(&fixed, c.id);
    let row = glue.iter().find(|g| g.0 == "BeginX").expect("glued").4;
    assert!(row >= 100, "point glue: {row}");
}
