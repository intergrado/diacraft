//! The selection handles of a window that is not in front, painted in its tile.

use diacraft_ui_egui::theme::{Tokens, select};
use egui::{Color32, Pos2, Shape};
use serde_json::json;

use super::side_by_side::tile;
use super::strip::{new_view, state};
use crate::support::{Rest, Window, drawing_window, run_command};

const SIZE: [f32; 2] = [1200.0, 800.0];

fn drop_at(w: &mut Window, master: &str, x: f64, y: f64) -> u32 {
    let made = w.state_mut().execute("shape.drop", &json!({"master": master, "page": 1, "x": x, "y": y})).unwrap();
    w.rest();
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

fn select(w: &mut Window, ids: &[u32]) {
    run_command(w, "edit.select", json!({"ids": ids}));
}

fn size(w: &mut Window, id: u32, width: f64, height: f64) {
    run_command(w, "shape.size", json!({"ids": [id], "width": width, "height": height, "page": 1}));
}

fn arrange(w: &mut Window) {
    run_command(w, "window.arrangeAll", json!({}));
}

fn collect(shape: &Shape, into: &mut Vec<Shape>) {
    match shape {
        Shape::Vec(list) => list.iter().for_each(|shape| collect(shape, into)),
        other => into.push(other.clone()),
    }
}

/// The shapes the last frame painted in the tile of the window `view`.
fn shapes_in(w: &Window, view: u64) -> Vec<Shape> {
    let room = tile(w, view);
    let mut out = Vec::new();
    for clipped in &w.output().shapes {
        if room.contains_rect(clipped.clip_rect) && clipped.clip_rect.is_positive() {
            collect(&clipped.shape, &mut out);
        }
    }
    out
}

fn handles_in(shapes: &[Shape]) -> Vec<Pos2> {
    let t = Tokens::light();
    shapes
        .iter()
        .filter_map(|shape| match shape {
            Shape::Circle(c) if c.fill == t.handle_fill && c.stroke.color == t.select_box => Some(c.center),
            _ => None,
        })
        .collect()
}

fn rotation_stems_in(shapes: &[Shape]) -> usize {
    let t = Tokens::light();
    shapes
        .iter()
        .filter(|shape| {
            matches!(shape, Shape::LineSegment { stroke, .. } if stroke.color == t.select_box && (stroke.width - select::ROTATE_STEM).abs() < 1e-3)
        })
        .count()
}

fn boxes_in(shapes: &[Shape]) -> usize {
    let t = Tokens::light();
    shapes
        .iter()
        .filter(|shape| {
            matches!(
                shape,
                Shape::Rect(r) if r.fill == Color32::TRANSPARENT && r.stroke.color == t.select_box && (r.stroke.width - select::BOX_LINE).abs() < 1e-3
            )
        })
        .count()
}

fn end_squares_in(shapes: &[Shape]) -> usize {
    let t = Tokens::light();
    shapes
        .iter()
        .filter(|shape| {
            matches!(
                shape,
                Shape::Rect(r) if r.stroke.color == t.select_box && r.rect.width() < select::HANDLE && r.rect.height() < select::HANDLE
            )
        })
        .count()
}

fn lock_bars_in(shapes: &[Shape]) -> Vec<[Pos2; 2]> {
    let t = Tokens::light();
    shapes
        .iter()
        .filter_map(|shape| match shape {
            Shape::LineSegment { points, stroke }
                if stroke.color == t.select_box
                    && (stroke.width - select::BOX_LINE).abs() < 1e-3
                    && (points[0].x - points[1].x).abs() > 0.1
                    && (points[0].y - points[1].y).abs() > 0.1 =>
            {
                Some(*points)
            }
            _ => None,
        })
        .collect()
}

fn control_faces_in(shapes: &[Shape]) -> usize {
    let t = Tokens::light();
    shapes.iter().filter(|shape| matches!(shape, Shape::Path(p) if p.fill == t.control_handle)).count()
}

/// Two windows side by side, each with its own shape selected, the second in front.
fn two_selected() -> (Window, u32, u32) {
    let mut w = drawing_window(SIZE);
    let first = drop_at(&mut w, "rectangle", 3.0, 4.0);
    let second = drop_at(&mut w, "ellipse", 6.0, 4.0);
    size(&mut w, first, 2.0, 1.5);
    size(&mut w, second, 2.0, 1.5);
    select(&mut w, &[first]);
    new_view(&mut w);
    select(&mut w, &[second]);
    arrange(&mut w);
    assert_eq!(state(&w)["views"]["active"], 2, "the second window is in front");
    (w, first, second)
}

/// A shape selected in the window behind shows its eight handles and its rotation handle, as the shape selected in the window in front does.
#[test]
fn a_shape_selected_in_a_window_behind_shows_its_eight_handles() {
    let (w, _, _) = two_selected();
    let behind = shapes_in(&w, 1);
    assert_eq!(handles_in(&behind).len(), 8, "the shape selected behind shows eight handles: {:?}", handles_in(&behind));
    assert_eq!(rotation_stems_in(&behind), 1, "and its rotation handle");
    assert_eq!(handles_in(&shapes_in(&w, 2)).len(), 8, "the window in front shows its own eight handles");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A line selected in the window behind shows its two ends.
#[test]
fn a_line_selected_in_a_window_behind_shows_its_two_ends() {
    let mut w = drawing_window(SIZE);
    let drawn = w.state_mut().execute("shape.draw", &json!({"page": 1, "tool": "line", "points": [[2.5, 3.5], [5.0, 5.0]]})).unwrap();
    let line = u32::try_from(drawn["id"].as_u64().unwrap()).unwrap();
    w.rest();
    let other = drop_at(&mut w, "ellipse", 6.0, 4.0);
    select(&mut w, &[line]);
    new_view(&mut w);
    select(&mut w, &[other]);
    arrange(&mut w);
    let behind = shapes_in(&w, 1);
    assert_eq!(end_squares_in(&behind), 2, "the line selected behind shows two end marks: {:?}", end_squares_in(&behind));
    assert_eq!(handles_in(&behind).len(), 0, "and no sizing handle");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Three shapes selected in the window behind show their combined box, its eight handles and its rotation handle.
#[test]
fn three_shapes_selected_in_a_window_behind_show_their_box_and_handles() {
    let mut w = drawing_window(SIZE);
    let first = drop_at(&mut w, "rectangle", 2.0, 3.5);
    let second = drop_at(&mut w, "ellipse", 4.0, 3.5);
    let third = drop_at(&mut w, "rectangle", 6.0, 3.5);
    select(&mut w, &[first, second, third]);
    new_view(&mut w);
    select(&mut w, &[third]);
    arrange(&mut w);
    let behind = shapes_in(&w, 1);
    assert_eq!(handles_in(&behind).len(), 8, "the combined box shows eight handles: {:?}", handles_in(&behind));
    assert_eq!(boxes_in(&behind), 1, "the combined box is painted");
    assert_eq!(rotation_stems_in(&behind), 1, "and its rotation handle");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Nothing selected in the window behind shows no handles, while the window in front keeps those of its own selection.
#[test]
fn nothing_selected_in_a_window_behind_shows_no_handles() {
    let mut w = drawing_window(SIZE);
    let _shape = drop_at(&mut w, "rectangle", 3.0, 4.0);
    let other = drop_at(&mut w, "ellipse", 6.0, 4.0);
    size(&mut w, other, 2.0, 1.5);
    select(&mut w, &[]);
    new_view(&mut w);
    select(&mut w, &[other]);
    arrange(&mut w);
    let behind = shapes_in(&w, 1);
    assert_eq!(handles_in(&behind).len(), 0, "nothing selected behind: no handles");
    assert_eq!(boxes_in(&behind), 0, "and no box");
    assert_eq!(handles_in(&shapes_in(&w, 2)).len(), 8, "the window in front keeps its handles");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Bringing either window to the front and then the other back leaves the handles of both selections painted.
#[test]
fn bringing_each_window_to_the_front_and_back_keeps_the_handles_of_both_selections() {
    let (mut w, _, _) = two_selected();
    for active in [1_u64, 2, 1, 2] {
        run_command(&mut w, "window.showView", json!({"view": active}));
        assert_eq!(state(&w)["views"]["active"].as_u64(), Some(active));
        let behind = if active == 1 { 2 } else { 1 };
        assert_eq!(handles_in(&shapes_in(&w, behind)).len(), 8, "window {behind} behind shows its eight handles");
        assert_eq!(handles_in(&shapes_in(&w, active)).len(), 8, "window {active} in front shows its eight handles");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// A protected shape selected in the window behind shows the lock marks through its held handles.
#[test]
fn a_protected_shape_in_a_window_behind_shows_its_lock_marks() {
    let mut w = drawing_window(SIZE);
    let locked = drop_at(&mut w, "rectangle", 3.0, 4.0);
    let other = drop_at(&mut w, "ellipse", 6.0, 4.0);
    size(&mut w, locked, 2.0, 1.5);
    size(&mut w, other, 2.0, 1.5);
    w.state_mut().execute("shape.protect", &json!({"ids": [locked], "locks": {"width": true}})).unwrap();
    w.rest();
    select(&mut w, &[locked]);
    new_view(&mut w);
    select(&mut w, &[other]);
    arrange(&mut w);
    let bars = lock_bars_in(&shapes_in(&w, 1));
    assert_eq!(bars.len(), 6, "the width lock marks six handles behind: {bars:?}");
    for bar in &bars {
        assert!(bar[0].x < bar[1].x && bar[0].y > bar[1].y, "from lower left to upper right: {bar:?}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// A control handle of the shape selected in the window behind is painted there too.
#[test]
fn a_control_handle_of_a_shape_selected_behind_is_painted() {
    let mut w = drawing_window(SIZE);
    let shaped = drop_at(&mut w, "rectangle", 3.0, 4.0);
    let other = drop_at(&mut w, "ellipse", 6.0, 4.0);
    size(&mut w, shaped, 2.0, 1.5);
    size(&mut w, other, 2.0, 1.5);
    w.state_mut().execute("sheet.add_section", &json!({"id": shaped, "section": "Controls"})).unwrap();
    w.state_mut()
        .execute(
            "sheet.set_cells",
            &json!({"id": shaped, "writes": [{"cell": "Controls.Row_1.X", "formula": "Width*0.25"}, {"cell": "Controls.Row_1.Y", "formula": "Height*0.5"}]}),
        )
        .unwrap();
    w.rest();
    select(&mut w, &[shaped]);
    new_view(&mut w);
    select(&mut w, &[other]);
    arrange(&mut w);
    assert_eq!(control_faces_in(&shapes_in(&w, 1)), 1, "one yellow control handle is painted behind");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A window behind that shows one group alone shows the handles of its selected member too.
#[test]
fn a_group_window_behind_shows_the_handles_of_its_selected_member() {
    let mut w = drawing_window(SIZE);
    let first = drop_at(&mut w, "rectangle", 2.5, 4.0);
    let second = drop_at(&mut w, "ellipse", 5.5, 4.0);
    size(&mut w, first, 2.0, 1.5);
    size(&mut w, second, 2.0, 1.5);
    let made = w.state_mut().execute("shape.group", &json!({"ids": [first, second], "page": 1})).unwrap();
    let group = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    w.rest();
    let opened = w.state_mut().execute("window.openGroup", &json!({"id": group, "page": 1})).unwrap();
    let group_view = opened["view"].as_u64().unwrap();
    w.rest();
    select(&mut w, &[first]);
    new_view(&mut w);
    arrange(&mut w);
    assert_eq!(handles_in(&shapes_in(&w, group_view)).len(), 8, "the member selected in the group window behind shows eight handles");
    assert_eq!(w.state().ui_panics(), 0);
}
