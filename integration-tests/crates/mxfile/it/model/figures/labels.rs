//! Where the label of an outline draw.io draws itself lands: draw.io lays the label of a cube out on its front, and that of a folder in its body or its tab, when the
//! style says `boundedLbl=1`, and that of a frame in its tab, of a
//! callout in its body and of a lifeline in its head always. The text block is read back as the box it is on the page, flips and turned text included, and compared with draw.io's own arithmetic in px.
//!
//! The arithmetic is adapted from draw.io's `getLabelMargins` of `CubeShape`, `FolderShape`, `UmlFrame` and `CalloutShape`, and from `getLabelBounds` of `UmlLifeline`
//! (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): see `NOTICE` and `docs/provenance.md`.

use std::sync::Arc;

use diacraft_doc::{Shape, Value};
use diacraft_mxfile::library::Figure;

use crate::model::mapping_vectors::shapes_model::read_cells;

const PX: f64 = 100.0;

const WRAP: &str = "html=1;whiteSpace=wrap;";

fn vtx(id: &str, parent: &str, style: &str, label: &str, w: f64, h: f64) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"{label}\" style=\"{style}\" vertex=\"1\" parent=\"{parent}\"><mxGeometry x=\"100\" y=\"100\" width=\"{w}\" height=\"{h}\" as=\"geometry\"/></mxCell>"
    )
}

fn first(cells: &str) -> Arc<Shape> {
    read_cells(cells).doc.pages.get(0).and_then(|p| p.shapes.iter().next().cloned()).expect("a shape")
}

fn only(style: &str, w: f64, h: f64) -> Arc<Shape> {
    first(&vtx("a", "1", style, "Label", w, h))
}

fn num(shape: &Shape, cell: &str) -> Option<f64> {
    shape.sheet.cells.get(cell).and_then(|c| c.value.as_ref()).and_then(Value::number)
}

fn formula(shape: &Shape, cell: &str) -> Option<String> {
    shape.sheet.cells.get(cell).and_then(|c| c.formula.text()).map(str::to_owned)
}

/// The text block of a shape as it is on the page: how far in from the left, the top, the right and the bottom of the shape's box its sides are, in px. The cells a shape does not hold are
/// the block that is the box.
fn inset(shape: &Shape) -> [f64; 4] {
    let (w, h) = (num(shape, "Width").expect("a width"), num(shape, "Height").expect("a height"));
    let (tw, th) = (num(shape, "TxtWidth").unwrap_or(w), num(shape, "TxtHeight").unwrap_or(h));
    let (px, py) = (num(shape, "TxtPinX").unwrap_or(w / 2.0), num(shape, "TxtPinY").unwrap_or(h / 2.0));
    let (lx, ly) = (num(shape, "TxtLocPinX").unwrap_or(tw / 2.0), num(shape, "TxtLocPinY").unwrap_or(th / 2.0));
    let turned = (num(shape, "TxtAngle").unwrap_or(0.0).abs() - std::f64::consts::FRAC_PI_2).abs() < 1e-6;
    let (left, right, bottom, top) = if turned {
        assert!((lx - tw / 2.0).abs() < 1e-9 && (ly - th / 2.0).abs() < 1e-9, "a block on its side turns about its middle");
        (px - th / 2.0, px + th / 2.0, py - tw / 2.0, py + tw / 2.0)
    } else {
        (px - lx, px - lx + tw, py - ly, py - ly + th)
    };
    // The frame's flips mirror the whole block about the frame.
    let (left, right) = if num(shape, "FlipX") == Some(1.0) { (w - right, w - left) } else { (left, right) };
    let (bottom, top) = if num(shape, "FlipY") == Some(1.0) { (h - top, h - bottom) } else { (bottom, top) };
    [left, h - top, w - right, bottom].map(|side| side * PX)
}

fn lands(shape: &Shape, want: [f64; 4], what: &str) {
    let got = inset(shape);
    assert!(got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-4), "{what}: left, top, right and bottom {got:?}, not {want:?}");
}

