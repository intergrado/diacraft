//! What the shapes of `own_shapes` keep for a save, where draw.io lays their labels out, and where an end meets them.

use std::sync::Arc;

use diacraft_doc::Section;
use diacraft_mxfile::library::Figure;

use super::label_parts::{covers, first, labelled};
use super::own_shapes::{FIRST, PAINT, REST, lines};
use crate::model::edge_vectors::{begin, edge, only_connector};
use crate::model::mapping_vectors::shapes_model::{S, only, read_cells, vtx, warning};

/// Where draw.io lays the label out, `[left, top, right, bottom]` in px from the box's top left, in a box of 90 by 60 px: the style keys and the box.
const LABELS: [(&str, [f64; 4]); 14] = [
    ("shape=datastore;", [0.0, 20.0, 90.0, 60.0]),
    ("shape=umlBoundary;", [15.0, 0.0, 90.0, 60.0]),
    ("shape=umlControl;", [0.0, 7.5, 90.0, 60.0]),
    ("shape=note2;size=20;boundedLbl=1;", [0.0, 20.0, 90.0, 40.0]),
    ("shape=note2;boundedLbl=1;", [0.0, 15.0, 90.0, 45.0]),
    ("shape=note2;size=20;", [0.0, 0.0, 90.0, 60.0]),
    ("shape=manualInput;size=20;boundedLbl=1;", [0.0, 20.0, 90.0, 60.0]),
    ("shape=manualInput;size=20;", [0.0, 0.0, 90.0, 60.0]),
    ("shape=tape;boundedLbl=1;", [0.0, 24.0, 90.0, 36.0]),
    ("shape=ext;double=1;margin=4;", [6.0, 6.0, 84.0, 54.0]),
    ("shape=umlState;umlStateConnection=connPointRefEntry;boundedLbl=1;", [10.0, 0.0, 90.0, 60.0]),
    ("shape=process2;", [9.0, 0.0, 81.0, 60.0]),
    ("shape=umlEntity;", [0.0, 0.0, 90.0, 60.0]),
    ("shape=component;", [0.0, 0.0, 90.0, 60.0]),
];

/// The values that a save writes beside the name, by the keys of the style: what the open keeps of each.
const KEPT: [(&str, Option<&str>); 39] = [
    ("shape=actor;", None),
    ("shape=datastore;strokeWidth=1;", None),
    ("shape=ext;double=1;strokeWidth=1.0;", Some("double=1")),
    ("shape=component;jettyWidth=20;jettyHeight=8;", Some("jettyWidth=20;jettyHeight=8")),
    ("shape=datastore;strokeWidth=3;", Some("strokeWidth=3")),
    ("shape=offPageConnector;size=0.6;", Some("size=0.6")),
    ("shape=note2;size=22;boundedLbl=1;", Some("size=22;boundedLbl=1")),
    ("shape=internalStorage;dx=12;dy=9;", Some("dx=12;dy=9")),
    ("shape=dimension;strokeWidth=3;", Some("strokeWidth=3")),
    ("shape=isoCube2;isoAngle=25;", Some("isoAngle=25")),
    ("shape=lollipop;size=16;", Some("size=16")),
    ("shape=requires;size=14;inset=4;", Some("size=14;inset=4")),
    ("shape=providedRequiredInterface;inset=5;", Some("inset=5")),
    ("ellipse;shape=umlEntity;", Some("perimeter=ellipsePerimeter")),
    ("ellipse;shape=umlControl;", Some("perimeter=ellipsePerimeter")),
    ("shape=umlBoundary;", None),
    ("shape=orEllipse;perimeter=ellipsePerimeter;", Some("perimeter=ellipsePerimeter")),
    ("shape=loopLimit;size=12;", Some("size=12")),
    ("shape=manualInput;size=14;", Some("size=14")),
    ("shape=tape;size=0.7;", Some("size=0.7")),
    ("shape=corner;dx=30;dy=8;", Some("dx=30;dy=8")),
    ("shape=tee;dx=30;dy=8;", Some("dx=30;dy=8")),
    ("shape=cross;size=0.5;", Some("size=0.5")),
    ("shape=display;size=0.4;", Some("size=0.4")),
    ("shape=dataStorage;size=0.25;", Some("size=0.25")),
    ("shape=dataStorage;fixedSize=1;size=8;", Some("size=8;fixedSize=1")),
    ("shape=process2;size=0.2;", Some("size=0.2")),
    ("shape=ext;double=1;margin=4;", Some("double=1;margin=4")),
    ("shape=ext;double=1;strokeWidth=4;", Some("double=1;strokeWidth=4")),
    ("shape=umlState;rounded=1;arcSize=0.3;", Some("rounded=1;arcSize=0.3")),
    (
        "shape=umlState;rounded=1;absoluteArcSize=1;arcSize=12;umlStateSymbol=collapseState;",
        Some("rounded=1;arcSize=12;absoluteArcSize=1;umlStateSymbol=collapseState"),
    ),
    ("shape=umlState;umlStateConnection=connPointRefEntry;boundedLbl=1;", Some("boundedLbl=1;umlStateConnection=connPointRefEntry")),
    ("shape=umlState;umlStateConnection=connPointRefExit;", Some("umlStateConnection=connPointRefExit")),
    ("shape=transparent;", None),
    ("shape=startState;", None),
    ("shape=message;", None),
    ("shape=switch;", None),
    ("shape=collate;", None),
    ("shape=associativeEntity;", None),
];

