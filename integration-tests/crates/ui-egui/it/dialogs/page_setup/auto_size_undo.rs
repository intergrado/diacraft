//! An Undo or a Redo that takes a sheet back, or brings it again, at the left or the lower edge of a page carries the views of the page with the drawing: what
//! did not change stays where it was on the screen.

use egui::Pos2;
use serde_json::json;

use crate::edit::text::editing::{at, frame_of};
use crate::support::{Rest, Window, drawing_window, run_command};

const SIZE: [f32; 2] = [900.0, 600.0];

/// Where the middle of shape `id` of page 1 is drawn in the view in front, and its `x` on the page.
fn seen(w: &Window, id: u32) -> (Pos2, f64) {
    let (x, y, width, height) = frame_of(w, id);
    (at(w, x + width / 2.0, y + height / 2.0), x + width / 2.0)
}

fn drop_on(w: &mut Window, page: u32, x: f64, y: f64) -> u32 {
    let made = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": x, "y": y})).unwrap();
    w.rest();
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

/// A window at 100% on a drawing whose first page has Auto Size on, says that its paper is held sideways, and holds a rectangle on its one sheet. → the window, the page and the rectangle.
fn sheet_window() -> (Window, u32, u32) {
    let mut w = drawing_window(SIZE);
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    run_command(&mut w, "sheet.set_cell", json!({"page": page, "cell": "PrintPageOrientation", "formula": "2"}));
    run_command(&mut w, "page.auto_size", json!({"on": true}));
    let stays = drop_on(&mut w, page, 6.0, 4.0);
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    (w, page, stays)
}

#[track_caller]
fn stands(w: &Window, stays: u32, was: Pos2, what: &str) {
    let (now, _) = seen(w, stays);
    assert!((now - was).length() < 0.5, "{what}: the shape stayed where it was on the screen: {was:?} {now:?}");
}

#[test]
fn an_undo_and_a_redo_of_a_sheet_at_the_left_or_the_lower_edge_carry_both_views_of_the_page() {
    for (x, y) in [(-2.0, 4.0), (6.0, -2.0)] {
        let (mut w, page, stays) = sheet_window();
        run_command(&mut w, "window.newView", json!({}));
        run_command(&mut w, "view.pan", json!({"dx": 60.0, "dy": 35.0}));
        run_command(&mut w, "window.showView", json!({"view": 1}));
        let (one, _) = seen(&w, stays);
        run_command(&mut w, "window.showView", json!({"view": 2}));
        let (two, _) = seen(&w, stays);
        let before = frame_of(&w, stays);
        drop_on(&mut w, page, x, y);
        let grown = frame_of(&w, stays);
        assert!(grown.0 > before.0 + 1.0 || grown.1 > before.1 + 1.0, "({x}, {y}): the growth carried the drawing: {before:?} {grown:?}");
        for command in ["edit.undo", "edit.redo"] {
            run_command(&mut w, command, json!({}));
            for (view, was) in [(2, two), (1, one)] {
                run_command(&mut w, "window.showView", json!({"view": view}));
                stands(&w, stays, was, &format!("{command} of ({x}, {y}), view {view}"));
            }
            run_command(&mut w, "window.showView", json!({"view": 2}));
        }
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// Two steps that each grew the page and moved a shape are taken back by one command while another page is on view. (Going to that page is a step of its own, the newest, so it goes back and comes
/// again with them.)
#[test]
fn several_steps_undone_at_once_with_another_page_on_view_leave_the_drawing_where_it_was() {
    let (mut w, page, stays) = sheet_window();
    let goes = drop_on(&mut w, page, 5.0, 3.0);
    run_command(&mut w, "page.add", json!({}));
    let other = w.state().session().document().unwrap().pages.get(1).unwrap().id;
    run_command(&mut w, "page.select", json!({"id": page}));
    let (was, start) = seen(&w, stays);
    for (dx, dy) in [(-9.0, 0.0), (0.0, -6.0)] {
        run_command(&mut w, "shape.move", json!({"ids": [goes], "dx": dx, "dy": dy, "page": page}));
    }
    assert!(seen(&w, stays).1 > start + 1.0, "the page grew on its left");
    run_command(&mut w, "page.select", json!({"id": other}));
    for round in ["the first Undo", "the Undo after a Redo"] {
        run_command(&mut w, "edit.undo", json!({"steps": 3}));
        stands(&w, stays, was, round);
        run_command(&mut w, "edit.redo", json!({"steps": 3}));
    }
    run_command(&mut w, "page.select", json!({"id": page}));
    stands(&w, stays, was, "the last Redo");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A sheet at the right or the top carries nothing, and an Undo of it moves no view (a guard: it passed before too).
#[test]
fn an_undo_of_a_sheet_at_the_right_or_the_top_moves_no_view() {
    let (mut w, page, stays) = sheet_window();
    let (was, _) = seen(&w, stays);
    drop_on(&mut w, page, 14.0, 4.0);
    drop_on(&mut w, page, 6.0, 10.0);
    stands(&w, stays, was, "grown");
    run_command(&mut w, "edit.undo", json!({"steps": 2}));
    stands(&w, stays, was, "undone");
}
