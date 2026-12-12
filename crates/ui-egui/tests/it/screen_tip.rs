//! The new shape's own hover tip, not the gallery tile ScreenTip or a threaded comment.

use std::time::Duration;

use serde_json::{Value, json};

use crate::editing::{at, drag_tile_to, edit_window, shape_ids, type_text};
use crate::support::{Rest, TempDir, Window, move_to, press, run_command};

fn tip(w: &mut Window, id: u32) -> Value {
    w.state_mut().execute("shape.screen_tip", &json!({"page": 1, "id": id})).unwrap()["text"].clone()
}

#[test]
fn insert_screentip_opens_the_dialog_and_ok_writes_the_cell() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Insert"}));
    assert!(!w.state().element("ribbon.Insert.ScreenTip").unwrap().enabled);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    let before = w.state().session().history().unwrap().undo_len();
    assert!(w.state().element("ribbon.Insert.ScreenTip").unwrap().enabled);
    press(&mut w, "ribbon.Insert.ScreenTip");
    w.rest();
    assert_eq!(w.state().window_state()["screenTip"]["id"], id);
    press(&mut w, "screentip.text");
    type_text(&mut w, "Pressure check");
    assert_eq!(tip(&mut w, id), "");
    press(&mut w, "screentip.cancel");
    w.rest();
    assert_eq!(tip(&mut w, id), "");
    assert_eq!(w.state().session().history().unwrap().undo_len(), before);

    press(&mut w, "ribbon.Insert.ScreenTip");
    w.rest();
    press(&mut w, "screentip.text");
    type_text(&mut w, "Pressure check");
    press(&mut w, "screentip.ok");
    w.rest();
    assert_eq!(tip(&mut w, id), "Pressure check");
    assert_eq!(w.state().session().history().unwrap().undo_len(), before + 1);
    assert!(w.state().window_state()["screenTip"].is_null());
}

#[test]
fn shape_screentip_waits_for_the_pointer_to_rest() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "shape.set_screen_tip", json!({"page": 1, "id": id, "text": "Pressure check"}));
    run_command(&mut w, "view.autoConnect", json!({"on": false}));
    // A freshly opened page with no selection or AutoConnect has no hit scene yet.
    let dir = TempDir::new("screen-tip-hover");
    let path = dir.file("drawing.diacraft");
    run_command(&mut w, "file.save_as", json!({"path": path}));
    run_command(&mut w, "file.open", json!({"path": path}));
    assert!(w.state().selection().is_empty());
    let shape = at(&w, 4.0, 5.0);
    move_to(&mut w, shape);
    w.rest();
    assert!(w.state().element("screentip.hover").is_none());
    w.advance(Duration::from_secs(2));
    w.rest();
    assert!(w.state().element("screentip.hover").is_some());
    let blank = at(&w, 7.0, 3.0);
    move_to(&mut w, blank);
    w.rest();
    assert!(w.state().element("screentip.hover").is_none());
}

#[test]
fn confirming_the_shown_prefix_does_not_replace_a_longer_imported_tip() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "shape.set_screen_tip", json!({"page": 1, "id": id, "text": "old tip"}));
    // The workbook cell can already contain more than the size the dialog is willing to edit.
    let long = "é".repeat(2_200);
    run_command(&mut w, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Comment", "formula": format!("=\"{long}\"")}));
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    let before = w.state().session().history().unwrap().undo_len();
    run_command(&mut w, "window.screenTip", json!({}));
    assert_eq!(w.state().window_state()["screenTip"]["truncated"], true);
    press(&mut w, "screentip.ok");
    w.rest();
    assert_eq!(w.state().session().history().unwrap().undo_len(), before);
    let read = w.state_mut().execute("shape.screen_tip", &json!({"page": 1, "id": id})).unwrap();
    assert_eq!(read["truncated"], true);
}
