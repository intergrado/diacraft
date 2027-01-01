//! The Select by Type dialog with its three modes: Shape type, Shape role and Layer,
//! one live at a time, the buttons All and None, the entry `{No Layer}`, the search over the layers, and what the keyboard and a screen reader get of it.

use egui::accesskit::{Role, Toggled};
use egui::{Key, Modifiers};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value as Json, json};

use super::select_tools::{dialog_names, typed_window};
use crate::edit::text::editing::{edit_window, key, shape_ids, type_text};
use crate::support::{Rest, Window, elements_named, press, run_command};

fn open(w: &mut Window) {
    run_command(w, "window.selectByType", json!({}));
}

fn state(w: &Window) -> Json {
    w.state().window_state()["selectByType"].clone()
}

fn live(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// A window on a drawing with one rectangle on layer `Walls` of many and a second on no layer.
fn many_layers(count: usize) -> (Window, Vec<u32>) {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 4.0}));
    let ids = shape_ids(&w);
    for n in 0..count {
        run_command(&mut w, "layer.add", json!({"name": format!("L{n:03}")}));
    }
    run_command(&mut w, "layer.add", json!({"name": "配管"}));
    run_command(&mut w, "layer.assign", json!({"ids": [ids[0]], "layers": ["配管"]}));
    w.rest();
    (w, ids)
}

#[test]
fn the_dialog_opens_on_shape_type_with_the_other_two_lists_gray() {
    let (mut w, _) = typed_window();
    open(&mut w);
    assert_eq!(state(&w)["mode"], "type");
    for name in ["select_type.mode.type", "select_type.mode.role", "select_type.mode.layer", "select_type.all", "select_type.none", "select_type.ok"]
    {
        assert!(live(&w, name), "{name}");
    }
    assert!(dialog_names(&w, "select_type.type.").iter().all(|name| live(&w, name)));
    for name in
        ["select_type.role.connector", "select_type.role.container", "select_type.role.callout", "select_type.layer.0", "select_type.no_layer"]
    {
        assert!(!live(&w, name), "{name} is gray");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_mode_makes_its_list_live_and_keeps_the_ticks_of_the_others() {
    let (mut w, _) = typed_window();
    open(&mut w);
    press(&mut w, "select_type.type.shape");
    press(&mut w, "select_type.mode.role");
    assert_eq!(state(&w)["mode"], "role");
    assert!(live(&w, "select_type.role.callout") && !live(&w, "select_type.type.shape") && !live(&w, "select_type.layer.0"));
    // A press on a gray row ticks nothing.
    press(&mut w, "select_type.type.group");
    assert_eq!(state(&w)["types"], json!(["shape"]));
    press(&mut w, "select_type.role.callout");
    press(&mut w, "select_type.mode.layer");
    assert!(live(&w, "select_type.layer.0") && live(&w, "select_type.no_layer") && !live(&w, "select_type.role.callout"));
    press(&mut w, "select_type.mode.type");
    assert_eq!(state(&w)["types"], json!(["shape"]));
    assert_eq!(state(&w)["roles"], json!(["callout"]));
}

#[test]
fn ok_reads_the_list_of_the_mode_alone_and_with_nothing_ticked_selects_nothing() {
    let (mut w, ids) = typed_window();
    run_command(&mut w, "edit.select", json!({"ids": ids}));
    open(&mut w);
    press(&mut w, "select_type.type.shape");
    press(&mut w, "select_type.mode.role");
    press(&mut w, "select_type.role.connector");
    press(&mut w, "select_type.ok");
    assert_eq!(w.state().selection(), &ids[2..], "the connector alone: the type ticked before is not asked");
    open(&mut w);
    press(&mut w, "select_type.ok");
    assert!(state(&w).is_null(), "OK is live and closes the dialog");
    assert!(w.state().selection().is_empty(), "nothing ticked selects nothing");
}

#[test]
fn all_and_none_tick_and_clear_the_list_in_use_and_no_other() {
    let (mut w, ids) = typed_window();
    open(&mut w);
    press(&mut w, "select_type.all");
    assert_eq!(state(&w)["types"].as_array().unwrap().len(), 7);
    assert_eq!(state(&w)["roles"], json!([]));
    press(&mut w, "select_type.mode.role");
    press(&mut w, "select_type.all");
    assert_eq!(state(&w)["roles"], json!(["connector", "container", "callout"]));
    press(&mut w, "select_type.none");
    assert_eq!(state(&w)["roles"], json!([]));
    assert_eq!(state(&w)["types"].as_array().unwrap().len(), 7, "the types keep their ticks");
    press(&mut w, "select_type.mode.layer");
    press(&mut w, "select_type.all");
    assert_eq!(state(&w)["layers"], json!([0, 1]));
    assert_eq!(state(&w)["no_layer"], true);
    press(&mut w, "select_type.none");
    assert_eq!(state(&w)["layers"], json!([]));
    assert_eq!(state(&w)["no_layer"], false);
    press(&mut w, "select_type.all");
    press(&mut w, "select_type.ok");
    assert_eq!(w.state().selection(), ids.as_slice(), "every layer and no layer: every shape");
}

#[test]
fn the_no_layer_entry_selects_the_shapes_on_no_layer() {
    let (mut w, ids) = typed_window();
    open(&mut w);
    press(&mut w, "select_type.mode.layer");
    press(&mut w, "select_type.no_layer");
    press(&mut w, "select_type.ok");
    assert_eq!(w.state().selection(), &ids[2..], "the connector is on no layer");
}

#[test]
fn a_page_with_no_layers_has_the_no_layer_entry_alone_and_it_takes_every_shape() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    open(&mut w);
    press(&mut w, "select_type.mode.layer");
    assert!(dialog_names(&w, "select_type.layer.").is_empty());
    press(&mut w, "select_type.no_layer");
    press(&mut w, "select_type.ok");
    assert_eq!(w.state().selection(), shape_ids(&w).as_slice());
}

#[test]
fn the_layers_of_a_background_page_are_listed_and_its_shapes_selected() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "page.add", json!({"name": "Back", "background": true}));
    let back = w.state().session().document().unwrap().pages.iter().find(|p| p.background).unwrap().id;
    run_command(&mut w, "page.select", json!({"id": back}));
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": back, "x": 3.0, "y": 4.0}));
    run_command(&mut w, "layer.add", json!({"name": "Frame", "page": back}));
    let ids = shape_ids_of(&w, back);
    run_command(&mut w, "layer.assign", json!({"ids": ids, "layers": ["Frame"], "page": back}));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    open(&mut w);
    press(&mut w, "select_type.mode.layer");
    press(&mut w, "select_type.layer.0");
    press(&mut w, "select_type.ok");
    assert_eq!(w.state().selection(), ids.as_slice());
}

