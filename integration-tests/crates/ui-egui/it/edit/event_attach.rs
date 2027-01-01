//! An event dropped on the edge of an activity in the window attaches to it, and one dragged off lets go: the highlight of the side while the event is dragged from the Shapes
//! window or on the page, the drop and the release, the arrow keys, the two items of the event's menu, the words a screen reader hears and the text handle.
//! The pointer is given to egui as a person's would be; what is checked is the drawing the commands changed and what the window drew. Lengths are inches on a page at 1:1, 96 screen
//! points to an inch, so the glue distance of 10 points is about 0.104 inch.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellEdit, Connect, Owner, RowKey, SheetRef, Value as CellValue, WriteOrigin};
use diacraft_engine::draw::attached::{AttachPlace, Side, attached_activity, attached_to};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::theme::Tokens;
use egui::accesskit::Role;
use egui::{Key, Modifiers, Pos2, Shape};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use crate::edit::list_place::classifier_lists::{hold_drag, hold_tile, last_undo, release, undo_steps};
use crate::edit::text::editing::{at, edit_window, frame_of, key, shape_ids};
use crate::support::{Rest, Window, click, elements_named, fast_window, move_to, run_command};

/// The middle of the Task.
const TASK: (f64, f64) = (4.0, 5.0);
/// A place well away from everything.
const AWAY: (f64, f64) = (8.0, 5.0);
/// Three screen points and thirty, as inches of the page at 100%.
const NEAR: f64 = 3.0 / 96.0;
const FAR: f64 = 30.0 / 96.0;
/// The tile of the event that is dragged.
const TILE: &str = "Intermediate Event";

fn execute(w: &mut Window, id: &str, params: Value) -> Value {
    let answer = w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("`{id}` failed: {e}"));
    w.rest();
    answer
}

