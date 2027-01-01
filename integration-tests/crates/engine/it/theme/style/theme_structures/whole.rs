//! A pool or a lane that a person fills is filled whole in the picture, heading and body, though its heading bar and its box lie over each other.

use diacraft_doc::{Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{Pose, shape_frame, units_per_inch};
use diacraft_geom::kurbo::{Affine, BezPath, Point, Shape as _};
use diacraft_render::export::draw_page;
use diacraft_render::{Node, Op, Recorder};
use serde_json::json;

use super::{at, shape};
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run, snapshot};

/// A blank page with a pool, on `theme` when it names one: the session and its frame and lane.
fn pool_session(theme: Option<&str>) -> (Session, [u32; 2]) {
    let mut s = blank_session();
    let before = doc(&s).page(1).unwrap().shapes.len();
    drop_shape(&mut s, "bpmn.pool", 5.0, 5.0);
    let added: Vec<u32> = doc(&s).page(1).unwrap().shapes.iter().map(|shape| shape.id).skip(before).collect();
    let made: [u32; 3] = added.try_into().expect("a frame, its list and its lane");
    let (frame, lane) = (made[0], made[2]);
    if let Some(theme) = theme {
        run(&mut s, "theme.apply", json!({"theme": theme}));
    }
    (s, [frame, lane])
}

/// Gives shape `id` the fill `how`: a dark colour, white, a pattern or a gradient.
fn give(s: &mut Session, id: u32, how: &str) {
    match how {
        "dark" => {
            run(s, "shape.format", json!({"ids": [id], "fill": "#102040"}));
        }
        "white" => {
            run(s, "shape.format", json!({"ids": [id], "fill": "#ffffff"}));
        }
        "pattern" => {
            run(s, "shape.format", json!({"ids": [id], "fill": "#102040", "fill_pattern": 5}));
        }
        "gradient" => {
            run(s, "shape.gradient", json!({"ids": [id], "on": true}));
        }
        other => panic!("unknown fill: {other}"),
    }
}

/// The fill paths of the page as the renderer draws it, in paper inches, each with its fill rule.
fn scene_fills(s: &Session) -> Vec<(BezPath, bool)> {
    let mut renderer = crate::support::untimed::renderer();
    renderer.set_words(false);
    let d = doc(s);
    let mut recorder = Recorder::new(1056, 816, Affine::new([96.0, 0.0, 0.0, -96.0, 0.0, 816.0]));
    draw_page(&mut renderer, d, 1, None, &mut recorder).unwrap();
    let mut out = Vec::new();
    gather(&recorder.finish().nodes, Affine::IDENTITY, &mut out);
    out
}

/// The fills in a list of drawing steps, each moved by the transforms around it.
fn gather(nodes: &[Node], at: Affine, out: &mut Vec<(BezPath, bool)>) {
    for node in nodes {
        match &node.op {
            Op::Fill { path, even_odd, .. } | Op::FillWithPaintTransform { path, even_odd, .. } => out.push((at * path.clone(), *even_odd)),
            Op::Transform { transform, inner } => gather(inner, at * *transform, out),
            Op::Clip { inner, .. } | Op::Blur { inner, .. } => gather(inner, at, out),
            Op::Masked { content, .. } => gather(content, at, out),
            Op::Stroke { .. } | Op::Image { .. } => {}
        }
    }
}

