//! Copy as Mermaid and Copy Page as Mermaid in the window: the rows of the right-click menus, the text alone on the system clipboard, and when
//! each row is greyed. The clipboard is egui's own output: no clipboard of the machine is touched.

use diacraft_ui_egui::ribbon::spec::{CANVAS_MENU, CONNECTOR_MENU, Ctl, EMPTY_CANVAS_MENU, LANE_MENU, PHASE_MENU};
use serde_json::json;

use crate::edit::clipboard::clipboard::{enabled, right_click, system_copies};
use crate::edit::text::editing::{at, edit_window, frame_of, key_without_waiting};
use crate::support::{Rest, Window, click, press, run_command};

const NOTHING: &str = "nothing is selected";

fn page_of(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

/// A shape of `master` at (`x`, `y`) on the first page that says `text`: its id.
fn shape(w: &mut Window, master: &str, x: f64, y: f64, text: &str) -> u64 {
    let page = page_of(w);
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": master, "page": page, "x": x, "y": y})).unwrap();
    let id = dropped["id"].as_u64().unwrap();
    if !text.is_empty() {
        run_command(w, "shape.set_text", json!({"page": page, "id": id, "text": text}));
    }
    id
}

/// A window with a Process that says `Pay`, a Decision that says `OK?` joined to it, and a star with no text, the Process selected: their ids.
fn drawn() -> (Window, u64, u64, u64) {
    let mut w = edit_window([1280.0, 900.0]);
    let a = shape(&mut w, "process", 3.0, 6.0, "Pay");
    let b = shape(&mut w, "decision", 3.0, 4.0, "OK?");
    let star = shape(&mut w, "star_7", 7.0, 5.0, "");
    let page = page_of(&w);
    run_command(&mut w, "connector.add", json!({"page": page, "from": {"id": a}, "to": {"id": b}}));
    run_command(&mut w, "edit.select", json!({"ids": [a]}));
    (w, a, b, star)
}

/// What the window puts on the system clipboard when `command` runs.
fn copy_with(w: &mut Window, command: &str) -> Vec<String> {
    w.state_mut().execute(command, &json!({})).unwrap();
    w.step();
    let copies = system_copies(w);
    w.rest();
    copies
}

/// The two rows stand right after the rows for scenes in every menu that holds those.
#[test]
fn the_menus_hold_copy_as_mermaid_after_the_scene_copies() {
    let index = |menu: &[Ctl], id: &str| menu.iter().position(|c| c.id == id).unwrap_or_else(|| panic!("{id} is missing"));
    for menu in [CANVAS_MENU, LANE_MENU, PHASE_MENU] {
        assert_eq!(index(menu, "CanvasCopyMermaid"), index(menu, "CanvasCopyExcalidraw") + 1);
        let row = &menu[index(menu, "CanvasCopyMermaid")];
        assert_eq!((row.label, row.command), ("Copy as Mermaid", Some("clipboard.copyMermaid")));
    }
    assert_eq!(index(CONNECTOR_MENU, "ConnectorCopyMermaid"), index(CONNECTOR_MENU, "ConnectorCopyExcalidraw") + 1);
    assert_eq!(CONNECTOR_MENU[index(CONNECTOR_MENU, "ConnectorCopyMermaid")].command, Some("clipboard.copyMermaid"));
    assert_eq!(index(EMPTY_CANVAS_MENU, "CanvasCopyPageMermaid"), index(EMPTY_CANVAS_MENU, "CanvasCopyPageExcalidraw") + 1);
    let row = &EMPTY_CANVAS_MENU[index(EMPTY_CANVAS_MENU, "CanvasCopyPageMermaid")];
    assert_eq!((row.label, row.command), ("Copy Page as Mermaid", Some("clipboard.copyPageMermaid")));
}

/// The row of the shape's menu puts the text of the shapes selected on the system clipboard, alone, and what was left out is said. The drawing and the session's copy are not changed.
#[test]
fn the_shape_menu_copies_the_selection_as_mermaid_text_alone() {
    let (mut w, a, b, star) = drawn();
    let before = w.state().session().document().cloned();
    run_command(&mut w, "edit.select", json!({"ids": [a, b, star]}));
    let (x, y, width, height) = frame_of(&w, u32::try_from(a).unwrap());
    let on_shape = at(&w, x + width / 2.0, y + height / 2.0);
    right_click(&mut w, on_shape);
    assert!(enabled(&w, "menu.CanvasCopyMermaid"), "the row can run");
    let row = w.state().element("menu.CanvasCopyMermaid").unwrap().rect;
    click(&mut w, row.center());
    let mut copies = system_copies(&w);
    if copies.is_empty() {
        w.step();
        copies = system_copies(&w);
    }
    w.rest();
    assert_eq!(copies.len(), 1, "one text: {copies:?}");
    let text = &copies[0];
    assert!(text.starts_with("flowchart ") && text.contains("[\"Pay\"]") && text.contains("{\"OK?\"}"), "{text}");
    assert!(text.contains(&format!("n{a} --> n{b}")), "the connector between them comes too: {text}");
    assert!(w.state().notice().is_some_and(|n| n.contains("1 shape with no text and no connector was left out.")), "{:?}", w.state().notice());
    assert_eq!(w.state().session().document().cloned(), before);
    assert!(w.state().session().clipboard().is_none(), "the session's copy is not changed");
}

/// The menu of empty paper copies the page whatever is selected, and Copy as Mermaid never falls back to the page.
#[test]
fn copy_page_as_mermaid_takes_the_page_and_copy_as_mermaid_takes_only_the_selection() {
    let (mut w, ..) = drawn();
    let page = copy_with(&mut w, "clipboard.copyPageMermaid");
    assert!(page[0].contains("[\"Pay\"]") && page[0].contains("{\"OK?\"}"), "the page, though one shape is selected: {page:?}");
    let one = copy_with(&mut w, "clipboard.copyMermaid");
    assert!(one[0].contains("[\"Pay\"]") && !one[0].contains("OK?"), "{one:?}");

    run_command(&mut w, "edit.select", json!({"ids": []}));
    assert_eq!(w.state().command_enabled("clipboard.copyMermaid"), Err(NOTHING.to_owned()));
    let refused = w.state_mut().execute("clipboard.copyMermaid", &json!({})).unwrap_err().to_string();
    assert!(refused.contains(NOTHING), "{refused}");
    assert!(w.state().command_enabled("clipboard.copyPageMermaid").is_ok());
}

/// The menu of empty paper has the row greyed while the page shows nothing, and neither copy runs while a text box is open.
#[test]
fn the_copies_are_greyed_on_an_empty_page_and_while_a_text_box_is_open() {
    let mut w = edit_window([1280.0, 900.0]);
    let paper = at(&w, 6.0, 6.0);
    right_click(&mut w, paper);
    assert!(w.state().element("menu.CanvasCopyPageMermaid").is_some(), "the row is in the menu");
    assert!(!enabled(&w, "menu.CanvasCopyPageMermaid"), "there is nothing on the page");
    assert_eq!(w.state().command_enabled("clipboard.copyPageMermaid"), Err("the page has no shapes to copy".to_owned()));
    press(&mut w, "tab.Home");

    let id = shape(&mut w, "process", 4.0, 5.0, "Pay");
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    key_without_waiting(&mut w, egui::Key::F2, egui::Modifiers::NONE);
    w.rest();
    for command in ["clipboard.copyMermaid", "clipboard.copyPageMermaid"] {
        let why = w.state().command_enabled(command).unwrap_err();
        assert_eq!(why, "a text box is open: its text is copied and cut by its own keys", "{command}");
    }
}