fn drop_by_command(w: &mut Window, master: &str, (x, y): (f64, f64)) -> u32 {
    let answer = execute(w, "shape.drop", json!({"master": master, "stencil": "bpmn", "page": 1, "x": x, "y": y}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// A window with the BPMN stencil on view, Snap off (a drag lands where the pointer is unless it attaches) and the Task "Check the request" at [`TASK`].
fn bpmn_window() -> (Window, u32) {
    let mut w = edit_window([1400.0, 900.0]);
    run_command(&mut w, "snap.set", json!({"snap": false}));
    run_command(&mut w, "stencil.open", json!({"id": "bpmn"}));
    run_command(&mut w, "window.stencil", json!({"stencil": "bpmn"}));
    let task = drop_by_command(&mut w, "bpmn.task", TASK);
    execute(&mut w, "shape.set_text", json!({"id": task, "page": 1, "text": "Check the request"}));
    w.state_mut().select(&[]);
    w.rest();
    (w, task)
}

/// Left, bottom, right and top of a shape.
fn sides(w: &Window, id: u32) -> (f64, f64, f64, f64) {
    let (x, y, width, height) = frame_of(w, id);
    (x, y, x + width, y + height)
}

fn middle(w: &Window, id: u32) -> (f64, f64) {
    let (left, bottom, right, top) = sides(w, id);
    ((left + right) / 2.0, (bottom + top) / 2.0)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 2.0e-3
}

fn attached_side(w: &Window, event: u32) -> Option<(u32, Side)> {
    let doc = w.state().session().document().unwrap();
    attached_to(doc, 1, event).map(|at| (at.activity, at.side))
}

fn highlight(w: &Window) -> Option<AttachPlace> {
    w.state().attach_places()
}

fn notice(w: &Window) -> String {
    w.state().notice().unwrap_or_default().to_owned()
}

/// The lines of the last frame drawn 3 points wide in the theme's glue colour, as screen points: the highlight is the only one on the page.
fn painted_sides(w: &Window, tokens: &Tokens) -> Vec<[Pos2; 2]> {
    fn walk(shape: &Shape, tokens: &Tokens, out: &mut Vec<[Pos2; 2]>) {
        match shape {
            Shape::LineSegment { points, stroke } if stroke.color == tokens.glue_on && (stroke.width - 3.0).abs() < 1.0e-3 => out.push(*points),
            Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, tokens, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &w.output().shapes {
        walk(&clipped.shape, tokens, &mut out);
    }
    out
}

/// Holds that the side from `a` to `b`, in inches of the page, is lit in the theme's colours.
fn assert_lit(w: &Window, a: (f64, f64), b: (f64, f64)) {
    let (a, b) = (at(w, a.0, a.1), at(w, b.0, b.1));
    let found = painted_sides(w, &Tokens::get(&w.ctx));
    assert!(found.iter().any(|[p, q]| (*p - a).length() < 1.0 && (*q - b).length() < 1.0), "no side painted {a:?} to {b:?}: {found:?}");
}

/// The event that a drop from the Shapes window of the tile at `place` makes.
fn drop_tile_at(w: &mut Window, place: (f64, f64)) -> u32 {
    let before = shape_ids(w);
    let held = hold_tile(w, TILE, place);
    release(w, held);
    *shape_ids(w).iter().find(|id| !before.contains(id)).expect("the drop made an event")
}

/// Drags the shape `id` so that its middle is at `to`, and lets go. → whether the side was lit while it was held.
fn move_event(w: &mut Window, id: u32, to: (f64, f64)) -> bool {
    w.state_mut().select(&[id]);
    w.rest();
    let from = middle(w, id);
    let held = hold_drag(w, from, to);
    let lit = highlight(w).is_some();
    release(w, held);
    lit
}

/// An event let go from the Shapes window with its middle 3 points off the bottom of a Task is attached, in one undo step, and the side lit while it was held.
#[test]
fn a_tile_let_go_three_points_off_the_bottom_edge_attaches_in_one_step() {
    let (mut w, task) = bpmn_window();
    let (left, bottom, right, _) = sides(&w, task);
    let steps = undo_steps(&w);
    let held = hold_tile(&mut w, TILE, (left + 0.3, bottom - NEAR));
    let place = highlight(&w).expect("the side is lit while the tile is held");
    assert_eq!((place.activity, place.edge), (task, Side::Bottom));
    assert_lit(&w, (left, bottom), (right, bottom));
    release(&mut w, held);
    let event = *shape_ids(&w).iter().find(|id| **id != task).unwrap();
    assert_eq!(attached_side(&w, event), Some((task, Side::Bottom)));
    assert!(near(middle(&w, event).1, bottom), "the middle is on the line: {:?}", middle(&w, event));
    assert_eq!(undo_steps(&w), steps + 1, "{:?}", last_undo(&w));
    assert_eq!(notice(&w), "Attached to Check the request.");
    assert!(highlight(&w).is_none());
}

#[test]
fn a_tile_let_go_thirty_points_off_the_edge_is_not_attached() {
    let (mut w, task) = bpmn_window();
    let (left, bottom, ..) = sides(&w, task);
    let held = hold_tile(&mut w, TILE, (left + 0.3, bottom - FAR));
    assert!(highlight(&w).is_none());
    release(&mut w, held);
    let event = *shape_ids(&w).iter().find(|id| **id != task).unwrap();
    assert_eq!(attached_side(&w, event), None);
    assert!(near(middle(&w, event).1, bottom - FAR), "{:?}", middle(&w, event));
}

#[test]
fn an_attached_event_dragged_to_the_right_side_is_attached_there_and_dragged_off_it_lets_go() {
    let (mut w, task) = bpmn_window();
    let (left, bottom, right, top) = sides(&w, task);
    let event = drop_tile_at(&mut w, (left + 0.3, bottom - NEAR));
    let steps = undo_steps(&w);
    assert!(move_event(&mut w, event, (right + NEAR, (bottom + top) / 2.0)), "the right side lights");
    assert_eq!(attached_side(&w, event), Some((task, Side::Right)));
    assert!(near(middle(&w, event).0, right), "{:?}", middle(&w, event));
    assert_eq!((undo_steps(&w), notice(&w).as_str()), (steps + 1, "Attached to Check the request."), "{:?}", last_undo(&w));
    assert!(!move_event(&mut w, event, AWAY));
    assert_eq!(attached_side(&w, event), None);
    assert_eq!(notice(&w), "No longer attached.");
}

#[test]
fn a_task_dragged_takes_its_event_along() {
    let (mut w, task) = bpmn_window();
    let (left, bottom, ..) = sides(&w, task);
    let event = drop_tile_at(&mut w, (left + 0.3, bottom - NEAR));
    let before = (middle(&w, task), middle(&w, event));
    assert!(!move_event(&mut w, task, (TASK.0 + 2.0, TASK.1 - 1.0)), "a Task is no event");
    let after = (middle(&w, task), middle(&w, event));
    assert!(near(after.0.0 - before.0.0, after.1.0 - before.1.0) && near(after.0.1 - before.0.1, after.1.1 - before.1.1), "{before:?} {after:?}");
    assert_eq!(attached_side(&w, event), Some((task, Side::Bottom)));
}

/// Two events selected and dragged show no highlight, and neither is attached.
#[test]
fn two_events_dragged_together_light_nothing() {
    let (mut w, task) = bpmn_window();
    let (left, bottom, ..) = sides(&w, task);
    let (first, second) = (drop_by_command(&mut w, "bpmn.intermediate-event", AWAY), drop_by_command(&mut w, "bpmn.intermediate-event", (8.0, 3.0)));
    w.state_mut().select(&[first, second]);
    w.rest();
    let from = middle(&w, first);
    let held = hold_drag(&mut w, from, (left + 0.3, bottom - NEAR));
    assert!(highlight(&w).is_none());
    release(&mut w, held);
    assert_eq!((attached_side(&w, first), attached_side(&w, second)), (None, None));
}

/// With the glue switch off nothing lights and nothing attaches.
#[test]
fn the_glue_switch_off_lights_nothing() {
    let (mut w, task) = bpmn_window();
    let (left, bottom, ..) = sides(&w, task);
    run_command(&mut w, "snap.set", json!({"glue": false}));
    let held = hold_tile(&mut w, TILE, (left + 0.3, bottom - NEAR));
    assert!(highlight(&w).is_none());
    release(&mut w, held);
    let event = *shape_ids(&w).iter().find(|id| **id != task).unwrap();
    assert_eq!(attached_side(&w, event), None);
}

/// A Task dragged onto the outline of another Task does nothing of the kind.
#[test]
fn a_task_dragged_onto_the_outline_of_a_task_is_not_attached() {
    let (mut w, task) = bpmn_window();
    let other = drop_by_command(&mut w, "bpmn.task", AWAY);
    let (_, bottom, ..) = sides(&w, task);
    w.state_mut().select(&[other]);
    w.rest();
    let from = middle(&w, other);
    let held = hold_drag(&mut w, from, (TASK.0, bottom));
    assert!(highlight(&w).is_none());
    release(&mut w, held);
    assert!(w.state().session().document().unwrap().pages.get(0).unwrap().connects.is_empty());
}

/// An event on the edge of an Expanded Sub-Process is its member, tied under both codes, and the same side lights.
#[test]
fn an_event_on_the_edge_of_an_expanded_sub_process_is_its_member_under_both_codes() {
    let (mut w, task) = bpmn_window();
    execute(&mut w, "shape.delete", json!({"ids": [task]}));
    let sub = drop_by_command(&mut w, "bpmn.expanded-sub-process", TASK);
    w.state_mut().select(&[]);
    w.rest();
    let (left, bottom, right, _) = sides(&w, sub);
    let held = hold_tile(&mut w, TILE, (left + 0.8, bottom - NEAR));
    let place = highlight(&w).expect("an expanded sub-process takes an event");
    assert_eq!((place.activity, place.edge), (sub, Side::Bottom));
    assert_lit(&w, (left, bottom), (right, bottom));
    release(&mut w, held);
    let event = *shape_ids(&w).iter().find(|id| **id != sub).unwrap();
    let doc = w.state().session().document().unwrap();
    assert_eq!(attached_activity(doc, 1, event), Some(sub));
    assert!(attached_to(doc, 1, event).is_none(), "a member, with no record");
    let ties = execute(&mut w, "sheet.cell", json!({"id": event, "cell": "Relationships"}));
    let formula = ties["formula"].as_str().unwrap_or_default();
    assert!(formula.contains("DEPENDSON(4,") && formula.contains("DEPENDSON(10,"), "{ties}");
}

/// Arrow keys that move an attached event off its activity take it off, and the window says so.
#[test]
fn an_arrow_key_takes_an_attached_event_off_its_activity() {
    let (mut w, task) = bpmn_window();
    let (left, bottom, ..) = sides(&w, task);
    let event = drop_tile_at(&mut w, (left + 0.3, bottom - NEAR));
    w.state_mut().select(&[event]);
    w.rest();
    // A press is a tick of 1/32 inch, and an event stays on within 10 points of the outline: up to eight presses take it off.
    for _ in 0..8 {
        key(&mut w, Key::ArrowDown, Modifiers::NONE);
        if attached_side(&w, event).is_none() {
            break;
        }
    }
    assert_eq!(attached_side(&w, event), None);
    assert_eq!(notice(&w), "No longer attached.");
}

/// The text handle of an event that a person gave a handle to be seen (its master's is hidden, M8) is its own while the pin of the event is glued: it is shown, and the name is
/// moved by it.
#[test]
fn the_text_handle_of_an_attached_event_is_shown() {
    let (mut w, task) = bpmn_window();
    let (left, bottom, ..) = sides(&w, task);
    let event = drop_tile_at(&mut w, (left + 0.3, bottom - NEAR));
    execute(&mut w, "sheet.set_cell", json!({"id": event, "page": 1, "cell": "Controls.Row_1.YCon", "formula": "2"}));
    let attached = |w: &Window| attached_activity(w.state().session().document().unwrap(), 1, event);
    assert_eq!(attached(&w), Some(task));
    w.state_mut().select(&[event]);
    w.rest();
    assert_eq!(elements_named(&w, "shape.control.").len(), 1);
    execute(&mut w, "sheet.set_cell", json!({"id": event, "page": 1, "cell": "Controls.Row_1.X", "formula": "Width*2"}));
    assert_eq!(attached(&w), Some(task), "a name that is moved leaves the event attached");
}

/// The text handle of an event of a file that is glued by it holds the glue, so it is not shown while the event is attached; it is once the event is free.
#[test]
fn the_text_handle_that_an_event_is_glued_by_is_not_shown() {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let mut drop = |master: &str, x: f64, y: f64| {
        let made = s.execute("shape.drop", &json!({"master": master, "stencil": "bpmn", "page": 1, "x": x, "y": y})).unwrap();
        u32::try_from(made["id"].as_u64().unwrap()).unwrap()
    };
    let (task, event) = (drop("bpmn.task", TASK.0, TASK.1), drop("bpmn.intermediate-event", TASK.0, TASK.1 - 0.375));
    s.edit("test: an event glued by its text handle", |d| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), event).unwrap());
        let point = format!("LOC(PNT(Sheet.{task}!Connections.X11,Sheet.{task}!Connections.Y11))");
        for (cell, formula) in [("X", point.as_str()), ("Y", point.as_str()), ("YCon", "2")] {
            let addr = CellAddr::in_row("Control", None, RowKey::name("Row_1"), cell);
            let cell = Cell::with_formula(formula, Some(CellValue::from_text(if cell == "YCon" { "2" } else { "0.15625" })));
            d.write_cell(&sheet, &addr, CellEdit::Cell(cell), WriteOrigin::Automation).unwrap();
        }
        let at = d.pages.iter().position(|page| page.id == 1).unwrap();
        Arc::make_mut(d.pages.get_mut(at).unwrap()).connects.push(Connect {
            from_sheet: event,
            from_cell: Some("Controls.Row_1".into()),
            from_part: Some(100),
            to_sheet: task,
            to_cell: Some("Connections.X11".into()),
            to_part: Some(110),
            ..Connect::default()
        });
        Ok(())
    })
    .unwrap();
    let mut w = fast_window(DiacraftApp::new(s, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    assert_eq!(attached_to(w.state().session().document().unwrap(), 1, event).map(|at| (at.activity, at.is_by_pin)), Some((task, false)));
    w.state_mut().select(&[event]);
    w.rest();
    assert!(elements_named(&w, "shape.control.").is_empty(), "{:?}", elements_named(&w, "shape.control."));
    execute(&mut w, "bpmn.detach_event", json!({"id": event, "page": 1}));
    w.state_mut().select(&[event]);
    w.rest();
    assert_eq!(elements_named(&w, "shape.control.").len(), 1);
}

fn menu_item(w: &Window, row: &str) -> (egui::Rect, bool) {
    let found = w.state().element(&format!("menu.ShapeAction.{row}"));
    found.map(|e| (e.rect, e.enabled)).unwrap_or_else(|| panic!("{row} is not drawn: {:?}", elements_named(w, "menu.")))
}

fn open_menu(w: &mut Window, id: u32) {
    w.state_mut().select(&[id]);
    w.rest();
    let (x, y) = middle(w, id);
    let pos = at(w, x, y);
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

fn choose(w: &mut Window, row: &str) {
    let pos = menu_item(w, row).0.center();
    click(w, pos);
    w.rest();
}

/// The two items of the menu of an event that lies on an outline, then of an attached one, and of one that lies nowhere.
#[test]
fn the_menu_attaches_and_detaches_an_event() {
    let (mut w, task) = bpmn_window();
    let (left, bottom, ..) = sides(&w, task);
    let event = drop_by_command(&mut w, "bpmn.intermediate-event", (left + 0.3, bottom));
    assert_eq!(attached_side(&w, event), None, "a drop without attach attaches nothing");
    open_menu(&mut w, event);
    assert_eq!((menu_item(&w, "AttachToActivity").1, menu_item(&w, "DetachFromActivity").1), (true, false));
    choose(&mut w, "AttachToActivity");
    assert_eq!(attached_side(&w, event), Some((task, Side::Bottom)));
    assert_eq!(notice(&w), "Attached to Check the request.");
    open_menu(&mut w, event);
    assert_eq!((menu_item(&w, "AttachToActivity").1, menu_item(&w, "DetachFromActivity").1), (false, true));
    choose(&mut w, "DetachFromActivity");
    assert_eq!(attached_side(&w, event), None);
    assert_eq!(notice(&w), "No longer attached.");
    let apart = drop_by_command(&mut w, "bpmn.intermediate-event", AWAY);
    open_menu(&mut w, apart);
    assert_eq!((menu_item(&w, "AttachToActivity").1, menu_item(&w, "DetachFromActivity").1), (false, false));
}

/// The two items are the window's own words, so they are in its language.
#[test]
fn the_items_of_an_events_menu_are_in_the_language_of_the_window() {
    let (mut w, _) = bpmn_window();
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    let event = drop_by_command(&mut w, "bpmn.intermediate-event", AWAY);
    open_menu(&mut w, event);
    for words in ["An Aktivität anheften", "Von Aktivität lösen"] {
        assert!(w.query_by_label(words).is_some(), "the menu has no item `{words}`");
    }
}

/// An activity without words is named as the task.
#[test]
fn an_activity_without_words_is_the_task() {
    let (mut w, task) = bpmn_window();
    execute(&mut w, "shape.set_text", json!({"id": task, "page": 1, "text": ""}));
    let (left, bottom, ..) = sides(&w, task);
    drop_tile_at(&mut w, (left + 0.3, bottom - NEAR));
    assert_eq!(notice(&w), "Attached to the task.");
}

/// A screen reader hears what an attached event is attached to.
#[test]
fn a_screen_reader_hears_what_an_event_is_attached_to() {
    let (mut w, task) = bpmn_window();
    let (left, bottom, ..) = sides(&w, task);
    let event = drop_tile_at(&mut w, (left + 0.3, bottom - NEAR));
    w.state_mut().select(&[event]);
    w.rest();
    let drawing: Vec<String> = w.query_all(By::new().role(Role::Canvas)).map(|node| node.accesskit_node().value().unwrap_or_default()).collect();
    assert!(drawing.iter().any(|words| words.ends_with(", attached to Check the request")), "{drawing:?}");
}

/// The highlight is drawn in each theme's own glue colour.
#[test]
fn the_highlight_is_drawn_in_the_light_and_the_dark_theme() {
    for theme in ["light", "dark"] {
        let (mut w, task) = bpmn_window();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        let (left, bottom, right, _) = sides(&w, task);
        let held = hold_tile(&mut w, TILE, (left + 0.3, bottom - NEAR));
        assert!(highlight(&w).is_some(), "{theme}");
        assert_lit(&w, (left, bottom), (right, bottom));
        release(&mut w, held);
    }
}
