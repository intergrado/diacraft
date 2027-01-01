//! The rows of a connector's right-click menu that its shapes menu shares: Group, Container, Hyperlink..., Add Comment, Data and Format Shape, in the shape menu's order, with the
//! same captions, commands and submenus, and with links listed by name in place of Hyperlink... as a shape does.

use egui::{Event, Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::edit::text::editing::{at, drag_tile_to, edit_window, key, shape_ids, type_text};
use crate::support::{Rest, Window, move_to, press, run_command};

fn right_click(w: &mut Window, x: f64, y: f64) {
    let pos = at(w, x, y);
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

fn is_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn state(w: &Window) -> Value {
    w.state().window_state()
}

/// A rectangle dropped at `(x, y)` and a connector glued to it, running four inches to its right. → the rectangle and the connector.
fn rectangle_with_a_connector(w: &mut Window, x: f64, y: f64) -> (u32, u32) {
    drag_tile_to(w, "Rectangle", x, y);
    let rectangle = shape_ids(w)[0];
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    let answer = w.state_mut().execute("connector.add", &json!({"from": {"id": rectangle}, "to": {"x": x + 4.0, "y": y}, "page": page})).unwrap();
    w.rest();
    let connector = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    run_command(w, "edit.select", json!({"ids": [connector]}));
    w.rest();
    (rectangle, connector)
}

fn row_y(w: &Window, name: &str) -> f32 {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center().y
}

/// The connector's menu draws the six rows of a shape's menu in their order.
#[test]
fn the_connector_menu_draws_the_shape_rows_in_order() {
    let mut w = edit_window([1280.0, 900.0]);
    let (_, connector) = rectangle_with_a_connector(&mut w, 4.0, 5.0);
    assert_eq!(w.state().selection(), [connector]);
    right_click(&mut w, 6.0, 5.0);
    let rows = [
        "ConnectorCut",
        "ConnectorCopy",
        "ConnectorPaste",
        "ConnectorCopyDrawio",
        "ConnectorCopyExcalidraw",
        "ConnectorCopyMermaid",
        "ConnectorDelete",
        "ConnectorGroupMenu",
        "ConnectorContainer",
        "ConnectorHyperlink",
        "ConnectorAddComment",
        "ConnectorEditText",
        "ConnectorData",
        "ConnectorFormatShape",
        "ConnectorBringToFront",
        "ConnectorSendToBack",
        "ConnectorRightAngleConnector",
        "ConnectorStraightConnector",
        "ConnectorCurvedConnector",
        "ConnectorReverseEnds",
        "ConnectorResetConnector",
        "ConnectorReroute",
    ];
    let mut above = f32::NEG_INFINITY;
    for id in rows {
        let name = format!("menu.{id}");
        let y = row_y(&w, &name);
        assert!(y > above, "{id} stands above the row before it");
        above = y;
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// Add Comment and Format Shape run on the connector right-clicked.
#[test]
fn the_connector_add_comment_and_format_shape_rows_run_on_the_connector() {
    let mut w = edit_window([1280.0, 900.0]);
    let (_, connector) = rectangle_with_a_connector(&mut w, 4.0, 5.0);
    right_click(&mut w, 6.0, 5.0);
    assert!(is_enabled(&w, "menu.ConnectorFormatShape"), "Format Shape is live on a connector");
    press(&mut w, "menu.ConnectorFormatShape");
    w.rest();
    assert!(state(&w)["panes"].to_string().contains("format_shape"), "Format Shape opens its pane: {}", state(&w)["panes"]);
    run_command(&mut w, "window.pane", json!({"pane": "format_shape", "shown": false}));
    right_click(&mut w, 6.0, 5.0);
    assert!(is_enabled(&w, "menu.ConnectorAddComment"), "Add Comment is live on a connector");
    press(&mut w, "menu.ConnectorAddComment");
    w.rest();
    assert!(state(&w)["panes"].to_string().contains("comments"), "Add Comment opens the Comments pane: {}", state(&w)["panes"]);
    assert!(w.state().element("comments.compose").is_some(), "the box a comment is typed in");
    type_text(&mut w, "Check this leg");
    w.rest();
    press(&mut w, "comments.post");
    w.rest();
    let doc = w.state().session().document().unwrap();
    let comments: Vec<_> = doc.comments.iter().collect();
    assert_eq!(comments.len(), 1);
    assert_eq!(comments[0].shape, Some(connector), "the comment is on the connector right-clicked");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Group is live for one connector alone, as for one shape.
#[test]
fn the_group_row_is_live_for_one_connector_alone() {
    let mut w = edit_window([1280.0, 900.0]);
    rectangle_with_a_connector(&mut w, 4.0, 5.0);
    right_click(&mut w, 6.0, 5.0);
    assert!(is_enabled(&w, "menu.ConnectorGroupMenu"), "Group is live on one connector");
    press(&mut w, "menu.ConnectorGroupMenu");
    w.rest();
    assert!(is_enabled(&w, "menu.ObjectsGroup"), "Group in its list is live on one connector");
    press(&mut w, "menu.ObjectsGroup");
    w.rest();
    assert_eq!(w.state().selection().len(), 1, "one group is made and selected");
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap();
    let group = page.shapes.iter().find(|s| s.id == w.state().selection()[0]).expect("the group is on the page");
    assert!(!group.children.is_empty(), "the connector is a member of the group");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A connector with links lists them by name in place of Hyperlink..., and Edit Hyperlinks... follows them.
#[test]
fn a_connector_with_links_lists_them_by_name_in_place_of_hyperlink() {
    let mut w = edit_window([1280.0, 900.0]);
    let (_, connector) = rectangle_with_a_connector(&mut w, 4.0, 5.0);
    w.state_mut()
        .execute("hyperlink.set", &json!({"id": connector, "links": [{"address": "https://example.org/a", "description": "Site"}]}))
        .unwrap();
    run_command(&mut w, "edit.select", json!({"ids": [connector]}));
    right_click(&mut w, 6.0, 5.0);
    assert!(w.state().element("menu.Link.Row_1").is_some(), "the link is listed by name");
    assert!(row_y(&w, "menu.Link.Row_1") < row_y(&w, "menu.ConnectorHyperlink"), "the links come before Edit Hyperlinks...");
    w.get_by_label("Site");
    w.get_by_label("Edit Hyperlinks...");
    assert!(w.query_by_label("Hyperlink...").is_none(), "Hyperlink... is replaced by the links");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(w.state().ui_panics(), 0);
}
