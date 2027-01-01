//! What the shapes draw.io draws itself keep for a save, and the outline built again from it.

use std::sync::Arc;

use diacraft_doc::{Section, ShapeType};
use diacraft_mxfile::library::Figure;

use crate::model::mapping_vectors::shapes_model::{S, close, only, read_cells, vtx, warning};

/// The outlines draw.io draws itself that a `figure` row names: the name, a style with values of its own, and what the shape keeps of them.
const OWN_OUTLINES: [(&str, &str, Option<&str>); 17] = [
    ("cloud", "shape=cloud;whiteSpace=wrap;html=1;", None),
    // The palette's cloud names its perimeter; an older one has that of the `ellipse` its style begins with.
    ("cloud", "ellipse;shape=cloud;whiteSpace=wrap;html=1;perimeter=cloudPerimeter;", Some("perimeter=cloudPerimeter")),
    ("cloud", "ellipse;shape=cloud;whiteSpace=wrap;html=1;", Some("perimeter=ellipsePerimeter")),
    ("singleArrow", "shape=singleArrow;arrowWidth=0.4;arrowSize=0.25;whiteSpace=wrap;html=1;", Some("arrowWidth=0.4;arrowSize=0.25")),
    ("doubleArrow", "shape=doubleArrow;arrowSize=0.3;whiteSpace=wrap;html=1;", Some("arrowSize=0.3")),
    ("curlyBracket", "shape=curlyBracket;size=0.25;rounded=1;whiteSpace=wrap;html=1;", Some("size=0.25")),
    ("module", "shape=module;jettyWidth=8;jettyHeight=4.5;whiteSpace=wrap;html=1;", Some("jettyWidth=8;jettyHeight=4.5")),
    (
        "folder",
        "shape=folder;fontStyle=1;spacingTop=10;tabWidth=40;tabHeight=14;tabPosition=left;html=1;whiteSpace=wrap;",
        Some("tabWidth=40;tabHeight=14;tabPosition=left"),
    ),
    (
        "folder",
        "shape=folder;rounded=1;arcSize=6;absoluteArcSize=1;folderSymbol=triangle;html=1;",
        Some("folderSymbol=triangle;rounded=1;arcSize=6;absoluteArcSize=1"),
    ),
    (
        "folder",
        "shape=folder;tabWidth=70;tabHeight=30;tabPosition=left;html=1;boundedLbl=1;labelInHeader=1;container=1;collapsible=0;whiteSpace=wrap;",
        Some("tabWidth=70;tabHeight=30;tabPosition=left;boundedLbl=1;labelInHeader=1"),
    ),
    (
        "cube",
        "shape=cube;size=12.5;whiteSpace=wrap;html=1;boundedLbl=1;backgroundOutline=1;darkOpacity=0.05;darkOpacity2=-0.1;",
        Some("size=12.5;boundedLbl=1;darkOpacity=0.05;darkOpacity2=-0.1"),
    ),
    ("umlFrame", "shape=umlFrame;whiteSpace=wrap;html=1;pointerEvents=0;width=90;height=35.5;", Some("width=90;height=35.5;pointerEvents=0")),
    (
        "callout",
        "shape=callout;whiteSpace=wrap;html=1;perimeter=calloutPerimeter;size=20;position=0.2;position2=0.9;base=14.5;",
        Some("size=20;position=0.2;position2=0.9;base=14.5;perimeter=calloutPerimeter"),
    ),
    ("callout", "shape=callout;rounded=1;arcSize=12;whiteSpace=wrap;html=1;", Some("rounded=1;arcSize=12")),
    (
        "umlLifeline",
        "shape=umlLifeline;perimeter=lifelinePerimeter;whiteSpace=wrap;html=1;container=1;dropTarget=0;collapsible=0;portConstraint=eastwest;size=30;",
        Some("size=30;perimeter=lifelinePerimeter"),
    ),
    (
        "umlLifeline",
        "shape=umlLifeline;participant=umlActor;lifelineMirror=1;lifelineDashed=0;lifelineColor=#FF0000;html=1;",
        Some("participant=umlActor;lifelineMirror=1;lifelineDashed=0;lifelineColor=#FF0000"),
    ),
    ("umlLifeline", "shape=umlLifeline;rounded=1;arcSize=20;html=1;", Some("rounded=1;arcSize=20")),
];

