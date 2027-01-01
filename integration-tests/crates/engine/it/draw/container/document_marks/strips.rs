//! The strip of a title in a file is as deep as it is when another program pulls at a side of the container: each point of the outline between two sides hangs on one of them by a
//! length. The drawing has shares of the box, before the save and after an opening.

use std::sync::Arc;

use diacraft_doc::{Cell, Document, FormulaSlot, Section, Shape, Value};
use diacraft_engine::Session;
use serde_json::json;

use super::headings::KINDS;
use super::masters::{file, row};
use super::parts::{flowchart, near, shape};
use super::{reopened, save_as};
use crate::draw::shapes::edit::doc;
use crate::support::odg_build::Dir;
use crate::{blank_session, run};

/// How much wider and higher the other program makes each shape, in inches.
const PULL: f64 = 1.7;

fn value(cell: &Cell) -> f64 {
    cell.value.as_ref().and_then(Value::number).unwrap_or(f64::NAN)
}

fn outline(shape: &Shape) -> impl Iterator<Item = &Arc<Section>> {
    shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry")
}

/// The points of the outline between the sides `name` runs along: where each is, and where it is after the pull.
fn between(shape: &Shape, (name, point): (&str, &str)) -> Vec<(f64, f64)> {
    let long = value(shape.sheet.cell(name).unwrap());
    let pulled = |cell: &Cell| {
        let FormulaSlot::Local(formula) = &cell.formula else { return value(cell) };
        let rest = formula.source.strip_prefix(name).unwrap_or_else(|| panic!("shape {}: {}", shape.id, formula.source));
        let number = |text: &str| text.parse::<f64>().unwrap_or_else(|_| panic!("shape {}: {}", shape.id, formula.source));
        match rest.split_at(rest.len().min(1)) {
            ("", _) => long + PULL,
            ("*", share) => (long + PULL) * number(share),
            ("-", length) => long + PULL - number(length),
            _ => panic!("shape {}: {}", shape.id, formula.source),
        }
    };
    let cells = outline(shape).flat_map(|section| section.rows.iter()).filter_map(|row| row.cells.get(point));
    cells.filter(|cell| value(cell) > 1.0e-6 && value(cell) < long - 1.0e-6).map(|cell| (value(cell), pulled(cell))).collect()
}

/// Checks the shapes of the file that DiaCraft draws a strip on. → how many there are.
fn check(d: &Document, what: &str) -> usize {
    let mut count = 0;
    let lists = d.pages.iter().map(|page| &page.shapes).chain(d.masters.iter().map(|master| &master.shapes));
    for shape in lists.flat_map(|list| list.walk()).map(|(shape, _)| shape).filter(|shape| !row(shape, "DiaCraftContainerStyle").is_empty()) {
        let (across, up) = (between(shape, ("Width", "X")), between(shape, ("Height", "Y")));
        let (deep, near_end) = match row(shape, "DiaCraftContainerHeading").as_str() {
            "0" => (&up, false),
            "1" => (&across, false),
            "2" => (&up, true),
            _ => (&across, true),
        };
        assert!(!deep.is_empty(), "{what}: shape {} has a strip", shape.id);
        for (was, is) in deep {
            assert!(near(*is, if near_end { *was } else { was + PULL }), "{what}: shape {}: the strip at {was} goes to {is}", shape.id);
        }
        for (was, is) in across.iter().chain(&up) {
            assert!(near(*is, *was) || near(*is, was + PULL), "{what}: shape {}: the point at {was} goes to {is}", shape.id);
        }
        count += 1;
    }
    count
}

/// Saves the drawing, checks the file, and opens it again: the outlines are those that were saved, and a save with no edit writes the same bytes.
fn there_and_back(dir: &Dir, s: &mut Session, what: &str) -> usize {
    let path = dir.path("strips.vsdx");
    save_as(s, &path);
    let count = check(&file(&path), what);
    let mut back = reopened(&path);
    let page =
        |s: &Session| doc(s).page(1).unwrap().shapes.iter().map(|shape| (shape.id, outline(shape).cloned().collect::<Vec<_>>())).collect::<Vec<_>>();
    assert_eq!(page(&back), page(s), "{what}: opened again");
    let bytes = std::fs::read(&path).unwrap();
    run(&mut back, "file.save", json!({}));
    assert!(std::fs::read(&path).unwrap() == bytes, "{what}: a save with no edit");
    count
}

