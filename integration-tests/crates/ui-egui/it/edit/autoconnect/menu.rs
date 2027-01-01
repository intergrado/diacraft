//! Auto Connect in the right-click menu of a shape: its place after Paste and the copies for other programs, its four sides, when it is there and what its rows do.

use diacraft_ui_egui::ribbon::spec::{CANVAS_MENU, CONNECTOR_MENU, EMPTY_CANVAS_MENU, Kind, LANE_MENU, PHASE_MENU};
use egui::{Event, Key, Modifiers, Pos2};
use serde_json::json;

use crate::edit::autoconnect::autoconnect::{glued, rectangle_at};
use crate::edit::text::editing::{at, edit_window, frame_of, key, shape_ids};
use crate::support::{Rest, Window, click, move_to, run_command};

fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

fn right_click_at(w: &mut Window, x: f64, y: f64) {
    let pos = at(w, x, y);
    right_click(w, pos);
}

fn click_row(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

fn row_y(w: &Window, name: &str) -> f32 {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center().y
}

fn is_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn open_auto_connect(w: &mut Window, x: f64, y: f64) {
    let on_shape = at(w, x, y);
    right_click(w, on_shape);
    assert!(w.state().element("menu.CanvasAutoConnect").is_some(), "Auto Connect is a row of the shape's menu");
    click_row(w, "menu.CanvasAutoConnect");
    for name in ["menu.CanvasAutoConnectLeft", "menu.CanvasAutoConnectRight", "menu.CanvasAutoConnectTop", "menu.CanvasAutoConnectBottom"] {
        assert!(w.state().element(name).is_some(), "{name} is a row of the Auto Connect submenu");
    }
}

/// The table and the other drawing menus: Auto Connect follows Paste and the three copies for other programs, its four sides run `connector.autoconnect`, and no other menu has it.
#[test]
fn the_auto_connect_rows_follow_the_clipboard_rows_and_no_other_menu_has_them() {
    let ids: Vec<&str> = CANVAS_MENU.iter().map(|c| c.id).collect();
    let paste = ids.iter().position(|id| *id == "CanvasPaste").unwrap_or_else(|| panic!("CANVAS_MENU has no Paste"));
    let after = ["CanvasCopyDrawio", "CanvasCopyExcalidraw", "CanvasCopyMermaid", "CanvasAutoConnect"];
    assert_eq!(ids.get(paste + 1..paste + 5), Some(after.as_slice()), "Auto Connect follows the clipboard's rows: {ids:?}");
    let auto = &CANVAS_MENU[paste + 4];
    assert_eq!((auto.label, auto.kind), ("Auto Connect", Kind::Menu));
    let rows: Vec<(&str, &str, Option<&str>, &str)> = auto.items.iter().map(|c| (c.id, c.label, c.command, c.args)).collect();
    assert_eq!(
        rows,
        [
            ("CanvasAutoConnectLeft", "Left", Some("connector.autoconnect"), r#"{"direction":"left"}"#),
            ("CanvasAutoConnectRight", "Right", Some("connector.autoconnect"), r#"{"direction":"right"}"#),
            ("CanvasAutoConnectTop", "Top", Some("connector.autoconnect"), r#"{"direction":"up"}"#),
            ("CanvasAutoConnectBottom", "Bottom", Some("connector.autoconnect"), r#"{"direction":"down"}"#),
        ]
    );
    for (name, menu) in
        [("LANE_MENU", LANE_MENU), ("PHASE_MENU", PHASE_MENU), ("CONNECTOR_MENU", CONNECTOR_MENU), ("EMPTY_CANVAS_MENU", EMPTY_CANVAS_MENU)]
    {
        assert!(!menu.iter().any(|c| c.id == "CanvasAutoConnect"), "{name} has no Auto Connect");
    }
}

/// A rectangle with View AutoConnect ticked shows Auto Connect between Paste and Duplicate, with the four sides in order; cleared, or with the program-wide box clear, it has none.
#[test]
fn the_shape_menu_shows_auto_connect_after_paste_while_the_box_is_ticked() {
    let mut w = edit_window([1280.0, 900.0]);
    rectangle_at(&mut w, 4.0, 4.0);
    w.rest();
    run_command(&mut w, "view.autoConnect", json!({"on": true}));
    open_auto_connect(&mut w, 4.0, 4.0);
    let paste = row_y(&w, "menu.CanvasPaste");
    let auto = row_y(&w, "menu.CanvasAutoConnect");
    let duplicate = row_y(&w, "menu.CanvasDuplicate");
    assert!(paste < auto && auto < duplicate, "Auto Connect is drawn between Paste and Duplicate: {paste} {auto} {duplicate}");
    let ys: Vec<f32> = ["menu.CanvasAutoConnectLeft", "menu.CanvasAutoConnectRight", "menu.CanvasAutoConnectTop", "menu.CanvasAutoConnectBottom"]
        .iter()
        .map(|name| row_y(&w, name))
        .collect();
    assert!(ys.windows(2).all(|pair| pair[0] < pair[1]), "Left, Right, Top and Bottom are in order: {ys:?}");
    for name in [
        "menu.CanvasAutoConnect",
        "menu.CanvasAutoConnectLeft",
        "menu.CanvasAutoConnectRight",
        "menu.CanvasAutoConnectTop",
        "menu.CanvasAutoConnectBottom",
    ] {
        assert!(is_enabled(&w, name), "{name} is live");
    }
    for _ in 0..2 {
        key(&mut w, Key::Escape, Modifiers::NONE);
    }

    run_command(&mut w, "view.autoConnect", json!({"on": false}));
    right_click_at(&mut w, 4.0, 4.0);
    assert!(w.state().element("menu.CanvasPaste").is_some(), "the shape's menu is open");
    assert!(w.state().element("menu.CanvasAutoConnect").is_none(), "no Auto Connect with the drawing's box clear");
    key(&mut w, Key::Escape, Modifiers::NONE);

    run_command(&mut w, "view.autoConnect", json!({"on": true}));
    run_command(&mut w, "window.enableAutoConnect", json!({"on": false}));
    right_click_at(&mut w, 4.0, 4.0);
    assert!(w.state().element("menu.CanvasPaste").is_some(), "the shape's menu is open");
    assert!(w.state().element("menu.CanvasAutoConnect").is_none(), "no Auto Connect with the program-wide box clear");
}

/// Right in the Auto Connect menu makes the copy Alt+Right makes, joined to the shape and selected, in one undo step.
#[test]
fn right_in_the_auto_connect_menu_makes_the_copy_alt_right_makes() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = rectangle_at(&mut w, 4.0, 4.0);
    w.rest();
    let revision = w.state().session().revision();
    let steps = w.state().session().history().unwrap().undo_len();
    open_auto_connect(&mut w, 4.0, 4.0);
    click_row(&mut w, "menu.CanvasAutoConnectRight");
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 3, "the copy and its connector: {ids:?}");
    let (copy, connector) = (ids[1], ids[2]);
    assert_eq!(glued(&w, connector), (Some(a), Some(copy)), "the copy is joined to the shape");
    assert_eq!(w.state().selection(), [copy], "the new shape is selected");
    assert_eq!(w.state().session().revision(), revision + 1, "one command, one undo step");
    assert_eq!(w.state().session().history().unwrap().undo_len(), steps + 1, "one step of Undo");
    let alt_frame = {
        let mut other = edit_window([1280.0, 900.0]);
        let b = rectangle_at(&mut other, 4.0, 4.0);
        other.state_mut().select(&[b]);
        other.rest();
        key(&mut other, Key::ArrowRight, Modifiers::ALT);
        let made = shape_ids(&other);
        assert_eq!(made.len(), 3, "Alt+Right makes a copy and a connector: {made:?}");
        frame_of(&other, made[1])
    };
    assert_eq!(frame_of(&w, copy), alt_frame, "the copy lands where Alt+Right puts one");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(shape_ids(&w), [a], "one undo takes the copy and its connector back");
}

/// Right in the Auto Connect menu joins the neighbor on that side and makes no shape.
#[test]
fn right_in_the_auto_connect_menu_joins_the_neighbor_and_makes_no_shape() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = rectangle_at(&mut w, 3.0, 4.0);
    let b = rectangle_at(&mut w, 6.5, 4.0);
    w.rest();
    let revision = w.state().session().revision();
    open_auto_connect(&mut w, 3.0, 4.0);
    click_row(&mut w, "menu.CanvasAutoConnectRight");
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 3, "the connector alone is new: {ids:?}");
    let connector = ids[2];
    assert_eq!(glued(&w, connector), (Some(a), Some(b)), "joined to the neighbor on the right");
    assert_eq!(w.state().selection(), [connector], "the connector is selected");
    assert_eq!(w.state().session().revision(), revision + 1, "one command, one undo step");
    assert!((frame_of(&w, b).0 - 5.75).abs() < 1e-6, "the neighbor did not move");
}

/// Of two shapes selected, the one right-clicked is the shape the row acts on.
#[test]
fn auto_connect_acts_on_the_shape_right_clicked_of_two_selected() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = rectangle_at(&mut w, 3.0, 4.0);
    let b = rectangle_at(&mut w, 6.5, 4.0);
    run_command(&mut w, "edit.select", json!({"ids": [a, b]}));
    w.rest();
    assert_eq!(w.state().selection(), [a, b]);
    open_auto_connect(&mut w, 6.5, 4.0);
    click_row(&mut w, "menu.CanvasAutoConnectRight");
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 4, "a copy and a connector beside the right-clicked shape: {ids:?}");
    let (copy, connector) = (ids[2], ids[3]);
    assert_eq!(glued(&w, connector), (Some(b), Some(copy)), "the right-clicked shape is the one joined");
    assert_eq!(w.state().selection(), [copy], "the new shape is selected");
}

