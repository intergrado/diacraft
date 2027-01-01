//! The dialog New Master / Master Properties of the Shapes window (and -10, vector V52).

use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::drawings::strip::hover;
use crate::edit::text::editing::{key, type_text};
use crate::stencils::master_menu::{drawn, editing, enabled, hit, last_step, masters, right_click, steps};
use crate::support::{Window, run_command};

/// The dialog's state as a program reads it: `null` when it is closed.
fn dialog(w: &Window) -> Value {
    w.state().window_state()["masterProperties"].clone()
}

/// The last command the window ran, with its parameters.
fn last_command(w: &Window) -> (String, Value) {
    w.state().session().journal().last().cloned().expect("a command ran")
}

/// What a screen reader is told of the tile `name` beside its name.
fn tile_description(w: &Window, name: &str) -> Option<String> {
    w.get_by_role_and_label(Role::Button, name).accesskit_node().description()
}

/// Master Properties of the menu of the tile of `master`.
fn properties_from_the_menu(w: &mut Window, master: &str) {
    right_click(w, &format!("shapes.tile.{master}"));
    hit(w, "shapes.tileMenu.editMaster");
    hit(w, "shapes.editMenu.properties");
    assert!(!dialog(w).is_null(), "the dialog is open");
}

#[test]
fn properties_shows_the_values_of_the_master_and_writes_what_changed_in_one_step() {
    let (mut w, id) = editing(&["Box"]);
    let values = json!({"stencil": id, "master": "Box", "keywords": "crate packing", "icon_size": 2, "align_name": 1, "match_by_name": true});
    run_command(&mut w, "master.properties", values);
    properties_from_the_menu(&mut w, "Box");
    let shown = dialog(&w);
    assert_eq!(shown["name"], "Box");
    assert_eq!(shown["prompt"], "");
    assert_eq!(shown["keywords"], "crate packing");
    assert_eq!((shown["icon_size"].clone(), shown["align_name"].clone(), shown["match_by_name"].clone()), (json!(2), json!(1), json!(true)));
    assert!(drawn(&w, "dialog.help.master_properties"));

    let before = steps(&w);
    hit(&mut w, "master.prompt");
    type_text(&mut w, "Step of work");
    hit(&mut w, "master.ok");
    assert!(dialog(&w).is_null(), "OK closes the dialog");
    assert_eq!((last_step(&w).as_deref(), steps(&w)), (Some("Master Properties"), before + 1));
    let (command, params) = last_command(&w);
    assert_eq!(command, "master.properties");
    assert_eq!(params.as_object().map(|p| p.len()), Some(3), "the stencil, the master and the prompt alone: {params}");
    assert_eq!(params["prompt"], "Step of work");
    assert_eq!(tile_description(&w, "Box").as_deref(), Some("Step of work"));
}

