//! The anchor and the rounded rectangle of draw.io's form mock-ups: the anchor draws no outline and keeps its name, the rounded rectangle is a box
//! whose `Rounding` is `rSize` px and keeps that key; each is counted as drawn and not as a stand-in.

use diacraft_doc::Shape;

use crate::model::mapping_vectors::shapes_model::{S, only, read_cells, vtx, warning};

const ANCHOR: &str = "mxgraph.mockup.forms.anchor";
const RRECT: &str = "mxgraph.mockup.forms.rrect";

/// The cell of style `style` with the label `EH`, `w` by `h` px.
fn labelled(style: &str, w: f64, h: f64) -> String {
    vtx("2", "1", style, 100.0, 100.0, w, h).replacen("value=\"\"", "value=\"EH\"", 1)
}

fn shape_of(style: &str, w: f64, h: f64) -> (diacraft_mxfile::Read, std::sync::Arc<Shape>) {
    let read = read_cells(&labelled(style, w, h));
    let shape = only(&read);
    (read, shape)
}

#[test]
fn the_anchor_draws_its_label_alone_and_keeps_its_name() {
    for style in [
        "strokeColor=none;shape=mxgraph.mockup.forms.anchor;align=left;html=1;",
        "shape=mxgraph.mockup.forms.anchor;html=1;",
        "fillColor=#66bbff;strokeColor=#ff0000;shape=mxgraph.mockup.forms.anchor;html=1;",
    ] {
        let (read, shape) = shape_of(style, 100.0, 30.0);
        let s = S(&shape);
        assert!(s.geo().is_empty(), "{style}: no Geometry section");
        assert_eq!(s.user().get("drawio_shape").map(String::as_str), Some(ANCHOR), "{style}");
        assert_eq!(s.user().get("drawio_library_values"), None, "{style}: keeps no value");
        assert_eq!(warning(&read, "drawio_shape_approximated"), (0, Vec::new()), "{style}");
        let (count, mut cases) = warning(&read, "drawio_library_shape_drawn");
        cases.sort();
        assert_eq!((count, cases), (1, vec![format!("{ANCHOR} 1")]), "{style}");
    }
}

#[test]
fn the_rrect_is_a_box_rounded_by_r_size_and_keeps_it() {
    for (style, (w, h), radius, values, fill, line) in [
        (
            "shape=mxgraph.mockup.forms.rrect;rSize=5;strokeColor=none;fillColor=#66bbff;html=1;",
            (100.0, 30.0),
            0.05,
            Some("rSize=5"),
            Some("#66BBFF"),
            false,
        ),
        ("shape=mxgraph.mockup.forms.rrect;rSize=0;html=1;", (100.0, 30.0), 0.0, Some("rSize=0"), None, true),
        ("shape=mxgraph.mockup.forms.rrect;html=1;", (100.0, 30.0), 0.1, None, None, true),
        ("shape=mxgraph.mockup.forms.rrect;rSize=40;html=1;", (100.0, 60.0), 0.4, Some("rSize=40"), None, true),
    ] {
        let (read, shape) = shape_of(style, w, h);
        let s = S(&shape);
        let g = s.geo();
        assert_eq!(g.len(), 1, "{style}");
        assert_eq!(g[0].kinds(), ["MoveTo", "LineTo", "LineTo", "LineTo", "LineTo"], "{style}: the box");
        crate::model::mapping_vectors::shapes_model::same_points(&g[0].draw(), &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)], style);
        assert_eq!((s.o("Rounding"), s.f("Rounding"), s.u("Rounding").as_deref()), (Some(radius), None, Some("IN")), "{style}");
        assert_eq!(s.user().get("drawio_shape").map(String::as_str), Some(RRECT), "{style}");
        assert_eq!(s.user().get("drawio_library_values").map(String::as_str), values, "{style}");
        if let Some(colour) = fill {
            assert_eq!((s.o("FillPattern"), s.t("FillForegnd")), (Some(1.0), Some(colour.to_owned())), "{style}");
        }
        if line {
            assert_eq!((s.o("LinePattern"), s.t("LineColor")), (Some(1.0), Some("#000000".to_owned())), "{style}");
        } else {
            assert_eq!(s.o("LinePattern"), Some(0.0), "{style}: no line");
        }
        assert_eq!(warning(&read, "drawio_shape_approximated"), (0, Vec::new()), "{style}");
        let (count, mut cases) = warning(&read, "drawio_library_shape_drawn");
        cases.sort();
        assert_eq!((count, cases), (1, vec![format!("{RRECT} 1")]), "{style}");
    }
}
