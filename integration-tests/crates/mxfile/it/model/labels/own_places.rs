//! Where a connector's own label stands when its geometry is not relative, and how wide it is.

use diacraft_doc::Shape;

use crate::model::edge_vectors::{at_px, free, label_cell, near, only_connector, oracle, pt, way};
use crate::model::mapping_vectors::shapes_model::{S, read_cells, top, vtx};

fn own_label_edge(id: &str, value: &str, geo_attrs: &str, inside: &str) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"{value}\" style=\"\" edge=\"1\" parent=\"1\"><mxGeometry {geo_attrs} as=\"geometry\">{inside}</mxGeometry></mxCell>"
    )
}

fn bent_ends() -> String {
    format!("{}{}", free((100.0, 100.0), (500.0, 100.0)), way(&[(300.0, 300.0)]))
}

fn own_label_px(shape: &Shape) -> (f64, f64) {
    let s = S(shape);
    let (tx, ty) = (s.n("TxtPinX"), s.n("TxtPinY"));
    let (bx, by, angle) = (s.n("BeginX"), s.n("BeginY"), s.n("Angle"));
    let (sin, cos) = angle.sin_cos();
    at_px(bx + tx * cos - ty * sin, by + tx * sin + ty * cos)
}

fn pin_px(shape: &Shape) -> (f64, f64) {
    let s = S(shape);
    at_px(s.n("PinX"), s.n("PinY"))
}

#[test]
fn m_edge_r7_a_connectors_own_label_is_as_wide_as_its_text_unless_the_style_wraps_it() {
    for attrs in ["width=\"80\" relative=\"1\"", "width=\"80\"", "width=\"80\" relative=\"0\""] {
        let read = read_cells(&own_label_edge("e", "Own", attrs, &bent_ends()));
        let c = only_connector(&read);
        assert_eq!(S(&c).f("TxtWidth").as_deref(), Some("TEXTWIDTH(TheText)"), "{attrs}: the geometry's width wraps nothing");
    }
}

#[test]
fn m_edge_r7_an_own_label_without_relative_stands_midway_between_the_ends() {
    let cells = own_label_edge("e", "Own", "x=\"340\" y=\"20\"", &bent_ends());
    let read = read_cells(&cells);
    let shapes = top(&read);
    assert_eq!(shapes.len(), 1, "the connector alone");
    let c = S(&shapes[0]);
    near(own_label_px(&shapes[0]), (300.0, 100.0), "midway between the first and the last point, not at a share of the path");
    assert!(c.f("TxtPinX").is_some() && c.f("TxtPinY").is_some(), "the label's place is a formula that follows the ends");
    let (differed, unsupported) = oracle(&read.doc);
    assert!(differed.is_empty() && unsupported.is_empty(), "{differed:?} {unsupported:?}");
}

#[test]
fn m_edge_r7_an_own_label_without_relative_adds_the_offset_to_the_midway_place() {
    let inside = format!("{}{}", bent_ends(), pt("offset", 10.0, -30.0));
    let cells = own_label_edge("e", "Own", "x=\"340\" y=\"20\"", &inside);
    let read = read_cells(&cells);
    let shapes = top(&read);
    assert_eq!(shapes.len(), 1, "the connector alone");
    near(own_label_px(&shapes[0]), (310.0, 70.0), "midway between the ends plus the offset in px");
    let c = S(&shapes[0]);
    assert!(c.f("TxtPinX").is_some() && c.f("TxtPinY").is_some(), "the label's place is a formula that follows the ends");
    let (differed, unsupported) = oracle(&read.doc);
    assert!(differed.is_empty() && unsupported.is_empty(), "{differed:?} {unsupported:?}");
}

#[test]
fn m_edge_r7_an_own_label_with_relative_one_keeps_its_share_of_the_path() {
    let cells = own_label_edge("e", "Own", "x=\"340\" y=\"20\" relative=\"1\"", &bent_ends());
    let read = read_cells(&cells);
    let shapes = top(&read);
    assert_eq!(shapes.len(), 1, "the connector alone");
    let back = 20.0 / 2f64.sqrt();
    near(own_label_px(&shapes[0]), (500.0 - back, 100.0 - back), "the share along the path, rounded to a whole px, as before");
    let c = S(&shapes[0]);
    assert!(c.f("TxtPinX").is_none() && c.f("TxtPinY").is_none(), "as before: plain values");
    let (differed, unsupported) = oracle(&read.doc);
    assert!(differed.is_empty() && unsupported.is_empty(), "{differed:?} {unsupported:?}");
}

