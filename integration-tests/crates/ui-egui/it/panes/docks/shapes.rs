//! The Shapes window at every side of the drawing: by its heading, its menu and the command, with its stencils beside its shapes above and below the drawing,
//! minimised there, and folded by AutoHide.

use std::time::Duration;

use egui::{Key, Modifiers, Rect, vec2};
use serde_json::{Value, json};

use super::{SIDES, SIZE, click_on, close_to, dock, drag_line, drawing, drawn, hold, inside_the_edge, let_go, overlap, rect_of, state};
use crate::edit::text::editing::{drag_tile_to, edit_window, key, shape_ids};
use crate::support::{Rest, Window, elements_named, input, move_to, run_command};

fn tiles(w: &Window) -> Vec<Rect> {
    elements_named(w, "shapes.tile.").into_iter().map(|(_, rect, _)| rect).collect()
}

/// The room of the pane, the drawing and the strip of a window whose Shapes window is anywhere.
fn whole(w: &Window) -> Rect {
    w.ctx.content_rect()
}

/// Docked at a side the window has the full height or the whole width, its search and its shapes, and a shape dragged out of it lands on the page.
#[test]
fn the_shapes_window_docks_at_every_side() {
    for side in SIDES {
        let mut w = edit_window(SIZE);
        let free = drawing(&w);
        dock(&mut w, "shapes", side);
        assert_eq!(state(&w, "shapesDock"), json!(side));
        let (pane, page) = (rect_of(&w, "shapes.pane"), drawing(&w));
        assert!(!overlap(pane, page) && whole(&w).contains_rect(pane), "{side}: {pane:?} {page:?}");
        if matches!(side, "left" | "right") {
            assert!(pane.height() > free.height(), "{side}: the full height");
        } else {
            assert!(pane.width() > free.width() + 200.0 && pane.height() < free.height() * 0.6, "{side}: the whole width: {pane:?}");
            // The titles at the left, and the shapes beside them.
            let titles = rect_of(&w, "shapes.titles");
            assert!(tiles(&w).iter().all(|tile| tile.left() >= titles.right() - 1.0), "{side}: {titles:?}");
            assert!(!drawn(&w, "shapes.divider"), "{side}: nothing to divide");
        }
        for part in ["shapes.title", "shapes.search", "shapes.more", "shapes.collapse"] {
            assert!(pane.expand(1.0).contains_rect(rect_of(&w, part)), "{side}: {part}");
        }
        drag_tile_to(&mut w, "Rectangle", 5.0, 5.0);
        assert_eq!(shape_ids(&w).len(), 1, "{side}: a shape dragged out of it is on the page");
        // Its edge at the drawing sizes it.
        let edge = rect_of(&w, "shapes.resize").center();
        let by = match side {
            "left" => vec2(40.0, 0.0),
            "right" => vec2(-40.0, 0.0),
            "top" => vec2(0.0, 40.0),
            _ => vec2(0.0, -40.0),
        };
        drag_line(&mut w, edge, by);
        let grown = rect_of(&w, "shapes.pane").size() - pane.size();
        assert!((grown - by.abs()).length() < 2.5, "{side}: {grown:?}");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// The heading is dragged as the title of a pane: held at an edge the window stands docked there, and Escape puts it back at the left.
#[test]
fn the_heading_docks_the_window_and_escape_puts_it_back() {
    let mut w = edit_window(SIZE);
    let before = rect_of(&w, "shapes.pane");
    for side in ["right", "top", "bottom"] {
        let to = inside_the_edge(&w, side, 10.0);
        hold(&mut w, "shapes.title", to);
        assert_eq!((state(&w, "shapesDock"), state(&w, "shapesFloating")), (json!(side), json!(false)), "{side}");
        assert!(drawn(&w, "panes.held"));
        key(&mut w, Key::Escape, Modifiers::NONE);
        let_go(&mut w, to);
        assert_eq!((state(&w, "shapesDock"), rect_of(&w, "shapes.pane")), (json!("left"), before), "{side}: Escape");
    }
    let to = inside_the_edge(&w, "right", 10.0);
    hold(&mut w, "shapes.title", to);
    let_go(&mut w, to);
    assert_eq!(state(&w, "shapesDock"), json!("right"));
    // It floats from there, and goes back there.
    run_command(&mut w, "window.paneFloat", json!({"pane": "shapes", "floating": true}));
    run_command(&mut w, "window.paneFloat", json!({"pane": "shapes", "floating": false}));
    assert_eq!((state(&w, "shapesDock"), state(&w, "shapesFloating")), (json!("right"), json!(false)));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A right click on the heading opens the menu of the window, with the sides and AutoHide.
#[test]
fn the_menu_of_the_heading_docks_the_window_and_hides_it() {
    let mut w = edit_window(SIZE);
    menu(&mut w);
    assert!(SIDES.iter().all(|side| drawn(&w, &format!("shapes.dockMenu.{side}"))), "a row for each side");
    click_on(&mut w, "shapes.dockMenu.top");
    assert_eq!(state(&w, "shapesDock"), json!("top"));
    menu(&mut w);
    click_on(&mut w, "shapes.dockMenu.autohide");
    assert_eq!(state(&w, "paneAutoHide"), json!(["shapes"]));
    assert!(drawn(&w, "panes.strip.shapes") && !drawn(&w, "shapes.pane"));
}

fn menu(w: &mut Window) {
    let at = rect_of(w, "shapes.title").center();
    for pressed in [true, false] {
        move_to(w, at);
        input(w, egui::Event::PointerButton { pos: at, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
    }
    w.rest();
}

/// Folded, the window opens from its strip, F6 goes to it, and a shape dragged out of it is on the page.
#[test]
fn the_folded_shapes_window_opens_and_gives_its_shapes() {
    let mut w = edit_window(SIZE);
    let wide = rect_of(&w, "shapes.pane").width();
    run_command(&mut w, "window.paneAutoHide", json!({"pane": "shapes", "on": true}));
    let strip = rect_of(&w, "panes.strip.shapes");
    assert!((strip.width() - 34.0).abs() < 0.6);
    key(&mut w, Key::F6, Modifiers::NONE);
    assert_eq!(state(&w, "paneUnfolded"), json!("shapes"));
    assert!(!state(&w, "shapesFocus").is_null(), "it has the keyboard");
    let pane = rect_of(&w, "shapes.pane");
    assert!(close_to(pane.width(), wide) && close_to(pane.left(), strip.right()), "as wide as it was: {pane:?}");
    drag_tile_to(&mut w, "Rectangle", 7.0, 5.0);
    assert_eq!(shape_ids(&w).len(), 1);
    // A press on the page folded nothing of the drawing, and the window goes when the pointer has left it.
    w.advance(Duration::from_millis(100));
    w.step();
    w.step();
    w.advance(Duration::from_millis(800));
    for _ in 0..3 {
        w.step();
    }
    assert_eq!(state(&w, "paneUnfolded"), Value::Null);
    run_command(&mut w, "window.shapes", json!({"shown": true}));
    assert_eq!(state(&w, "paneUnfolded"), json!("shapes"), "View, Task Panes, Shapes shows it");
    run_command(&mut w, "window.shapes", json!({"shown": false}));
    assert_eq!(
        (state(&w, "shapesCollapsed"), state(&w, "paneAutoHide")),
        (json!(true), json!([])),
        "minimised is another way to have it out of the way"
    );
    assert_eq!(w.state().ui_panics(), 0);
}

/// Minimised above or below the drawing the strip lies level, with the shapes side by side.
#[test]
fn the_minimised_strip_lies_along_its_side() {
    for side in SIDES {
        let mut w = edit_window(SIZE);
        dock(&mut w, "shapes", side);
        click_on(&mut w, "shapes.collapse");
        let (strip, page) = (rect_of(&w, "shapes.strip"), drawing(&w));
        assert!(!overlap(strip, page), "{side}");
        let tiles: Vec<Rect> = tiles(&w).into_iter().filter(|tile| strip.contains(tile.center())).collect();
        assert!(tiles.len() > 3, "{side}: {tiles:?}");
        if matches!(side, "left" | "right") {
            assert!(strip.height() > strip.width() && tiles.iter().all(|t| close_to(t.left(), tiles[0].left())), "{side}: one column");
        } else {
            assert!(strip.width() > strip.height() && tiles.iter().all(|t| close_to(t.top(), tiles[0].top())), "{side}: one row");
            let icon = rect_of(&w, "shapes.stripMore");
            assert!(tiles.iter().all(|t| t.left() >= icon.right()), "{side}: after More Shapes");
        }
        drag_tile_to(&mut w, "Rectangle", 5.0, 5.0);
        assert_eq!(shape_ids(&w).len(), 1, "{side}");
        click_on(&mut w, "shapes.expand");
        assert_eq!(state(&w, "shapesDock"), json!(side));
        assert!(drawn(&w, "shapes.pane"), "{side}");
        assert_eq!(w.state().ui_panics(), 0);
    }
}
