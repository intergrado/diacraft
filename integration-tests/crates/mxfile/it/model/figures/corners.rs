//! The round corners of the shapes draw.io draws itself: a `Rounding` for the arrows and the bracket, rows for the folder, the callout and the
//! lifeline, and none for the others.

use crate::model::mapping_vectors::shapes_model::{S, only, read_cells, vtx};

/// The `Rounding` of a shape of `style`, and how many of its rows are arcs.
fn corners(style: &str) -> (Option<f64>, usize) {
    let shape = only(&read_cells(&vtx("a", "1", style, 0.0, 0.0, 100.0, 60.0)));
    let s = S(&shape);
    let arcs = s.geo().iter().flat_map(|g| g.kinds()).filter(|kind| kind == "EllipticalArcTo").count();
    (s.o("Rounding"), arcs)
}

#[test]
fn v131_only_the_arrows_and_the_bracket_have_a_rounding() {
    for name in ["singleArrow", "doubleArrow", "curlyBracket"] {
        assert_eq!(corners(&format!("shape={name};rounded=1")), (Some(0.1), 0), "{name}");
        assert_eq!(corners(&format!("shape={name};rounded=1;arcSize=30")), (Some(0.15), 0), "{name}");
    }
    for (name, arcs) in [("cloud", 0), ("module", 0), ("cube", 0), ("umlFrame", 0), ("folder", 4), ("callout", 4), ("umlLifeline", 4)] {
        assert_eq!(corners(&format!("shape={name};rounded=1")), (None, arcs), "{name}");
        assert_eq!(corners(&format!("shape={name}")), (None, 0), "{name}: not rounded unless it says so");
    }
    assert_eq!(corners("shape=umlLifeline;rounded=1;lifelineMirror=1"), (None, 8), "each head has its own");
}

#[test]
fn v131_a_radius_of_nothing_gives_no_arc_row() {
    for style in ["shape=folder", "shape=callout", "shape=umlLifeline", "shape=umlLifeline;absoluteArcSize=1", "shape=folder;absoluteArcSize=1"] {
        assert_eq!(corners(&format!("{style};rounded=1;arcSize=0")), (None, 0), "{style}");
    }
}