fn shape_ids_of(w: &Window, page: u32) -> Vec<u32> {
    w.state().session().document().unwrap().page(page).unwrap().shapes.iter().map(|s| s.id).collect()
}

#[test]
fn a_long_list_of_layers_is_searched_by_typing() {
    let (mut w, ids) = many_layers(200);
    open(&mut w);
    press(&mut w, "select_type.mode.layer");
    assert!(live(&w, "select_type.search"));
    press(&mut w, "select_type.search");
    type_text(&mut w, "l19");
    w.rest();
    let rows = dialog_names(&w, "select_type.layer.");
    assert_eq!(rows.len(), 10, "L190 to L199, whatever the case of the letters: {rows:?}");
    press(&mut w, "select_type.layer.190");
    assert_eq!(state(&w)["layers"], json!([190]));
    // A tick stays while the search hides its row, and a name in Japanese is found.
    press(&mut w, "select_type.search");
    for _ in 0..3 {
        key(&mut w, Key::Backspace, Modifiers::NONE);
    }
    type_text(&mut w, "配管");
    w.rest();
    assert_eq!(dialog_names(&w, "select_type.layer."), ["select_type.layer.200"]);
    press(&mut w, "select_type.layer.200");
    assert_eq!(state(&w)["layers"], json!([190, 200]));
    press(&mut w, "select_type.ok");
    assert_eq!(w.state().selection(), &ids[..1]);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_short_list_of_layers_has_no_search_box() {
    let (mut w, _) = typed_window();
    open(&mut w);
    assert!(w.state().element("select_type.search").is_none());
}

/// The keyboard: Tab walks the modes and the live list, the arrows move in the list, Space ticks and chooses.
#[test]
fn the_keyboard_walks_the_modes_moves_in_the_list_by_arrows_and_ticks_with_space() {
    let (mut w, _) = typed_window();
    open(&mut w);
    let focused = |w: &Window| w.query_all(By::new().predicate(|n| n.is_focused())).next().and_then(|n| n.accesskit_node().label());
    let tab = |w: &mut Window| key(w, Key::Tab, Modifiers::NONE);
    tab(&mut w);
    assert_eq!(focused(&w).as_deref(), Some("Shape type"));
    tab(&mut w);
    assert_eq!(focused(&w).as_deref(), Some("Shapes"));
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(focused(&w).as_deref(), Some("Groups"));
    key(&mut w, Key::Space, Modifiers::NONE);
    assert_eq!(state(&w)["types"], json!(["group"]));
    key(&mut w, Key::ArrowUp, Modifiers::NONE);
    assert_eq!(focused(&w).as_deref(), Some("Shapes"));
    // Tab past the other six rows reaches the next mode; the gray rows of its list are passed over until it is chosen.
    for _ in 0..7 {
        tab(&mut w);
    }
    assert_eq!(focused(&w).as_deref(), Some("Shape role"));
    tab(&mut w);
    assert_eq!(focused(&w).as_deref(), Some("Layer"));
    key(&mut w, Key::Tab, Modifiers::SHIFT);
    assert_eq!(focused(&w).as_deref(), Some("Shape role"));
    key(&mut w, Key::Space, Modifiers::NONE);
    assert_eq!(state(&w)["mode"], "role");
    tab(&mut w);
    assert_eq!(focused(&w).as_deref(), Some("Connectors"));
    key(&mut w, Key::Space, Modifiers::NONE);
    assert_eq!(state(&w)["roles"], json!(["connector"]));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_screen_reader_gets_the_modes_as_radio_buttons_and_the_gray_rows_as_disabled_boxes() {
    let (mut w, _) = typed_window();
    open(&mut w);
    let found = |label: &str, role: Role| {
        let node = w.get_all_by_label(label).find(|n| n.accesskit_node().role() == role).unwrap_or_else(|| panic!("no {role:?} {label}"));
        (node.accesskit_node().toggled(), node.accesskit_node().is_disabled())
    };
    assert_eq!(found("Shape type", Role::RadioButton), (Some(Toggled::True), false));
    assert_eq!(found("Shape role", Role::RadioButton), (Some(Toggled::False), false));
    assert_eq!(found("Layer", Role::RadioButton), (Some(Toggled::False), false));
    assert_eq!(found("Shapes", Role::CheckBox), (Some(Toggled::False), false));
    assert!(found("Connectors", Role::CheckBox).1, "the roles are gray while the types are in use");
    assert!(found("Walls", Role::CheckBox).1);
    assert!(found("{No Layer}", Role::CheckBox).1);
    found("All", Role::Button);
    found("None", Role::Button);
}

#[test]
fn the_dialog_fits_a_window_of_640_by_480() {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = crate::support::fast_window(app, [640.0, 480.0]);
    w.rest();
    for n in 0..3 {
        run_command(&mut w, "layer.add", json!({"name": format!("Layer {n}")}));
    }
    open(&mut w);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 480.0));
    let drawn = elements_named(&w, "select_type.");
    assert_eq!(drawn.len(), 21, "{drawn:?}");
    for (name, rect, _) in &drawn {
        assert!(screen.contains_rect(*rect), "{name} {rect:?} is inside the window");
    }
    for (i, (a, ra, _)) in drawn.iter().enumerate() {
        for (b, rb, _) in &drawn[i + 1..] {
            assert!(!ra.intersects(*rb), "{a} and {b} overlap: {ra:?} {rb:?}");
        }
    }
}

/// In a window too narrow for three columns the lists stand one under another and the dialog scrolls them: the layer list has no scroll bar of its own.
#[test]
fn a_narrow_window_scrolls_the_lists_with_one_scroll_bar() {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = crate::support::fast_window(app, [420.0, 640.0]);
    w.rest();
    for n in 0..40 {
        run_command(&mut w, "layer.add", json!({"name": format!("Layer {n:02}")}));
    }
    open(&mut w);
    // The bar of a gray list is painted half clear, which `scroll_bars` leaves out: the list is made live first.
    press(&mut w, "select_type.mode.layer");
    w.rest();
    let dialog = egui::Rect::from_x_y_ranges(300.0..=400.0, 0.0..=640.0);
    let mut columns: Vec<i32> = crate::support::scroll_bars(&w, dialog).iter().map(|bar| bar.center().x.round() as i32).collect();
    columns.sort_unstable();
    columns.dedup();
    assert_eq!(columns.len(), 1, "one scroll bar: {columns:?}");
}