#[test]
fn m_edge_r7_an_own_label_with_relative_zero_stands_midway_between_the_ends() {
    let cells = own_label_edge("e", "Own", "x=\"340\" y=\"20\" relative=\"0\"", &bent_ends());
    let read = read_cells(&cells);
    let shapes = top(&read);
    assert_eq!(shapes.len(), 1, "the connector alone");
    near(own_label_px(&shapes[0]), (300.0, 100.0), "relative 0 is not relative: midway between the ends");
    let c = S(&shapes[0]);
    assert!(c.f("TxtPinX").is_some() && c.f("TxtPinY").is_some(), "the label's place is a formula that follows the ends");
    let (differed, unsupported) = oracle(&read.doc);
    assert!(differed.is_empty() && unsupported.is_empty(), "{differed:?} {unsupported:?}");
}

#[test]
fn m_edge_r7_a_child_label_stays_as_it_is_when_the_connectors_geometry_is_absolute() {
    let cells = format!(
        "{}{}{}",
        // Square corners: a tied label's cached place is worked out on the path's own points, which round corners cut off.
        own_label_edge("e", "Own", "x=\"340\" y=\"20\"", &bent_ends()).replace("style=\"\"", "style=\"rounded=0;\""),
        label_cell("l", "e", "Kid", -0.5, 10.0),
        absolute_child("a", "e", "Loose", "text;", "x=\"50\" y=\"60\" width=\"40\" height=\"20\"")
    );
    let read = read_cells(&cells);
    let shapes = top(&read);
    assert_eq!(shapes.len(), 3, "the connector, its relative child label and its absolute child cell");
    near(own_label_px(&shapes[0]), (300.0, 100.0), "the connector's own label is midway between its ends");
    let kid = S(&shapes[1]);
    assert_eq!(
        (kid.f("PinX").as_deref(), kid.f("PinY").as_deref()),
        (
            Some(format!("PNTX(PAR(POINTALONGPATH(Sheet.{0}!Geometry1.Path,0.25,0.1)))", shapes[0].id).as_str()),
            Some(format!("PNTY(PAR(POINTALONGPATH(Sheet.{0}!Geometry1.Path,0.25,0.1)))", shapes[0].id).as_str())
        ),
        "the relative child label stays tied to the path"
    );
    near(pin_px(&shapes[1]), (207.071_067_8, 192.928_932_2), "a quarter along the route and 10 px left of it");
    near(pin_px(&shapes[2]), (70.0, 70.0), "the absolute child cell is at its own x and y, on no path");
    let (differed, unsupported) = oracle(&read.doc);
    assert!(differed.is_empty() && unsupported.is_empty(), "{differed:?} {unsupported:?}");
}

fn absolute_child(id: &str, parent: &str, value: &str, style: &str, geo: &str) -> String {
    format!("<mxCell id=\"{id}\" value=\"{value}\" style=\"{style}\" vertex=\"1\" parent=\"{parent}\"><mxGeometry {geo} as=\"geometry\"/></mxCell>")
}

/// A connector from (100, 100) to (500, 100) with the attributes `attrs`, and after it `cells`.
fn connector_and(attrs: &str, cells: &str) -> String {
    format!("<mxCell id=\"e\" edge=\"1\" {attrs}><mxGeometry relative=\"1\" as=\"geometry\">{}</mxGeometry></mxCell>{cells}", bent_ends())
}

