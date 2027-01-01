//! The Shapes window in a window of its own outside the program's (`inner_window/outside.rs`): sent out and brought back, its masters dragged from there to the page, and its keys.

use egui::{Event, Key, Modifiers, Pos2, ViewportCommand, pos2, vec2};
use serde_json::{Value, json};

use crate::edit::text::editing::{at, drag_tile_to, edit_window, frame_of, key, shape_ids};
use crate::files::saving::ctrl;
use crate::support::pretended_desktop::Desktop;
use crate::support::{Rest, Window, commands, drag, run_command};

const PANE: &str = "shapes";

/// A window on a drawing, and the Shapes window in a window of its own beside it, on a screen of `scale` pixels to a point.
fn shapes_outside(scale: f32) -> (Window, Desktop) {
    let mut w = edit_window([1280.0, 900.0]);
    let desktop = Desktop::under(&mut w, Some(pos2(100.0, 50.0)));
    desktop.open_at_scale(scale);
    run_command(&mut w, "window.paneFloat", json!({"pane": PANE, "outside": true, "x": 1400.0, "y": 20.0, "width": 300.0, "height": 700.0}));
    assert!(desktop.shows(&w, PANE));
    (w, desktop)
}

fn state(w: &Window, name: &str) -> Value {
    w.state().window_state()[name].clone()
}

fn tile(w: &Window, name: &str) -> Pos2 {
    let element = w.state().element(&format!("shapes.tile.{name}")).expect("the tile is drawn");
    assert_eq!(element.window, Some(PANE));
    element.rect.center()
}

#[test]
fn the_shapes_window_goes_out_and_comes_back() {
    let (mut w, desktop) = shapes_outside(1.0);
    assert_eq!(state(&w, "shapesFloating"), json!(true));
    assert_eq!(state(&w, "shapesOutside"), json!({"x": 1400.0, "y": 20.0, "width": 300.0, "height": 700.0}));
    assert_eq!(state(&w, "paneFloating"), json!([]), "it is no task pane");
    assert_eq!(desktop.title(PANE), "Shapes - DiaCraft");
    // Dragged back over the program's window it floats there.
    desktop.take_title(&mut w, PANE);
    assert!(desktop.asked(PANE).contains(&ViewportCommand::StartDrag));
    desktop.carry(&mut w, PANE, pos2(400.0, 150.0));
    desktop.input(&mut w, PANE, Event::PointerMoved(pos2(60.0, 14.0)));
    w.rest();
    assert!(!desktop.shows(&w, PANE) && state(&w, "shapesOutside").is_null() && state(&w, "shapesFloating") == json!(true));
    let title = w.state().element("shapes.title").expect("the heading is drawn").clone();
    assert!(title.window.is_none());
    // Let go beyond the edge by its heading, it is out again; the desktop's Close leaves the strip in the program's window.
    drag(&mut w, title.rect.center(), vec2(1200.0, 0.0));
    w.rest();
    assert!(desktop.shows(&w, PANE));
    desktop.close(&mut w, PANE);
    assert!(!desktop.shows(&w, PANE) && state(&w, "shapesCollapsed") == json!(true));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_menu_of_the_shapes_window_brings_it_back() {
    let (mut w, desktop) = shapes_outside(1.0);
    desktop.click_on(&mut w, PANE, "shapes.tile.Rectangle");
    desktop.key(&mut w, PANE, Key::Space, Modifiers::ALT);
    desktop.click_on(&mut w, PANE, "shapes.paneMenu.outside");
    assert!(!desktop.shows(&w, PANE) && state(&w, "shapesFloating") == json!(true));
}

/// A master dragged from the window outside lands where one dragged from the docked window does, whatever the scale of the other screen.
#[test]
fn a_master_dragged_from_outside_lands_on_the_page() {
    let mut docked = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut docked, "Rectangle", 4.0, 5.0);
    let wanted = frame_of(&docked, shape_ids(&docked)[0]);
    for scale in [1.0, 2.0] {
        let (mut w, desktop) = shapes_outside(scale);
        let (from, to) = (tile(&w, "Rectangle"), at(&w, 4.0, 5.0));
        desktop.drag_to_the_program(&mut w, PANE, from, to);
        let ids = shape_ids(&w);
        assert_eq!(ids.len(), 1, "at scale {scale}");
        let frame = frame_of(&w, ids[0]);
        assert!((frame.0 - wanted.0).abs() < 0.02 && (frame.1 - wanted.1).abs() < 0.02, "at scale {scale}: {frame:?}, not {wanted:?}");
        assert_eq!(state(&w, "selection"), json!(ids), "the new shape is selected");
        // The shortcuts of the window outside are the drawing's.
        desktop.key(&mut w, PANE, Key::Z, ctrl());
        assert!(shape_ids(&w).is_empty());
        assert_eq!(w.state().ui_panics(), 0);
    }
}