#[test]
fn m_keep_an_outline_of_lengths_is_built_again_at_another_size_with_the_same_lengths() {
    let ys = |sections: &[Arc<Section>], row: usize| sections[0].rows[row].cells["Y"].value.as_ref().and_then(diacraft_doc::Value::number).unwrap();
    // The tab stays 0.14 in high in a box of any height, where a share would grow with it.
    for h in [0.5, 1.0, 3.0] {
        let built = figure_sections("folder", Some("tabWidth=40;tabHeight=14;tabPosition=left"), 2.0, h).unwrap();
        close(ys(&built, 1) - ys(&built, 0), 0.14, "the tab");
    }
    // The rows are those of the style at every size: a box too low for a corner still has its arcs.
    let kinds = |h: f64| -> Vec<String> {
        let built = figure_sections("folder", Some("rounded=1;arcSize=0.2"), 1.0, h).unwrap();
        built[0].rows.iter().map(|r| r.row_type.as_deref().unwrap_or_default().to_owned()).collect()
    };
    assert_eq!(kinds(0.1), kinds(2.0));
}

/// The sections the open builds for a figure that is not turned.
fn figure_sections(shape: &str, kept: Option<&str>, w: f64, h: f64) -> Option<Vec<Arc<Section>>> {
    Figure { shape, kept, ..Figure::default() }.built(w, h).map(|built| built.sections)
}

#[test]
fn m_keep_an_outline_draw_io_draws_itself_keeps_its_name_and_values_and_can_be_built_again() {
    for (name, style, kept) in OWN_OUTLINES {
        let read = read_cells(&vtx("2", "1", style, 0.0, 0.0, 120.0, 80.0));
        let shape = only(&read);
        let s = S(&shape);
        let user = s.user();
        assert_eq!(user.get("drawio_shape").map(String::as_str), Some(name), "{style}");
        assert_eq!(user.get("drawio_library_values").map(String::as_str), kept, "{style}");
        assert_eq!(warning(&read, "drawio_library_shape_drawn").0, 0, "{style}: draw.io's own outline, and no shape of DiaCraft's");
        assert_eq!(warning(&read, "drawio_shape_approximated").0, 0, "{style}");
        // What a save compares the outline with: the sections the open wrote, built again from the name, the kept values and the box in inches.
        let own: Vec<Arc<Section>> = s.geo().into_iter().map(|g| g.section).collect();
        let built = figure_sections(name, kept, 1.2, 0.8).unwrap_or_else(|| panic!("{name} is built"));
        assert_eq!(built, own, "{name}");
    }
}

#[test]
fn m_keep_an_outline_draw_io_draws_itself_that_holds_members_keeps_its_name_and_values_too() {
    for (name, style, kept) in OWN_OUTLINES {
        let holder = vtx("2", "1", &format!("{style};container=1"), 0.0, 0.0, 120.0, 80.0);
        let read = read_cells(&format!("{holder}{}", vtx("3", "2", "", 10.0, 40.0, 20.0, 20.0)));
        let shape = only(&read);
        assert!(shape.kind == ShapeType::Group && shape.children.iter().count() == 1, "{style}: a group of one");
        let s = S(&shape);
        let user = s.user();
        assert_eq!(user.get("drawio_shape").map(String::as_str), Some(name), "{style}");
        assert_eq!(user.get("drawio_library_values").map(String::as_str), kept, "{style}");
        assert_eq!(warning(&read, "drawio_library_shape_drawn").0, 0, "{style}: draw.io's own outline, and no shape of DiaCraft's");
        let own: Vec<Arc<Section>> = s.geo().into_iter().map(|g| g.section).collect();
        assert_eq!(figure_sections(name, kept, 1.2, 0.8).unwrap(), own, "{name}");
    }
}

#[test]
fn m_keep_a_value_is_kept_as_draw_io_may_write_it() {
    for (style, kept) in [
        ("shape=umlLifeline;participant=mxgraph.aws4.user", "participant=mxgraph.aws4.user"),
        ("shape=umlLifeline;lifelineColor=light-dark(#000000,#ffffff)", "lifelineColor=light-dark(#000000,#ffffff)"),
        ("shape=umlLifeline;lifelineColor=rgb(255, 0, 0)", "lifelineColor=rgb(255, 0, 0)"),
        ("shape=cube;size= 10 ", "size=10"),
    ] {
        let read = read_cells(&vtx("2", "1", style, 0.0, 0.0, 120.0, 80.0));
        assert_eq!(S(&only(&read)).user().get("drawio_library_values").map(String::as_str), Some(kept), "{style}");
    }
}