#[test]
fn the_label_of_a_cube_is_on_its_front_when_the_style_bounds_it() {
    let cube = |style: &str, w: f64, h: f64| only(&format!("shape=cube;{WRAP}{style}"), w, h);
    let shape = cube("boundedLbl=1;", 120.0, 80.0);
    lands(&shape, [20.0, 20.0, 0.0, 0.0], "the front of draw.io's cube");
    // Formulas of the box, so that the block stays on the front as the box is resized.
    assert_eq!(formula(&shape, "TxtWidth").as_deref(), Some("MAX(Width-0.2,0)"));
    assert_eq!(formula(&shape, "TxtHeight").as_deref(), Some("MAX(Height-0.2,0)"));
    assert_eq!(formula(&shape, "TxtPinX").as_deref(), Some("MIN(Width*0.5+0.1,Width)"));
    assert_eq!(formula(&shape, "TxtPinY").as_deref(), Some("MAX(Height*0.5-0.1,0)"));
    lands(&cube("boundedLbl=1;size=12.5;", 120.0, 80.0), [12.5, 12.5, 0.0, 0.0], "its own depth");
    lands(&cube("boundedLbl=1;size=-5;", 120.0, 80.0), [0.0; 4], "no depth");
    lands(&cube("", 120.0, 80.0), [0.0; 4], "a cube whose label is not bound has it in the whole box");
    assert_eq!(num(&cube("", 120.0, 80.0), "TxtWidth"), None, "and no cell that says so");
    lands(&cube("boundedLbl=0;", 120.0, 80.0), [0.0; 4], "nor one that says 0");
    // The margins of the label stay the style's own.
    assert_eq!(num(&cube("boundedLbl=1;spacingLeft=7;", 120.0, 80.0), "LeftMargin"), Some(0.09));
}

#[test]
fn the_bounds_of_a_label_are_turned_and_mirrored_with_the_shape() {
    let cube = |style: &str| only(&format!("shape=cube;boundedLbl=1;{WRAP}{style}"), 120.0, 80.0);
    for (style, want) in [
        ("flipH=1;", [0.0, 20.0, 20.0, 0.0]),
        ("flipV=1;", [20.0, 0.0, 0.0, 20.0]),
        ("flipH=1;flipV=1;", [0.0, 0.0, 20.0, 20.0]),
        ("direction=south;", [0.0, 20.0, 20.0, 0.0]),
        ("direction=west;", [0.0, 0.0, 20.0, 20.0]),
        ("direction=north;", [20.0, 0.0, 0.0, 20.0]),
        ("direction=south;flipH=1;", [20.0, 20.0, 0.0, 0.0]),
        ("direction=south;flipV=1;", [0.0, 0.0, 20.0, 20.0]),
        ("horizontal=0;", [20.0, 20.0, 0.0, 0.0]),
        ("horizontal=0;flipH=1;", [0.0, 20.0, 20.0, 0.0]),
        ("horizontal=0;direction=west;", [0.0, 0.0, 20.0, 20.0]),
    ] {
        lands(&cube(style), want, style);
        // A group's flips are in its outline and not in its frame.
        let group =
            format!("{}{}", vtx("g", "1", &format!("shape=cube;boundedLbl=1;{WRAP}{style}"), "Label", 120.0, 80.0), vtx("m", "g", "", "", 5.0, 5.0));
        lands(&first(&group), want, &format!("a group, {style}"));
    }
}

#[test]
fn a_label_outside_its_box_is_not_bound_and_one_that_does_not_wrap_starts_at_the_bounds() {
    let outside = only(&format!("shape=cube;boundedLbl=1;{WRAP}verticalLabelPosition=bottom;verticalAlign=top;"), 120.0, 80.0);
    lands(&outside, [0.0, 80.0, 0.0, -80.0], "under the box");
    // The reader caches the width of the bounds; the engine works out that of the text.
    for (align, flip, want) in [("left", "", 20.0), ("center", "", 20.0), ("right", "", 20.0), ("left", "flipH=1;", 0.0), ("right", "flipH=1;", 0.0)]
    {
        let shape = only(&format!("shape=cube;boundedLbl=1;html=1;align={align};{flip}"), 120.0, 80.0);
        assert_eq!(formula(&shape, "TxtWidth").as_deref(), Some("MAX(MAX(Width-0.2,0),TEXTWIDTH(TheText))"), "{align}");
        lands(&shape, [want, 20.0, 20.0 - want, 0.0], &format!("{align} {flip}"));
        // A wider text grows away from the side it is aligned to. The block of a mirrored shape is mirrored, so its own pin is at the other edge.
        let loc = formula(&shape, "TxtLocPinX");
        match (align, flip.is_empty()) {
            ("left", true) | ("right", false) => assert_eq!((loc, num(&shape, "TxtLocPinX")), (None, Some(0.0))),
            ("right", true) | ("left", false) => assert_eq!(loc.as_deref(), Some("TxtWidth")),
            _ => assert_eq!(loc.as_deref(), Some("TxtWidth*0.5")),
        }
    }
}