#[test]
fn the_strips_of_a_pool_keep_their_depth_when_a_side_is_pulled() {
    let dir = Dir::new();
    for orientation in ["horizontal", "vertical"] {
        let mut s = blank_session();
        run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 5.0, "y": 5.0}));
        run(&mut s, "swimlane.orientation", json!({"orientation": orientation}));
        // The frame and its lane, and the master of each.
        assert_eq!(there_and_back(&dir, &mut s, orientation), 4, "{orientation}");
    }
    let mut s = blank_session();
    run(&mut s, "file.new", json!({"template": "bpmn_leave_request"}));
    assert_eq!(there_and_back(&dir, &mut s, "the template"), 6);
}

/// Every style and both ways, with the corner above the titles of the lanes, and the phases.
fn check_flowcharts(lying: &str) {
    let dir = Dir::new();
    for (units, orientation) in KINDS.into_iter().filter(|(_, orientation)| *orientation == lying) {
        for style in &diacraft_engine::draw::container::swimlane_style::FLOWCHART_STYLES {
            for direction in ["left_to_right", "right_to_left"] {
                let (mut s, _) = flowchart(units, orientation);
                run(&mut s, "swimlane.style", json!({"style": style.id}));
                run(&mut s, "swimlane.direction", json!({"direction": direction}));
                let what = format!("{units}, {orientation}, {}, {direction}", style.id);
                assert_eq!(there_and_back(&dir, &mut s, &what), 5 + 3, "{what}");
            }
        }
    }
}

#[test]
fn the_strips_of_a_flowchart_with_lying_lanes_keep_their_depth_when_a_side_is_pulled() {
    check_flowcharts("horizontal");
}

#[test]
fn the_strips_of_a_flowchart_with_upright_lanes_keep_their_depth_when_a_side_is_pulled() {
    check_flowcharts("vertical");
}

/// The styles of the gallery with a line under the title, which is on each side.
#[test]
fn the_strip_of_a_container_keeps_its_depth_when_a_side_is_pulled() {
    let dir = Dir::new();
    let mut s = blank_session();
    let styles = run(&mut s, "container.styles", json!({}));
    for style in styles["styles"].as_array().unwrap().iter().filter(|style| style["strip"] == true) {
        for side in ["top", "right", "bottom", "left"] {
            let mut s = blank_session();
            let id = run(&mut s, "container.add", json!({"page": 1, "style": style["id"], "heading": "Title", "x": 4.0, "y": 5.0}))["id"].clone();
            run(&mut s, "container.heading", json!({"page": 1, "ids": [id], "side": side}));
            let what = format!("{}, {side}", style["id"]);
            assert_eq!(there_and_back(&dir, &mut s, &what), 1, "{what}");
        }
    }
}

/// A pool that is made longer in DiaCraft after an opening: its strips are half an inch deep in the file.
#[test]
fn a_pool_that_was_opened_and_made_longer_has_strips_of_half_an_inch() {
    let dir = Dir::new();
    let mut s = blank_session();
    let id = run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 5.0, "y": 5.0}))["id"].clone();
    let path = dir.path("pool.vsdx");
    save_as(&mut s, &path);
    let mut back = reopened(&path);
    run(&mut back, "shape.resize", json!({"page": 1, "id": id, "x": 1.0, "y": 4.0, "width": 9.0, "height": 1.25}));
    run(&mut back, "file.save", json!({}));
    let d = file(&path);
    let frame = shape(&d, u32::try_from(id.as_u64().unwrap()).unwrap());
    assert!(near(value(frame.sheet.cell("Width").unwrap()), 9.0));
    let strip = between(frame, ("Width", "X"));
    assert!(!strip.is_empty() && strip.iter().all(|(was, is)| near(*was, 0.5) && near(*is, 0.5)), "{strip:?}");
}
