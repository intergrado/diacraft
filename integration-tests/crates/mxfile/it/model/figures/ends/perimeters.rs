//! The outline an end meets on the shapes draw.io draws itself: the one that the style's `perimeter` names. Places are page px, y down.

use crate::model::edge_vectors::{begin, edge, only_connector};
use crate::model::mapping_vectors::shapes_model::{read_cells, vtx};

/// The begin of a straight connector from a shape of `style`, 120 by 80 px at `at`, to a free end.
fn begin_on(style: &str, at: (f64, f64), free: (f64, f64)) -> (f64, f64) {
    let to = format!("<mxPoint x=\"{}\" y=\"{}\" as=\"targetPoint\"/>", free.0, free.1);
    begin(&only_connector(&read_cells(&format!("{}{}", vtx("a", "1", style, at.0, at.1, 120.0, 80.0), edge("e", "", "a", "", &to)))))
}

#[test]
fn v113_an_end_meets_the_outline_that_the_perimeter_names() {
    let callout = "shape=callout;perimeter=calloutPerimeter";
    for (style, at, free, want) in [
        (callout.to_owned(), (200.0, 200.0), (500.0, 225.0), (320.0, 225.0)),
        (callout.to_owned(), (200.0, 200.0), (500.0, 400.0), (294.29, 250.0)),
        (format!("{callout};flipV=1"), (200.0, 200.0), (500.0, 255.0), (320.0, 255.0)),
        (format!("{callout};direction=north"), (200.0, 200.0), (500.0, 240.0), (290.0, 240.0)),
        ("shape=callout".to_owned(), (200.0, 200.0), (500.0, 400.0), (320.0, 280.0)),
        ("ellipse;shape=cloud;perimeter=cloudPerimeter".to_owned(), (0.0, 0.0), (300.0, 40.0), (105.0, 40.0)),
        ("ellipse;shape=cloud".to_owned(), (0.0, 0.0), (300.0, -120.0), (102.43, 11.72)),
        ("shape=folder;tabPosition=left".to_owned(), (0.0, 0.0), (300.0, -120.0), (120.0, 0.0)),
        ("shape=singleArrow".to_owned(), (0.0, 0.0), (60.0, -100.0), (60.0, 0.0)),
    ] {
        // A page whose free end lies above it begins higher: the ends are measured from the shape.
        let got = begin_on(&style, (at.0 + 400.0, at.1 + 400.0), (free.0 + 400.0, free.1 + 400.0));
        let got = (got.0 - 400.0, got.1 - 400.0);
        assert!((got.0 - want.0).abs() <= 0.5 && (got.1 - want.1).abs() <= 0.5, "{style}: {got:?} is not {want:?}");
    }
}

/// A right-angle end meets the body of a callout too: level with it where the bend is, and on the line of the tail where the bend is level with the tail (S-R63).
#[test]
fn a_right_angle_end_on_a_callout_lies_on_its_body() {
    let from = |style: &str, waypoint: (f64, f64)| {
        let inside = format!(
            "<Array as=\"points\"><mxPoint x=\"{}\" y=\"{}\"/></Array><mxPoint x=\"700\" y=\"600\" as=\"targetPoint\"/>",
            waypoint.0, waypoint.1
        );
        let cells = format!("{}{}", vtx("a", "1", style, 200.0, 200.0, 120.0, 80.0), edge("e", "edgeStyle=orthogonalEdgeStyle;", "a", "", &inside));
        begin(&only_connector(&read_cells(&cells)))
    };
    let callout = "shape=callout;perimeter=calloutPerimeter";
    for (style, waypoint, want) in [
        (callout, (500.0, 230.0), (320.0, 230.0)),
        (callout, (500.0, 270.0), (266.67, 270.0)),
        (callout, (240.0, 500.0), (240.0, 250.0)),
        ("shape=callout", (500.0, 270.0), (320.0, 270.0)),
    ] {
        let got = from(style, waypoint);
        assert!((got.0 - want.0).abs() <= 0.5 && (got.1 - want.1).abs() <= 0.5, "{style} toward {waypoint:?}: {got:?} is not {want:?}");
    }
}