#[test]
fn the_label_of_a_folder_is_in_its_body_or_its_tab_as_the_style_says() {
    let folder = |style: &str, w: f64, h: f64| only(&format!("shape=folder;{WRAP}{style}"), w, h);
    let tab = "tabWidth=70;tabHeight=30;";
    lands(&folder(tab, 200.0, 100.0), [0.0; 4], "the whole box");
    lands(&folder(&format!("{tab}labelInHeader=1;"), 200.0, 100.0), [0.0; 4], "a header that is not bound is none");
    lands(&folder(&format!("{tab}boundedLbl=1;"), 200.0, 100.0), [0.0, 30.0, 0.0, 0.0], "the body");
    lands(&folder(&format!("{tab}boundedLbl=1;labelInHeader=1;"), 200.0, 100.0), [130.0, 0.0, 0.0, 70.0], "the tab, at the right");
    lands(&folder(&format!("{tab}boundedLbl=1;labelInHeader=1;tabPosition=left;"), 200.0, 100.0), [0.0, 0.0, 130.0, 70.0], "the tab, at the left");
    // A rounded body moves the end of the tab that is beside its corner: 0.1 of the shorter side, 10 px here.
    lands(
        &folder(&format!("{tab}boundedLbl=1;labelInHeader=1;tabPosition=left;rounded=1;"), 200.0, 100.0),
        [10.0, 0.0, 130.0, 70.0],
        "after the corner",
    );
    lands(
        &folder(&format!("{tab}boundedLbl=1;labelInHeader=1;rounded=1;arcSize=8;absoluteArcSize=1;"), 200.0, 100.0),
        [130.0, 0.0, 8.0, 70.0],
        "before it",
    );
    // draw.io's bounds take 15 px for a tab with no measures of its own, where its drawing takes 60 by 20.
    lands(&folder("boundedLbl=1;", 200.0, 100.0), [0.0, 15.0, 0.0, 0.0], "a tab with no height of its own");
    lands(&folder("boundedLbl=1;labelInHeader=1;tabPosition=left;", 200.0, 100.0), [0.0, 0.0, 185.0, 85.0], "nor a width");
}

#[test]
fn the_label_of_a_uml_frame_is_in_its_tab_whatever_the_style_says_of_bounds() {
    let frame = |style: &str| only(&format!("shape=umlFrame;{WRAP}{style}"), 300.0, 200.0);
    let shape = frame("");
    lands(&shape, [0.0, 0.0, 240.0, 170.0], "draw.io's tab");
    // The tab keeps its size as the frame is resized, and so does the block.
    for (cell, want) in [
        ("TxtWidth", "MAX(MIN(0.6,Width),0)"),
        ("TxtHeight", "MAX(MIN(0.3,Height),0)"),
        ("TxtPinX", "MIN(0.3,Width*0.5)"),
        ("TxtPinY", "MAX(Height-0.15,Height*0.5)"),
    ] {
        assert_eq!(formula(&shape, cell).as_deref(), Some(want), "{cell}");
    }
    lands(&frame("boundedLbl=0;width=110;height=40;"), [0.0, 0.0, 190.0, 160.0], "a tab of its own size");
    lands(&frame("flipH=1;"), [240.0, 0.0, 0.0, 170.0], "mirrored");
    lands(&frame("direction=south;"), [270.0, 0.0, 0.0, 140.0], "turned south, in its turned tab");
    lands(
        &frame("width=4;height=4;"),
        [0.0, 0.0, 296.0, 196.0],
        "draw.io draws a tab of 10 by 15 px and lays the label out in the 4 by 4 of the style",
    );
}

#[test]
fn the_label_of_a_callout_is_in_its_body_whatever_the_style_says_of_bounds() {
    let callout = |style: &str| only(&format!("shape=callout;{WRAP}{style}"), 120.0, 80.0);
    let shape = callout("");
    lands(&shape, [0.0, 0.0, 0.0, 30.0], "over draw.io's tail");
    assert_eq!(formula(&shape, "TxtHeight").as_deref(), Some("MAX(Height-0.3,0)"));
    lands(&callout("boundedLbl=0;size=12.5;"), [0.0, 0.0, 0.0, 12.5], "a tail of its own height");
    lands(&callout("flipV=1;"), [0.0, 30.0, 0.0, 0.0], "mirrored, under it");
    lands(&callout("direction=west;"), [0.0, 30.0, 0.0, 0.0], "turned over");
    lands(&callout("direction=north;"), [0.0, 0.0, 30.0, 0.0], "turned north");
    lands(&callout("size=500;"), [0.0, 0.0, 0.0, 80.0], "a tail as high as the box leaves nothing");
}