/// Which of `names` has the keyboard.
fn keyboard_at(w: &Window, names: &[&'static str]) -> Option<&'static str> {
    let at = w.ctx.memory(|m| m.focused()).and_then(|id| w.ctx.read_response(id))?.rect.center();
    names.iter().copied().find(|name| w.state().element(name).is_some_and(|e| e.rect.contains(at)))
}

#[test]
fn the_fields_stand_in_the_order_of_the_rule_and_tab_walks_them_so() {
    const FIELDS: [&str; 8] = [
        "master.name",
        "master.prompt",
        "master.iconSize",
        "master.align.1",
        "master.align.2",
        "master.align.3",
        "master.keywords",
        "master.matchByName",
    ];
    let (mut w, id) = editing(&["Box"]);
    run_command(&mut w, "window.masterProperties", json!({"stencil": id}));

    // The three of Align master name stand in one row, so the first stands for them.
    let rows = ["master.name", "master.prompt", "master.iconSize", "master.align.1", "master.keywords", "master.matchByName", "master.livePreview"];
    let tops: Vec<f32> = rows.iter().map(|name| w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.top()).collect();
    assert!(tops.is_sorted_by(|a, b| a < b), "{rows:?} from the top down: {tops:?}");

    let mut walked = vec![keyboard_at(&w, &FIELDS)];
    for _ in 1..FIELDS.len() {
        key(&mut w, Key::Tab, Modifiers::NONE);
        walked.push(keyboard_at(&w, &FIELDS));
    }
    assert_eq!(walked, FIELDS.map(Some), "Tab from the name's box");
}

#[test]
fn ok_with_nothing_changed_adds_no_step_and_escape_and_cancel_write_nothing() {
    let (mut w, _) = editing(&["Box"]);
    let before = steps(&w);
    properties_from_the_menu(&mut w, "Box");
    hit(&mut w, "master.ok");
    assert!(dialog(&w).is_null());
    assert_eq!(steps(&w), before);

    for leave in ["escape", "cancel"] {
        properties_from_the_menu(&mut w, "Box");
        hit(&mut w, "master.prompt");
        type_text(&mut w, "not kept");
        if leave == "escape" {
            key(&mut w, Key::Escape, Modifiers::NONE);
        } else {
            hit(&mut w, "master.cancel");
        }
        assert!(dialog(&w).is_null(), "{leave} closes the dialog");
        assert_eq!(steps(&w), before, "{leave} writes nothing");
    }
}

#[test]
fn new_master_of_the_menu_opens_the_same_dialog_with_no_name_and_adds_the_master_at_the_end() {
    let (mut w, id) = editing(&["Box"]);
    right_click(&mut w, "shapes.tile.Box");
    hit(&mut w, "shapes.tileMenu.newMaster");
    let shown = dialog(&w);
    assert_eq!((shown["name"].clone(), shown["master"].clone()), (json!(""), Value::Null));
    assert_eq!((shown["icon_size"].clone(), shown["align_name"].clone()), (json!(1), json!(2)), "Normal and Center at first");
    assert!(drawn(&w, "dialog.help.new_master"));
    // The name box has the keyboard.
    type_text(&mut w, "Crate");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(dialog(&w).is_null(), "Enter is OK");
    assert_eq!(masters(&mut w, &id), ["Box", "Crate"]);
    assert_eq!(last_step(&w).as_deref(), Some("New Master"));
}

#[test]
fn a_taken_name_of_a_new_master_is_said_in_the_dialog_which_stays() {
    let (mut w, id) = editing(&["Box"]);
    run_command(&mut w, "window.masterProperties", json!({"stencil": id}));
    type_text(&mut w, "box");
    hit(&mut w, "master.ok");
    let shown = dialog(&w);
    assert!(shown["error"].as_str().is_some_and(|e| e.contains("is taken in this stencil")), "{shown}");
    assert_eq!(masters(&mut w, &id), ["Box"]);
}

#[test]
fn a_master_open_in_a_window_says_so_and_the_dialog_stays() {
    let (mut w, id) = editing(&["Box"]);
    run_command(&mut w, "master.edit", json!({"stencil": id, "master": "Box"}));
    run_command(&mut w, "document.activate", json!({"document": "drawing"}));
    run_command(&mut w, "window.masterProperties", json!({"stencil": id, "master": "Box"}));
    hit(&mut w, "master.prompt");
    type_text(&mut w, "Step");
    hit(&mut w, "master.ok");
    let shown = dialog(&w);
    assert!(shown["error"].as_str().is_some_and(|e| e.contains("is open in a master window")), "{shown}");
}

#[test]
fn the_choices_of_icon_size_and_alignment_and_the_box_of_matching_are_written() {
    let (mut w, id) = editing(&["Box"]);
    run_command(&mut w, "window.masterProperties", json!({"stencil": id, "master": "Box"}));
    hit(&mut w, "master.iconSize");
    hit(&mut w, "master.iconSize.4");
    hit(&mut w, "master.align.3");
    hit(&mut w, "master.matchByName");
    assert!(!enabled(&w, "master.livePreview"), "the live preview cannot be turned off");
    let tip = hover(&mut w, "master.livePreview");
    assert!(tip.iter().any(|t| t == "DiaCraft always shows the shape itself, so this stays on."), "{tip:?}");
    hit(&mut w, "master.ok");
    let (_, params) = last_command(&w);
    assert_eq!((params["icon_size"].clone(), params["align_name"].clone(), params["match_by_name"].clone()), (json!(4), json!(3), json!(true)));
}

#[test]
fn the_window_command_opens_the_dialog_for_a_stencil_that_can_change_and_closes_it() {
    let (mut w, id) = editing(&["Box"]);
    run_command(&mut w, "window.masterProperties", json!({"stencil": "document"}));
    assert!(!dialog(&w).is_null(), "the drawing's own masters");
    run_command(&mut w, "window.masterProperties", json!({"close": true}));
    assert!(dialog(&w).is_null());

    let refused = w.state_mut().execute("window.masterProperties", &json!({"stencil": "basic"})).unwrap_err().to_string();
    assert!(refused.contains("comes with DiaCraft and cannot be changed"), "{refused}");
    let refused = w.state_mut().execute("window.masterProperties", &json!({"stencil": id, "master": "Ghost"})).unwrap_err().to_string();
    assert!(refused.contains("Ghost"), "{refused}");
    assert!(dialog(&w).is_null());
}

#[test]
fn a_program_that_deletes_the_master_closes_the_dialog() {
    let (mut w, id) = editing(&["Box", "Star"]);
    run_command(&mut w, "window.masterProperties", json!({"stencil": id, "master": "Box"}));
    run_command(&mut w, "master.delete", json!({"stencil": id, "masters": ["Box"]}));
    assert!(dialog(&w).is_null());
    assert_eq!(w.state().notice(), None);
    assert_eq!(w.state().ui_panics(), 0);
}