#[test]
fn the_pointer_says_where_a_master_from_outside_lands() {
    let (mut w, desktop) = shapes_outside(1.0);
    let (from, page) = (tile(&w, "Rectangle"), at(&w, 4.0, 5.0));
    desktop.hold_over_the_program(&mut w, PANE, from, page);
    assert_eq!(desktop.cursor(PANE), egui::CursorIcon::Copy, "over the page");
    let ribbon = pos2(600.0, 40.0);
    let over = desktop.hold_on(&mut w, PANE, ribbon);
    assert_eq!(desktop.cursor(PANE), egui::CursorIcon::NoDrop, "over the ribbon");
    desktop.button(&mut w, PANE, over, false);
    w.rest();
    assert!(shape_ids(&w).is_empty(), "let go there it lands nowhere");
}

#[test]
fn escape_calls_off_a_master_from_outside() {
    let (mut w, desktop) = shapes_outside(1.0);
    let (from, page) = (tile(&w, "Rectangle"), at(&w, 4.0, 5.0));
    let to = desktop.hold_over_the_program(&mut w, PANE, from, page);
    desktop.input(&mut w, PANE, Event::Key { key: Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE });
    w.step();
    desktop.button(&mut w, PANE, to, false);
    w.rest();
    assert!(shape_ids(&w).is_empty());
}

#[test]
fn a_master_let_go_on_the_window_outside_goes_nowhere() {
    let mut w = edit_window([1280.0, 900.0]);
    let desktop = Desktop::under(&mut w, Some(pos2(100.0, 50.0)));
    // Over the page: what is under the window is none of the master's business.
    run_command(&mut w, "window.paneFloat", json!({"pane": PANE, "outside": true, "x": 500.0, "y": 300.0, "width": 300.0, "height": 700.0}));
    let heading = w.state().element("shapes.title").expect("the heading is drawn").rect.center();
    for to in [heading, pos2(150.0, 690.0)] {
        let from = tile(&w, "Rectangle");
        for _ in 0..3 {
            desktop.input(&mut w, PANE, Event::PointerMoved(from));
        }
        desktop.button(&mut w, PANE, from, true);
        desktop.input(&mut w, PANE, Event::PointerMoved(from.lerp(to, 0.5)));
        desktop.input(&mut w, PANE, Event::PointerMoved(to));
        desktop.button(&mut w, PANE, to, false);
        w.rest();
        assert!(shape_ids(&w).is_empty(), "let go at {to:?}");
    }
}

#[test]
fn the_keys_of_the_gallery_and_the_search_box_outside_are_their_own() {
    let (mut w, desktop) = shapes_outside(1.0);
    drag_from(&mut w, &desktop, 4.0, 5.0);
    let id = shape_ids(&w)[0];
    let before = frame_of(&w, id);
    // In the gallery the arrows go from master to master, and Ctrl+Enter inserts the one chosen.
    desktop.click_on(&mut w, PANE, "shapes.tile.Rectangle");
    desktop.key(&mut w, PANE, Key::ArrowRight, Modifiers::NONE);
    desktop.key(&mut w, PANE, Key::Delete, Modifiers::NONE);
    assert_eq!((shape_ids(&w), frame_of(&w, id)), (vec![id], before), "the shape is neither moved nor deleted");
    assert!(state(&w, "shapesFocus").as_str().is_some_and(|focus| focus.starts_with("tile:")), "{}", state(&w, "shapesFocus"));
    // In the search box the letters are the box's, and Escape leaves it.
    desktop.click_on(&mut w, PANE, "shapes.filter");
    desktop.text(&mut w, PANE, "circ");
    assert_eq!(state(&w, "shapeFilter"), json!("circ"));
    desktop.key(&mut w, PANE, Key::Backspace, Modifiers::NONE);
    assert_eq!((state(&w, "shapeFilter"), shape_ids(&w)), (json!("cir"), vec![id]));
    // With the program's window in front its keys are the drawing's.
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    let canvas = at(&w, 4.0, 5.0);
    crate::support::click(&mut w, canvas);
    w.rest();
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(shape_ids(&w).is_empty());
}

#[test]
fn f6_goes_to_the_shapes_window_outside_and_leaves_it() {
    let (mut w, desktop) = shapes_outside(1.0);
    desktop.asked(PANE);
    key(&mut w, Key::F6, Modifiers::NONE);
    assert!(desktop.asked(PANE).contains(&ViewportCommand::Focus));
    assert_eq!(state(&w, "shapesFocus"), json!("collapse"), "at its top");
    let mut seen = Vec::new();
    for pressed in [true, false] {
        desktop.input(&mut w, PANE, Event::Key { key: Key::F6, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE });
        seen.extend(commands(&w));
    }
    w.step();
    seen.extend(commands(&w));
    assert!(seen.contains(&ViewportCommand::Focus), "with no pane open it goes back to the drawing: {seen:?}");
    w.rest();
    assert_eq!(state(&w, "shapesFocus"), Value::Null);
}

/// Drags the Rectangle from the window outside to the page point (x, y).
fn drag_from(w: &mut Window, desktop: &Desktop, x: f64, y: f64) {
    let (from, to) = (tile(w, "Rectangle"), at(w, x, y));
    desktop.drag_to_the_program(w, PANE, from, to);
    assert_eq!(shape_ids(w).len(), 1);
}