#[test]
fn m_keep_an_outline_turned_inside_its_box_keeps_its_name_and_its_direction() {
    for (style, name, kept, direction) in [
        ("shape=singleArrow;arrowSize=0.4;direction=north", "singleArrow", Some("arrowSize=0.4"), "north"),
        ("shape=cloud;direction=south", "cloud", None, "south"),
        ("shape=folder;direction=west", "folder", None, "west"),
    ] {
        let read = read_cells(&vtx("2", "1", style, 0.0, 0.0, 120.0, 80.0));
        let shape = only(&read);
        let user = S(&shape).user();
        assert_eq!(user.get("drawio_shape").map(String::as_str), Some(name), "{style}");
        assert_eq!(user.get("drawio_library_values").map(String::as_str), kept, "{style}");
        assert_eq!(user.get("drawio_direction").map(String::as_str), Some(direction), "{style}");
        // The outline is built again turned.
        let own: Vec<Arc<Section>> = S(&shape).geo().into_iter().map(|g| g.section).collect();
        let built = Figure { shape: name, kept, direction: Some(direction), body: false, steps: None }.built(1.2, 0.8).expect("a figure");
        assert_eq!(built.sections, own, "{style}");
    }
}

#[test]
fn m_keep_a_flag_is_kept_as_the_reader_takes_it_and_a_long_value_is_not() {
    let kept = |style: &str| S(&only(&read_cells(&vtx("2", "1", style, 0.0, 0.0, 120.0, 80.0)))).user().get("drawio_library_values").cloned();
    for (style, want) in [
        ("shape=folder;rounded=1.0;boundedLbl=true;labelInHeader= 0 ", Some("rounded=1;boundedLbl=1;labelInHeader=0")),
        ("shape=folder;rounded=yes", Some("rounded=0")),
        ("shape=folder;rounded=none;tabPosition=none;tabWidth=", None),
        ("shape=umlFrame;pointerEvents=0.0", Some("pointerEvents=0")),
    ] {
        assert_eq!(kept(style).as_deref(), want, "{style}");
    }
    // Forty bytes for a word and a number, and 120 for a colour and the name of a shape.
    let (word, name) = ("a".repeat(40), "a".repeat(120));
    assert_eq!(kept(&format!("shape=folder;tabPosition={word}")), Some(format!("tabPosition={word}")));
    assert_eq!(kept(&format!("shape=folder;tabPosition={word}a")), None);
    assert_eq!(kept(&format!("shape=umlLifeline;participant={name}")), Some(format!("participant={name}")));
    assert_eq!(kept(&format!("shape=umlLifeline;participant={name}a")), None);
    assert_eq!(kept(&format!("shape=cube;size=1.{}", "0".repeat(39))), None);
}

#[test]
fn m_keep_an_outline_is_built_again_only_for_a_figure_row_and_a_finite_box() {
    assert!(figure_sections("hexagon", None, 1.0, 1.0).is_none(), "no figure row");
    assert!(figure_sections("singleArrowhead", None, 1.0, 1.0).is_none());
    assert!(figure_sections("mxgraph.flowchart.process", None, 1.0, 1.0).is_none(), "a master row");
    for (w, h) in [(f64::NAN, 1.0), (1.0, f64::INFINITY)] {
        assert!(figure_sections("cloud", None, w, h).is_none(), "{w} by {h}");
    }
    // Kept text a file holds is checked again: a value that is no number is left out, and the outline is the default one.
    let plain = figure_sections("singleArrow", None, 1.0, 0.5).unwrap();
    assert_eq!(figure_sections("singleArrow", Some("arrowWidth=abc;arrowSize=;shape=cloud"), 1.0, 0.5).unwrap(), plain);
    assert_ne!(figure_sections("singleArrow", Some("arrowWidth=0.5"), 1.0, 0.5).unwrap(), plain);
    // The figure row of a library shape is built too: the flowchart's start is an ellipse.
    assert_eq!(figure_sections("mxgraph.flowchart.start_1", None, 1.0, 1.0).unwrap().len(), 1);
}