#[test]
fn m_edge_r7_a_cell_inside_a_connector_with_absolute_geometry_stands_at_its_own_place() {
    let cells = format!(
        "{}{}{}",
        absolute_child("t", "e", "child abs", "edgeLabel;html=1;resizable=0;align=left;verticalAlign=top;", "x=\"200\" y=\"560\""),
        absolute_child("b", "e", "child box", "html=1;", "x=\"300\" y=\"600\" width=\"60\" height=\"30\""),
        absolute_child("o", "e", "abs ellipse", "ellipse;html=1;fillColor=#D5E8D4;", "x=\"200\" y=\"205\" width=\"60\" height=\"30\"")
    );
    let read = read_cells(&connector_and("parent=\"1\"", &cells));
    let shapes = top(&read);
    assert_eq!(shapes.len(), 4, "the connector and three shapes of their own");
    near(pin_px(&shapes[1]), (200.0, 560.0), "words with no size begin at the corner");
    near(pin_px(&shapes[2]), (330.0, 615.0), "the box's corner is at x, y");
    near(pin_px(&shapes[3]), (230.0, 220.0), "the ellipse's corner is at x, y");
    let (words, boxed, oval) = (S(&shapes[1]), S(&shapes[2]), S(&shapes[3]));
    assert_eq!((words.n("Width"), words.n("Height")), (0.0, 0.0));
    assert_eq!((boxed.n("Width"), boxed.n("Height"), boxed.n("LinePattern"), boxed.n("FillPattern")), (0.6, 0.3, 1.0, 1.0));
    assert!(!boxed.geo().is_empty() && !oval.geo().is_empty(), "their outlines");
    assert_eq!(oval.t("FillForegnd").as_deref(), Some("#D5E8D4"));
    let (differed, unsupported) = oracle(&read.doc);
    assert!(differed.is_empty() && unsupported.is_empty(), "{differed:?} {unsupported:?}");
}

#[test]
fn m_edge_r7_an_absolute_cell_of_a_connector_in_a_group_is_measured_from_the_groups_corner() {
    let cells = format!(
        "{}{}",
        vtx("g", "1", "", 100.0, 100.0, 400.0, 300.0),
        connector_and("parent=\"g\"", &absolute_child("b", "e", "", "html=1;", "x=\"20\" y=\"30\" width=\"60\" height=\"30\""))
    );
    let read = read_cells(&cells);
    let members = &top(&read)[0].children;
    let boxed = members.iter().map(|m| S(m)).find(|m| (m.n("Width") - 0.6).abs() < 1e-9).expect("the box is a member of the group");
    near((boxed.n("PinX"), boxed.n("PinY")), (0.5, 2.55), "in inches from the group's lower left corner");
}

#[test]
fn m_edge_r7_an_absolute_cell_of_a_connector_keeps_its_turn_and_is_hidden_with_the_connector() {
    let cell = absolute_child("b", "e", "", "rotation=90;html=1;", "x=\"300\" y=\"600\" width=\"60\" height=\"30\"");
    let read = read_cells(&connector_and("parent=\"1\"", &cell));
    let shapes = top(&read);
    near(pin_px(&shapes[1]), (330.0, 615.0), "turned about its own middle");
    assert!((S(&shapes[1]).n("Angle") + std::f64::consts::FRAC_PI_2).abs() < 1e-9, "a quarter turn clockwise");
    let hidden = read_cells(&connector_and("parent=\"1\" visible=\"0\"", &cell));
    assert_eq!(S(&top(&hidden)[1]).n("HideText"), 1.0, "a cell of a hidden connector is hidden");
}

#[test]
fn m_edge_r7_an_own_label_without_relative_does_not_grow_the_page() {
    let ends = format!("{}{}", free((100.0, 100.0), (845.0, 105.0)), way(&[(700.0, 0.0)]));
    let cells = own_label_edge("e", "Own", "x=\"340\" y=\"20\"", &ends);
    let read = read_cells(&cells);
    let page = read.doc.pages.get(0).unwrap();
    let n = |name: &str| page.sheet.cells.get(name).unwrap().value.as_ref().unwrap().number().unwrap();
    assert_eq!((n("PageWidth"), n("PageHeight")), (8.5, 11.0), "the label stands midway between the ends, inside the first tile");
    let shapes = top(&read);
    assert_eq!(shapes.len(), 1, "the connector alone");
    near(own_label_px(&shapes[0]), (472.5, 102.5), "midway between the first and the last point");
    let (differed, unsupported) = oracle(&read.doc);
    assert!(differed.is_empty() && unsupported.is_empty(), "{differed:?} {unsupported:?}");
}