/// A connector's menu, a lane's menu, a guide and an empty place have no Auto Connect.
#[test]
fn a_connector_a_lane_a_guide_and_an_empty_place_have_no_auto_connect() {
    let mut shape = edit_window([1280.0, 900.0]);
    rectangle_at(&mut shape, 4.0, 4.0);
    shape.rest();
    right_click_at(&mut shape, 4.0, 4.0);
    assert!(shape.state().element("menu.CanvasAutoConnect").is_some(), "the shape's menu has Auto Connect");

    let mut w = edit_window([1280.0, 900.0]);
    let a = rectangle_at(&mut w, 3.0, 4.0);
    let b = rectangle_at(&mut w, 7.0, 4.0);
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    let made = w.state_mut().execute("connector.add", &json!({"from": {"id": a}, "to": {"id": b}, "page": page})).unwrap();
    let connector = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    run_command(&mut w, "edit.select", json!({"ids": [connector]}));
    w.rest();
    right_click_at(&mut w, 5.0, 4.0);
    assert!(w.state().element("menu.ConnectorResetConnector").is_some(), "the connector's menu is open");
    assert!(w.state().element("menu.CanvasAutoConnect").is_none(), "the connector's menu has no Auto Connect");

    let mut lane_window = edit_window([1400.0, 900.0]);
    let made = lane_window
        .state_mut()
        .execute("swimlane.create", &json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 2}))
        .unwrap();
    let lane = u32::try_from(made["lanes"][0].as_u64().unwrap()).unwrap();
    run_command(&mut lane_window, "edit.select", json!({"ids": [lane]}));
    lane_window.rest();
    key(&mut lane_window, Key::F10, Modifiers::SHIFT);
    assert!(lane_window.state().element("menu.CanvasSwimlane").is_some(), "the lane's menu is open");
    assert!(lane_window.state().element("menu.CanvasAutoConnect").is_none(), "the lane's menu has no Auto Connect");

    let mut guide_window = edit_window([1280.0, 900.0]);
    let page = guide_window.state().session().document().unwrap().pages.get(0).unwrap().id;
    guide_window.state_mut().execute("guide.add", &json!({"page": page, "orientation": "vertical", "at": 4.0})).unwrap();
    guide_window.rest();
    right_click_at(&mut guide_window, 4.0, 2.0);
    assert!(guide_window.state().element("menu.CanvasPaste").is_some(), "the menu at the guide is open");
    assert!(guide_window.state().element("menu.CanvasAutoConnect").is_none(), "a guide has no Auto Connect");

    let mut empty_window = edit_window([1280.0, 900.0]);
    rectangle_at(&mut empty_window, 4.0, 4.0);
    empty_window.rest();
    right_click_at(&mut empty_window, 8.5, 2.5);
    assert!(empty_window.state().element("menu.CanvasPaste").is_some(), "the empty page's menu is open");
    assert!(empty_window.state().element("menu.CanvasAutoConnect").is_none(), "an empty place has no Auto Connect");
}

/// A connector selected beside a shape: the menu of a right click on the shape has Auto Connect, and the one on the connector has none.
#[test]
fn a_right_click_on_the_connector_of_a_mixed_selection_has_no_auto_connect() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = rectangle_at(&mut w, 3.0, 4.0);
    let b = rectangle_at(&mut w, 7.0, 4.0);
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    let made = w.state_mut().execute("connector.add", &json!({"from": {"id": a}, "to": {"id": b}, "page": page})).unwrap();
    let connector = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    run_command(&mut w, "edit.select", json!({"ids": [a, connector]}));
    w.rest();
    right_click_at(&mut w, 3.0, 4.0);
    assert!(w.state().element("menu.CanvasAutoConnect").is_some(), "the shape of the selection has Auto Connect");
    key(&mut w, Key::Escape, Modifiers::NONE);
    right_click_at(&mut w, 5.0, 4.0);
    assert!(w.state().element("menu.ConnectorStraightConnector").is_some(), "the menu of the selection is open, with the connector's rows");
    assert!(w.state().element("menu.CanvasAutoConnect").is_none(), "the connector right-clicked takes no arrows");
}