#[test]
fn the_label_of_a_lifeline_is_in_its_head_whatever_the_style_says_of_bounds() {
    let lifeline = |style: &str| only(&format!("shape=umlLifeline;{WRAP}{style}"), 100.0, 300.0);
    let shape = lifeline("");
    lands(&shape, [0.0, 0.0, 0.0, 260.0], "draw.io's head");
    // The head keeps its height as the lifeline is made longer, and so does the block.
    assert_eq!(formula(&shape, "TxtHeight").as_deref(), Some("MAX(MIN(0.4,Height),0)"));
    lands(&lifeline("boundedLbl=0;size=62.5;"), [0.0, 0.0, 0.0, 237.5], "a head of its own height");
    lands(&lifeline("participant=umlActor;"), [0.0, 0.0, 0.0, 260.0], "on the actor");
    lands(&lifeline("lifelineMirror=1;size=200;"), [0.0, 0.0, 0.0, 150.0], "a mirrored head is at most half the box, and has the one label");
    lands(&lifeline("size=500;"), [0.0; 4], "a head as high as the box");
    lands(&lifeline("flipV=1;"), [0.0, 260.0, 0.0, 0.0], "mirrored, the label is in the head still");
    lands(&lifeline("direction=south;"), [60.0, 0.0, 0.0, 0.0], "turned south, in its turned head");
    let group =
        format!("{}{}", vtx("g", "1", &format!("shape=umlLifeline;{WRAP}container=1;"), "Label", 100.0, 300.0), vtx("m", "g", "", "", 10.0, 80.0));
    lands(&first(&group), [0.0, 0.0, 0.0, 260.0], "a lifeline that holds an activation");
}

#[test]
fn the_bounds_of_a_label_are_never_less_than_nothing_whatever_the_style_says() {
    for style in [
        "shape=cube;size=500;",
        "shape=cube;size=1e999;",
        "shape=folder;tabHeight=500;",
        "shape=umlFrame;width=500;height=-3;",
        "shape=umlLifeline;size=500;lifelineMirror=1;",
        "shape=umlLifeline;size=-5;",
        "shape=folder;labelInHeader=1;tabWidth=500;tabHeight=500;rounded=1;arcSize=9;",
        "shape=folder;labelInHeader=1;tabWidth=-9;tabHeight=-9;rounded=1;arcSize=-9;",
        "shape=folder;labelInHeader=1;tabWidth=NaN;tabHeight=x;tabPosition=left;rounded=1;arcSize=1e300;absoluteArcSize=1;",
    ] {
        for (w, h) in [(120.0, 80.0), (3.0, 200.0), (0.0, 0.0)] {
            for way in ["", "direction=south;", "horizontal=0;", "flipH=1;flipV=1;"] {
                let shape = only(&format!("{style}boundedLbl=1;{WRAP}{way}"), w, h);
                for cell in ["TxtWidth", "TxtHeight"] {
                    let size = num(&shape, cell).unwrap_or(0.0);
                    assert!(size.is_finite() && size >= 0.0, "{style}{way} {w} by {h}: {cell} {size}");
                }
                let sides = inset(&shape);
                assert!(sides.iter().all(|side| side.is_finite() && *side >= -1e-4), "{style}{way} {w} by {h}: {sides:?}");
            }
        }
    }
}

/// How far in the label of a figure that is not turned is laid out.
fn label_inset(shape: &str, kept: Option<&str>, w: f64, h: f64) -> Option<[f64; 4]> {
    Figure { shape, kept, ..Figure::default() }.built(w, h)?.label
}

/// What a save takes off the place of a label it writes by the figure's name, which draw.io adds again.
#[test]
fn the_bounds_of_a_figures_label_are_given_to_the_save_by_its_name_and_values() {
    let near = |got: Option<[f64; 4]>, want: [f64; 4]| {
        let got = got.expect("bounds");
        assert!(got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-9), "{got:?} is not {want:?}");
    };
    near(label_inset("cube", Some("size=10;boundedLbl=1"), 1.2, 0.8), [0.1, 0.1, 0.0, 0.0]);
    near(label_inset("folder", Some("tabWidth=70;tabHeight=30;boundedLbl=1;labelInHeader=1"), 2.0, 1.0), [1.3, 0.0, 0.0, 0.7]);
    for (name, kept) in [
        ("cube", None),
        ("cube", Some("size=10")),
        ("cloud", Some("boundedLbl=1")),
        ("folder", Some("labelInHeader=1")),
        ("nothing", Some("boundedLbl=1")),
    ] {
        assert_eq!(label_inset(name, kept, 1.2, 0.8), None, "{name} {kept:?}");
    }
    near(label_inset("umlFrame", None, 3.0, 2.0), [0.0, 0.0, 2.4, 1.7]);
    near(label_inset("umlLifeline", Some("size=30"), 1.0, 3.0), [0.0, 0.0, 0.0, 2.7]);
    assert_eq!(label_inset("cube", Some("boundedLbl=1"), f64::NAN, 0.8), None);
}
