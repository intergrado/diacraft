//! What the window says of the containers of a shape that holds several ties: the one container a person would name, the right-click Container rows that
//! add to it and remove from it, and the words in the status bar when a member is moved out of a locked container.

use egui::{Modifiers, PointerButton, Pos2};
use egui_kittest::kittest::Queryable;
use serde_json::{Value as Json, json};

use super::{drop_at, info, select};
use crate::edit::text::editing::{at, edit_window, frame_of};
use crate::support::{Rest, Window, click, move_to, run_command};

const ADD: &str = "menu.ContainerAddToUnderlying";
const REMOVE: &str = "menu.ContainerRemoveFromContainer";
const HELD: &str = "Every container under the shape holds it already";

/// A pool of two lanes with a Task and a Task in the first lane, a sequence flow between them, a sub-process with a Task in the second, and a rectangle in a plain container outside.
struct Drawing {
    w: Window,
    lanes: [u32; 2],
    list: u32,
    phases: Vec<u32>,
    task: u32,
    flow: u32,
    sub: u32,
    inner: u32,
    plain: u32,
    held: u32,
}

fn run(w: &mut Window, command: &str, params: Json) -> Json {
    w.state_mut().execute(command, &params).unwrap_or_else(|e| panic!("`{command}` failed: {e}"))
}

fn id_of(value: &Json) -> u32 {
    u32::try_from(value["id"].as_u64().expect("an id")).unwrap()
}

/// The middle of the shape, in inches.
fn middle(w: &Window, id: u32) -> (f64, f64) {
    let (x, y, width, height) = frame_of(w, id);
    (x + width / 2.0, y + height / 2.0)
}

fn drawing() -> Drawing {
    let mut w = edit_window([1400.0, 900.0]);
    drop_at(&mut w, "bpmn.pool", 5.0, 5.0);
    run(&mut w, "swimlane.insert", json!({}));
    // A dropped pool has no phase: the first Separator makes two.
    run(&mut w, "swimlane.insert_phase", json!({}));
    let made = run(&mut w, "swimlane.info", json!({}))["structures"][0].clone();
    let id = |v: &Json| u32::try_from(v.as_u64().unwrap()).unwrap();
    let lanes = [id(&made["lanes"][0]["id"]), id(&made["lanes"][1]["id"])];
    let list = id(&made["lane_list"]);
    let phases = made["phases"].as_array().map(|all| all.iter().map(|p| id(&p["id"])).collect()).unwrap_or_default();
    let (x, top) = middle(&w, lanes[0]);
    let (_, bottom) = middle(&w, lanes[1]);
    let task = drop_at(&mut w, "bpmn.task", x - 2.0, top);
    let second = drop_at(&mut w, "bpmn.task", x, top);
    let flow = drop_at(&mut w, "bpmn.sequence-flow", 9.0, 0.5);
    for (end, shape) in [("begin", task), ("end", second)] {
        run(&mut w, "connector.reconnect", json!({"id": flow, "end": end, "target": {"id": shape}}));
    }
    let sub = drop_at(&mut w, "bpmn.expanded-sub-process", x + 0.5, bottom);
    run(&mut w, "shape.size", json!({"ids": [sub], "width": 2.4, "height": 1.0}));
    // It dropped larger than a lane is thick, so it joined none: it is put in the second lane now that it fits.
    run(&mut w, "container.add_member", json!({"ids": [sub]}));
    let inner = drop_at(&mut w, "bpmn.task", x + 0.5, bottom);
    run(&mut w, "container.add_member", json!({"ids": [inner], "container": sub}));
    let held = drop_at(&mut w, "rectangle", 9.0, 1.5);
    let plain = id_of(&run(&mut w, "container.add", json!({"ids": [held]})));
    w.rest();
    Drawing { w, lanes, list, phases, task, flow, sub, inner, plain, held }
}

/// What `heldBy` of the window state says of the shape selected.
fn held_by(w: &mut Window, id: u32) -> Json {
    select(w, &[id]);
    w.rest();
    w.state().window_state()["container"]["heldBy"].clone()
}