/// The middle of figure `figure` of shape `id` on the page, in paper inches.
fn centre_on_page(s: &Session, id: u32, figure: usize) -> Point {
    let d = doc(s);
    let sheet = SheetRef::Shape(at(d, id));
    let res = Resolver::new(d);
    let keys = res.effective_sections(&sheet, "Geometry").expect("Geometry sections");
    let key = keys.get(figure).expect("a figure");
    let rows = res.effective_rows(&sheet, key).expect("figure rows");
    let (mut low, mut high) = ((f64::INFINITY, f64::INFINITY), (f64::NEG_INFINITY, f64::NEG_INFINITY));
    for row in &rows {
        let number = |name: &str| {
            row.cells.iter().find(|(cell, _)| cell.as_str() == name).and_then(|(_, found)| found.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
        };
        let (x, y) = (number("X"), number("Y"));
        low = (low.0.min(x), low.1.min(y));
        high = (high.0.max(x), high.1.max(y));
    }
    let local = ((low.0 + high.0) / 2.0, (low.1 + high.1) / 2.0);
    let frame = shape_frame(d, 1, id).expect("the frame");
    let pose = Pose {
        pin: (frame.pin_x, frame.pin_y),
        loc: (frame.pin_x - frame.x, frame.pin_y - frame.y),
        angle: frame.angle,
        flip_x: frame.flip_x,
        flip_y: frame.flip_y,
    };
    let (x, y) = pose.up(local);
    let k = units_per_inch(d, 1);
    Point::new(x / k, y / k)
}

/// Asserts that the middle of the heading and the middle of the body of shape `id` are covered by a fill path, by its own fill rule.
fn assert_whole(s: &Session, id: u32, what: &str) {
    let fills = scene_fills(s);
    let covered = |point: Point| {
        fills.iter().any(|(path, even_odd)| if *even_odd { diacraft_geom::even_odd_contains(path, point) } else { path.winding(point) != 0 })
    };
    let heading = centre_on_page(s, id, 0);
    let body = centre_on_page(s, id, 1);
    assert!(covered(heading), "{what}: the middle of the heading of shape {id} is filled");
    assert!(covered(body), "{what}: the middle of the body of shape {id} is filled");
}

#[test]
fn the_picture_fills_the_heading_and_the_body_of_a_pool_and_a_lane() {
    for theme in [None, Some("tidepool")] {
        for how in ["dark", "white", "pattern", "gradient"] {
            for (slot, part) in ["pool", "lane"].into_iter().enumerate() {
                let (mut s, parts) = pool_session(theme);
                let id = parts[slot];
                give(&mut s, id, how);
                assert_whole(&s, id, &format!("{theme:?}, {how}, {part}"));
                check_session(&s).unwrap();
            }
        }
    }
}

#[test]
fn use_default_and_undo_give_back_every_cell_of_a_filled_part() {
    for theme in [None, Some("tidepool")] {
        for how in ["dark", "white", "pattern"] {
            for (slot, part) in ["pool", "lane"].into_iter().enumerate() {
                let (mut s, parts) = pool_session(theme);
                let id = parts[slot];
                let fresh = shape(&s, id).sheet.clone();
                let start = snapshot(&s);
                give(&mut s, id, how);
                assert_whole(&s, id, &format!("{theme:?}, {how}, {part}"));
                run(&mut s, "edit.undo", json!({}));
                assert_eq!(shape(&s, id).sheet, fresh, "{theme:?}, {how}, {part}: one undo");
                assert_eq!(snapshot(&s).document, start.document, "{theme:?}, {how}, {part}: the drawing after one undo");
                run(&mut s, "edit.redo", json!({}));
                run(&mut s, "shape.format", json!({"ids": [id], "fill": "default"}));
                assert_eq!(shape(&s, id).sheet, fresh, "{theme:?}, {how}, {part}: Use Default");
                check_session(&s).unwrap();
            }
        }
    }
}

#[test]
fn a_filled_part_stays_whole_after_the_pool_is_changed() {
    for theme in [None, Some("tidepool")] {
        for how in ["dark", "white"] {
            for (slot, part) in ["pool", "lane"].into_iter().enumerate() {
                let (mut s, parts) = pool_session(theme);
                let (frame, lane) = (parts[0], parts[1]);
                let id = parts[slot];
                give(&mut s, id, how);
                run(&mut s, "shape.resize", json!({"id": frame, "x": 2.0, "y": 3.0, "width": 7.0, "height": 2.5}));
                run(&mut s, "swimlane.resize", json!({"id": lane, "size": 1.75}));
                run(&mut s, "swimlane.direction", json!({"id": frame, "direction": "right_to_left"}));
                run(&mut s, "shape.set_text", json!({"id": frame, "text": "Hiring"}));
                run(&mut s, "shape.set_text", json!({"id": lane, "text": "Sales"}));
                run(&mut s, "swimlane.insert", json!({"lane": lane, "label": "Ops"}));
                assert_whole(&s, id, &format!("{theme:?}, {how}, {part}"));
                check_session(&s).unwrap();
            }
        }
    }
}

#[test]
fn a_new_fill_mends_a_pool_whose_heading_and_body_were_both_filled() {
    for theme in [None, Some("tidepool")] {
        for how in ["dark", "white"] {
            for (slot, part) in ["pool", "lane"].into_iter().enumerate() {
                let (mut s, parts) = pool_session(theme);
                let id = parts[slot];
                for figure in 1..=2 {
                    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": format!("Geometry{figure}.NoFill"), "formula": "0"}));
                }
                give(&mut s, id, how);
                assert_whole(&s, id, &format!("{theme:?}, {how}, {part} after a new fill"));
                check_session(&s).unwrap();
            }
        }
    }
}

#[test]
fn a_filled_pool_and_lane_are_whole_in_each_saved_format() {
    for theme in [None, Some("tidepool")] {
        for name in ["whole.vsdx", "whole.odg", "whole.diacraft"] {
            for (slot, part) in ["pool", "lane"].into_iter().enumerate() {
                let (mut s, parts) = pool_session(theme);
                let id = parts[slot];
                give(&mut s, id, "dark");
                let dir = Dir::new();
                let path = dir.path(name);
                run(&mut s, "file.save_as", json!({"path": path}));
                let mut back = Session::isolated();
                run(&mut back, "file.open", json!({"path": path}));
                assert_whole(&back, id, &format!("{theme:?}, {name}, {part}"));
                check_session(&back).unwrap();
            }
        }
    }
}
