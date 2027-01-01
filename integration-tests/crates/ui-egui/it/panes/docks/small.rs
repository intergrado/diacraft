//! Panes at all four sides of a small window: the drawing keeps a place that can be used, and nothing lies over the ribbon or the status bar.

use std::time::Duration;

use egui::{Rect, pos2, vec2};
use serde_json::{Value, json};

use super::{SIDES, click_on, dock, drawing, drawn, open, overlap, rect_of, state};
use crate::edit::text::editing::{drag_tile_to, edit_window, shape_ids};
use crate::support::{Rest, Window, elements_named, move_to, run_command};

const PANES: [&str; 4] = ["size_position", "pan_zoom", "shape_data", "drawing_explorer"];

fn all_four(size: [f32; 2]) -> Window {
    let mut w = edit_window(size);
    for (pane, side) in PANES.into_iter().zip(SIDES) {
        dock(&mut w, pane, side);
    }
    w
}

/// What stands about the drawing: the panes that are drawn, the strips and the Shapes window.
fn about(w: &Window) -> Vec<(String, Rect)> {
    let panes = PANES.map(|pane| format!("pane.{pane}"));
    let strips = SIDES.map(|side| format!("panes.strip.{side}"));
    let names = panes.into_iter().chain(strips).chain(["shapes.pane".to_owned(), "shapes.strip".to_owned()]);
    names.filter_map(|name| w.state().element(&name).map(|e| e.rect).map(|rect| (name, rect))).collect()
}

fn ribbon_bottom(w: &Window) -> f32 {
    elements_named(w, "ribbon.").iter().chain(&elements_named(w, "tab.")).map(|(_, rect, _)| rect.bottom()).fold(0.0, f32::max)
}

fn status_top(w: &Window) -> f32 {
    elements_named(w, "status.").iter().map(|(_, rect, _)| rect.top()).fold(f32::INFINITY, f32::min)
}

#[test]
fn the_drawing_keeps_a_place_with_panes_at_all_four_sides() {
    for (size, least) in [([480.0, 360.0], vec2(140.0, 60.0)), ([800.0, 600.0], vec2(140.0, 100.0)), ([1280.0, 900.0], vec2(300.0, 180.0))] {
        let mut w = all_four(size);
        let page = drawing(&w);
        assert!(page.width() >= least.x && page.height() >= least.y, "{size:?}: {page:?}");
        for (name, rect) in about(&w) {
            assert!(!overlap(rect, page), "{size:?}: {name} {rect:?} over the page {page:?}");
            assert!(rect.top() >= ribbon_bottom(&w) - 1.0 && rect.bottom() <= status_top(&w) + 1.0, "{size:?}: {name} {rect:?}");
        }
        // Every pane can be reached: it stands in its dock, or its strip opens it.
        for (pane, side) in PANES.into_iter().zip(SIDES) {
            if !drawn(&w, &format!("pane.{pane}")) {
                // The one before folds when the pointer has left it.
                move_to(&mut w, pos2(size[0] / 2.0, 10.0));
                w.advance(Duration::from_millis(800));
                w.rest();
                click_on(&mut w, &format!("panes.strip.{pane}"));
                assert_eq!(state(&w, "paneUnfolded"), json!(pane), "{size:?} {side}");
                let (rect, screen) = (rect_of(&w, &format!("pane.{pane}")), w.ctx.content_rect());
                assert!(screen.contains_rect(rect) && rect.width() >= 100.0 && rect.height() >= 60.0, "{size:?}: {pane} {rect:?}");
                assert!(rect.top() >= ribbon_bottom(&w) - 1.0 && rect.bottom() <= status_top(&w) + 1.0, "{size:?}: {pane} {rect:?}");
            }
        }
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// Docks that fold because the window is small stand again when it is large, and nothing of what the person set has changed.
#[test]
fn docks_that_gave_way_come_back_with_the_room() {
    let mut w = all_four([1280.0, 900.0]);
    let before = (state(&w, "paneDocks"), state(&w, "paneAutoHide"));
    w.set_size(vec2(480.0, 360.0));
    w.rest();
    assert!(elements_named(&w, "panes.strip.").len() >= 4, "they fold");
    assert_eq!(state(&w, "paneAutoHide"), json!([]), "nobody chose AutoHide");
    w.set_size(vec2(1280.0, 900.0));
    w.rest();
    assert!(elements_named(&w, "panes.strip.").is_empty());
    assert_eq!((state(&w, "paneDocks"), state(&w, "paneAutoHide")), before);
    assert!(PANES.iter().all(|pane| drawn(&w, &format!("pane.{pane}"))));
}

/// The arrangements that a window had before there were docks at four sides never fold: a pane at the right beside the Shapes window, and the External Data window below.
#[test]
fn the_places_people_know_do_not_fold() {
    for size in [[480.0, 360.0], [420.0, 500.0], [640.0, 330.0]] {
        let mut w = edit_window(size);
        open(&mut w, "size_position");
        run_command(&mut w, "window.externalData", json!({"shown": true}));
        assert!(drawn(&w, "pane.size_position") && drawn(&w, "externaldata") && drawn(&w, "shapes.pane"), "{size:?}");
        assert!(elements_named(&w, "panes.strip.").is_empty(), "{size:?}");
        assert_eq!(state(&w, "paneUnfolded"), Value::Null);
    }
}

/// With a strip at every side a shape is still dropped on the page.
#[test]
fn a_shape_is_dropped_between_four_strips() {
    let mut w = edit_window([900.0, 700.0]);
    for (pane, side) in PANES.into_iter().zip(SIDES) {
        dock(&mut w, pane, side);
        run_command(&mut w, "window.paneAutoHide", json!({"pane": pane, "on": true}));
    }
    drag_tile_to(&mut w, "Rectangle", 5.0, 4.0);
    assert_eq!(shape_ids(&w).len(), 1);
}