#[test]
fn the_window_names_the_lane_the_sub_process_or_the_container_and_never_the_list_or_the_phase() {
    let mut d = drawing();
    assert!(!d.phases.is_empty(), "the fixture: a pool has a phase");
    for (what, shape, container) in [
        ("a Task in a lane", d.task, d.lanes[0]),
        ("a flow in a lane", d.flow, d.lanes[0]),
        ("a Task in a sub-process", d.inner, d.sub),
        ("a shape in a plain container", d.held, d.plain),
    ] {
        assert_eq!(held_by(&mut d.w, shape), json!([{"id": shape, "containers": [container]}]), "{what}");
    }
    let all = run(&mut d.w, "container.info", json!({"ids": [d.task]}));
    assert_eq!(all["held_by"][0]["container"], json!(d.lanes[0]), "the engine says which one to name: {all}");
    assert_eq!(all["held_by"][0]["containers"].as_array().map(Vec::len), Some(3), "and still every tie: {all}");
    assert_eq!(d.w.state().ui_panics(), 0);
}

// ---- the right-click Container rows ----------------------------------------------------------------------------------------------------------------------------------

fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(egui::Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

/// Presses the menu's row called `name`.
fn hit(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

/// The right-click menu of the shape, with its Container submenu open.
fn container_menu(w: &mut Window, id: u32) {
    let (x, y) = middle(w, id);
    let pos = at(w, x, y);
    right_click(w, pos);
    hit(w, "menu.CanvasContainer");
}

fn row_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// Whether a tip that holds `words` shows after the pointer has rested on the element `name`.
fn tip_says(w: &mut Window, name: &str, words: &str) -> bool {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    for _ in 0..3 {
        move_to(w, at);
    }
    for _ in 0..90 {
        w.step();
    }
    w.query_by_label_contains(words).is_some()
}

fn close_menu(w: &mut Window) {
    crate::edit::text::editing::key(w, egui::Key::Escape, Modifiers::NONE);
    w.rest();
}

#[test]
fn add_to_new_container_begins_the_container_menu_and_wraps_the_shape() {
    let mut w = edit_window([1400.0, 900.0]);
    let a = drop_at(&mut w, "rectangle", 4.0, 5.0);
    container_menu(&mut w, a);
    let new = "menu.ContainerAddToNew";
    assert!(w.state().element(new).is_some(), "the Container submenu has Add to New Container");
    let top = |name: &str| w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center().y;
    assert!(top(new) < top(ADD) && top(ADD) < top(REMOVE), "Add to New Container stands first");
    assert!(row_enabled(&w, new));
    hit(&mut w, new);
    let selected: Vec<u32> = w.state().window_state()["selection"]
        .as_array()
        .unwrap_or_else(|| panic!("the selection"))
        .iter()
        .filter_map(|v| u32::try_from(v.as_u64()?).ok())
        .collect();
    assert_eq!(selected.len(), 1, "the new container is selected: {selected:?}");
    let container = selected[0];
    assert_ne!(container, a);
    assert_eq!(info(&mut w, &[container])["containers"][0]["members"], json!([a]));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn add_to_underlying_container_is_grey_with_its_reason_when_every_container_under_the_shape_holds_it() {
    let mut w = edit_window([1400.0, 900.0]);
    let a = drop_at(&mut w, "rectangle", 4.0, 5.0);
    let k = id_of(&run(&mut w, "container.add", json!({"x": 4.0, "y": 5.0, "width": 4.0, "height": 3.0})));
    w.rest();
    container_menu(&mut w, a);
    assert!(row_enabled(&w, ADD), "an empty container dropped over the shape holds nothing");
    hit(&mut w, ADD);
    assert_eq!(info(&mut w, &[k])["containers"][0]["members"], json!([a]));
    container_menu(&mut w, a);
    assert!(!row_enabled(&w, ADD), "held by every container under it");
    assert!(tip_says(&mut w, ADD, HELD), "the tip says why");
    close_menu(&mut w);
}

#[test]
fn add_to_underlying_container_is_grey_for_a_shape_in_a_lane_and_for_its_flow() {
    let mut d = drawing();
    for shape in [d.task, d.inner] {
        container_menu(&mut d.w, shape);
        assert!(!row_enabled(&d.w, ADD), "shape {shape}");
        close_menu(&mut d.w);
    }
    // A connector with a shape: the shape's menu, and the connector's ties count too.
    select(&mut d.w, &[d.task, d.flow]);
    container_menu(&mut d.w, d.task);
    assert!(!row_enabled(&d.w, ADD), "the Task and the flow are both held by what holds them");
    close_menu(&mut d.w);
}

#[test]
fn remove_from_container_takes_every_tie_of_the_structure_in_one_step() {
    let mut d = drawing();
    let ties = |w: &mut Window, id: u32| run(w, "container.info", json!({"ids": [id]}))["held_by"][0]["containers"].clone();
    assert_eq!(ties(&mut d.w, d.task), json!([d.lanes[0], d.list, d.phases[0]]), "the fixture");
    let steps = d.w.state().session().history().map_or(0, |h| h.undo_len());
    container_menu(&mut d.w, d.task);
    assert!(row_enabled(&d.w, REMOVE));
    hit(&mut d.w, REMOVE);
    assert_eq!(held_by(&mut d.w, d.task), json!([]), "in no container, the lane, the list and the phase too");
    assert_eq!(ties(&mut d.w, d.task), Json::Null);
    assert_eq!(d.w.state().session().history().map_or(0, |h| h.undo_len()), steps + 1, "one step");
    run_command(&mut d.w, "edit.undo", json!({}));
    assert_eq!(ties(&mut d.w, d.task), json!([d.lanes[0], d.list, d.phases[0]]), "one Undo gives all of it back");
    assert_eq!(d.w.state().ui_panics(), 0);
}

#[test]
fn remove_from_container_is_grey_for_a_shape_in_no_container() {
    let mut w = edit_window([1400.0, 900.0]);
    let a = drop_at(&mut w, "rectangle", 4.0, 5.0);
    container_menu(&mut w, a);
    assert!(!row_enabled(&w, REMOVE));
    assert!(tip_says(&mut w, REMOVE, "The shapes selected are in no container"), "the tip says why");
    close_menu(&mut w);
    let refused = w.state_mut().execute("container.remove_member", &json!({"ids": [a]})).unwrap_err();
    assert!(refused.to_string().contains(&format!("shape {a} is in no container")), "{refused}");
}

/// The Container row opens for a lane and for a phase too, from the menus of their own: a person finds both rows, live or with a reason.
#[test]
fn the_menus_of_a_lane_and_of_a_phase_open_both_container_rows() {
    let mut d = drawing();
    for part in [d.lanes[0], d.phases[0]] {
        select(&mut d.w, &[part]);
        d.w.rest();
        crate::edit::text::editing::key(&mut d.w, egui::Key::F10, Modifiers::SHIFT);
        d.w.rest();
        assert!(d.w.state().element("menu.CanvasSwimlane").is_some(), "the menu of part {part} of the pool");
        hit(&mut d.w, "menu.CanvasContainer");
        for row in [ADD, REMOVE] {
            assert!(d.w.state().element(row).is_some(), "{row} of part {part}");
        }
        close_menu(&mut d.w);
        close_menu(&mut d.w);
    }
    assert_eq!(d.w.state().ui_panics(), 0);
}

#[test]
fn remove_from_container_takes_nothing_from_a_locked_container() {
    let mut d = drawing();
    run(&mut d.w, "container.lock", json!({"ids": [d.lanes[0]]}));
    let was = d.w.state_mut().execute("container.remove_member", &json!({"ids": [d.task]})).unwrap_err();
    assert!(was.to_string().contains(&format!("member of the locked container {}", d.lanes[0])), "{was}");
    let ties = run(&mut d.w, "container.info", json!({"ids": [d.task]}))["held_by"][0]["containers"].clone();
    assert_eq!(ties, json!([d.lanes[0], d.list, d.phases[0]]), "the shape keeps all its ties: none is left without the lane");
}

// ---- the status bar ------------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_status_bar_says_once_that_a_shape_moved_out_of_a_locked_container_stays_its_member() {
    let mut d = drawing();
    run(&mut d.w, "shape.set_text", json!({"id": d.lanes[0], "text": "Lane 1"}));
    run(&mut d.w, "container.lock", json!({"ids": [d.lanes[0]]}));
    run_command(&mut d.w, "shape.move", json!({"ids": [d.task], "dx": 0.0, "dy": -6.0}));
    let notice = d.w.state().notice().unwrap_or_default().to_owned();
    assert_eq!(notice, format!("Shape {} moved, and stays a member of the locked container Lane 1.", d.task));
    run_command(&mut d.w, "shape.move", json!({"ids": [d.task], "dx": 0.5, "dy": 0.0}));
    let notice = d.w.state().notice().unwrap_or_default().to_owned();
    assert!(!notice.contains("stays a member"), "it left the container once: {notice}");
    assert_eq!(d.w.state().ui_panics(), 0);
}
