//! What paints nothing gives its group no click: the date of a timeline's mark stands in a box with no line and no fill, wider than the mark, which lies over the bar. A shape of its own
//! with neither is met as before.

use diacraft_engine::doc::Owner;
use diacraft_engine::draw::shape_corners;
use diacraft_ui_egui::edit::scene::Scene;
use egui::Modifiers;
use serde_json::json;

use crate::edit::text::editing::{drag_with, edit_window, frame_of, shape_ids};
use crate::support::{Rest, Window, run_command};

/// The bottom and the top edge of a block timeline whose axis is at 5 in.
const BOTTOM_EDGE: f64 = 4.823;
const TOP_EDGE: f64 = 5.177;
/// How far beside a mark's tick the places are: inside the box of its date, outside the mark's own frame.
const BESIDE: f64 = 0.17;

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn made(w: &mut Window, id: &str, mut params: serde_json::Value) -> u32 {
    params["page"] = json!(page_id(w));
    let answer = w.state_mut().execute(id, &params).unwrap();
    w.rest();
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn members_of(w: &Window, id: u32) -> Vec<u32> {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(Owner::Page(page_id(w)), id).unwrap();
    doc.shape(&at).unwrap().children.iter().map(|member| member.id).collect()
}

/// The middles of the marks that stand on the bar, away from its ends.
fn marks_on_the_bar(w: &Window, line: u32) -> Vec<f64> {
    let doc = w.state().session().document().unwrap();
    let middles = shape_ids(w).into_iter().filter(|id| *id != line).map(|id| {
        let c = shape_corners(doc, page_id(w), id).unwrap();
        (c[0].0 + c[2].0) / 2.0
    });
    let found: Vec<f64> = middles.filter(|x| (1.3..=5.7).contains(x)).collect();
    assert!(found.len() > 2, "marks on the bar: {found:?}");
    found
}

/// A window with a block timeline from (1, 5) to (6, 5) and the marks its drop places. → the window and the timeline's `ID`.
fn timeline() -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    let page = page_id(&w);
    // A metric page, where the bar of the drop has the height that the edges above are taken from.
    run_command(&mut w, "page.scale", json!({"page": page, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"}));
    let line = made(&mut w, "shape.drop", json!({"master": "timeline.block-timeline", "x": 4.0, "y": 5.0}));
    for (end, x) in [("begin", 1.0), ("end", 6.0)] {
        run_command(&mut w, "connector.reconnect", json!({"id": line, "end": end, "target": {"x": x, "y": 5.0}, "page": page}));
    }
    assert!(shape_ids(&w).len() > 1, "the drop places marks");
    (w, line)
}

/// Beside every mark's tick, the bar's edges are the timeline's, and a place inside the bar is no mark's: the box of the mark's date paints nothing.
#[test]
fn the_bar_of_a_timeline_beside_its_marks_is_no_marks() {
    let (w, line) = timeline();
    let doc = w.state().session().document().unwrap();
    let scene = Scene::build(doc, page_id(&w), 0).unwrap();
    let marks = marks_on_the_bar(&w, line);
    let mut wrong = Vec::new();
    for middle in &marks {
        // The members of the mark are read, as the window reads them ahead.
        let _ = scene.hit((*middle, 5.0), 0.02);
        for x in [middle - BESIDE, middle + BESIDE] {
            for y in [BOTTOM_EDGE, 4.9, 5.08, TOP_EDGE] {
                let hit = scene.hit((x, y), 0.01).map(|item| item.id);
                let on_an_edge = y == BOTTOM_EDGE || y == TOP_EDGE;
                if hit != Some(line) && (on_an_edge || hit.is_some()) {
                    wrong.push((x, y, hit));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "the timeline is {line}; places met by another, beside the marks at {marks:?}: {wrong:?}");
}

#[test]
fn a_drag_on_a_timelines_bar_beside_a_mark_takes_the_timeline() {
    let (mut w, line) = timeline();
    for y in [BOTTOM_EDGE, TOP_EDGE] {
        let x = marks_on_the_bar(&w, line)[0] + BESIDE;
        run_command(&mut w, "edit.select", json!({"ids": [line]}));
        let was = frame_of(&w, line);
        drag_with(&mut w, (x, y), (x, y + 0.75), Modifiers::NONE);
        w.rest();
        let now = frame_of(&w, line);
        assert!((now.1 - was.1 - 0.75).abs() < 0.15, "a drag from ({x}, {y}): the timeline went from {was:?} to {now:?}");
        assert_eq!(w.state().selection(), [line]);
        run_command(&mut w, "edit.undo", json!({}));
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// A face of a 3-D box that stands below the box's frame and shows nothing is not met there.
#[test]
fn a_face_beyond_the_frame_that_shows_nothing_is_not_met() {
    let mut w = edit_window([1280.0, 900.0]);
    // A metric page: the place below is on the lower face of the box that a drop has there.
    let page = page_id(&w);
    run_command(&mut w, "page.scale", json!({"page": page, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"}));
    let boxed = made(&mut w, "shape.drop", json!({"master": "blocks.3d-box", "x": 5.5, "y": 4.25}));
    let members = members_of(&w, boxed);
    run_command(&mut w, "shape.format", json!({"ids": members, "line": "none", "fill_transparency": 100}));
    let scene = Scene::build(w.state().session().document().unwrap(), page_id(&w), 0).unwrap();
    assert_eq!(scene.hit((5.992, 3.561), 0.01).map(|item| item.id), None);
}

/// A shape of its own with neither line nor fill keeps its outline: it is met on it, and not inside it, which the page does not fill.
#[test]
fn a_shape_of_its_own_that_paints_nothing_is_met_on_its_outline() {
    let mut w = edit_window([1280.0, 900.0]);
    let rectangle = made(&mut w, "shape.draw", json!({"tool": "rectangle", "points": [[3.0, 3.0], [5.0, 4.0]]}));
    run_command(&mut w, "shape.format", json!({"ids": [rectangle], "fill": "none", "line": "none"}));
    let scene = Scene::build(w.state().session().document().unwrap(), page_id(&w), 0).unwrap();
    assert_eq!(scene.hit((3.0, 3.5), 0.02).map(|item| item.id), Some(rectangle), "on its left side");
    assert_eq!(scene.hit((4.0, 3.5), 0.02).map(|item| item.id), None, "inside it");
}