#[test]
fn m_text_r5_a_label_is_in_the_part_of_the_box_draw_io_lays_it_out_in() {
    for (style, want) in LABELS {
        let style = format!("{style}html=1;whiteSpace=wrap;align=left;verticalAlign=top;spacing=0;");
        let shape = first(&labelled("a", "1", &style, "Text", (90.0, 60.0)));
        covers(&shape, want, &style);
    }
}

#[test]
fn m_keep_each_keeps_its_name_and_the_values_that_drew_it_and_can_be_built_again() {
    for (style, kept) in KEPT {
        let read = read_cells(&vtx("2", "1", &format!("{style}{PAINT}"), 0.0, 0.0, 120.0, 80.0));
        let shape = only(&read);
        let s = S(&shape);
        let user = s.user();
        let name = style.split("shape=").nth(1).and_then(|rest| rest.split(';').next()).unwrap();
        assert_eq!(user.get("drawio_shape").map(String::as_str), Some(name), "{style}");
        assert_eq!(user.get("drawio_library_values").map(String::as_str), kept, "{style}");
        assert_eq!(warning(&read, "drawio_shape_approximated").0, 0, "{style}");
        assert_eq!(warning(&read, "drawio_library_shape_drawn").0, 0, "{style}: draw.io's own outline, and no shape of DiaCraft's");
        let own: Vec<Arc<Section>> = s.geo().into_iter().map(|g| g.section).collect();
        let built = Figure { shape: name, kept, ..Figure::default() }.built(1.2, 0.8).unwrap_or_else(|| panic!("{name} is built"));
        assert_eq!(built.sections, own, "{style}");
    }
}

/// Every name is kept, of the ones that have no line above too.
#[test]
fn m_keep_every_name_is_kept() {
    let names: Vec<&str> = FIRST.iter().chain(&REST).copied().collect();
    assert_eq!(names.len(), 46);
    for line in lines(&names) {
        let read = read_cells(&vtx("2", "1", &line.style(), 0.0, 0.0, line.w, line.h));
        let shape = only(&read);
        assert_eq!(S(&shape).user().get("drawio_shape").map(String::as_str), Some(line.name), "{}", line.id);
        let kept = S(&shape).user().get("drawio_library_values").cloned();
        let own: Vec<Arc<Section>> = S(&shape).geo().into_iter().map(|g| g.section).collect();
        let built = Figure { shape: line.name, kept: kept.as_deref(), ..Figure::default() }.built(line.w / 100.0, line.h / 100.0);
        assert_eq!(built.unwrap_or_else(|| panic!("{} is built", line.name)).sections, own, "{} {}", line.id, line.name);
    }
}

/// An end meets the outline that the `perimeter` names: the ellipse for a style that begins with `ellipse`, the box for any other.
#[test]
fn an_end_on_a_shape_meets_the_box_or_the_ellipse_that_its_perimeter_names() {
    let at = (600.0, 440.0);
    let free = |x: f64, y: f64| format!("<mxPoint x=\"{x}\" y=\"{y}\" as=\"targetPoint\"/>");
    let from = |style: &str| {
        let cells = format!("{}{}", vtx("a", "1", style, at.0, at.1, 120.0, 80.0), edge("e", "", "a", "", &free(430.0, 420.0)));
        begin(&only_connector(&read_cells(&cells)))
    };
    for name in ["umlEntity", "umlControl", "umlBoundary", "startState", "lineEllipse"] {
        let boxed = from(&format!("shape={name};"));
        assert!((boxed.0 - 600.0).abs() < 0.5 && (boxed.1 - 464.348).abs() < 0.5, "{name}: {boxed:?}");
        let oval = from(&format!("ellipse;shape={name};"));
        assert!((oval.0 - 604.125).abs() < 0.5 && (oval.1 - 465.424).abs() < 0.5, "{name}: {oval:?}");
    }
}
