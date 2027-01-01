//! Align Shapes in the window: F8 opens it, the search box finds it, OK is one step for both directions and the guide (and vector;
//!`docs/commands/window.md`).

use std::path::PathBuf;

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers};
use serde_json::{Value, json};

use crate::edit::guides::guides::{bounds, guides, held_to, near};
use crate::edit::text::editing::{edit_window, key};
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, click, fast_window_with, run_command};

/// Presses the element `name` and waits.
fn click_on(w: &mut Window, name: &str) {
    let pos = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, pos);
    w.rest();
}

fn dialog(w: &Window) -> Value {
    w.state().window_state()["alignShapesDialog"].clone()
}

fn label(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn middle(w: &Window, id: u32) -> (f64, f64) {
    let b = bounds(w, id);
    ((b.0 + b.2) / 2.0, (b.1 + b.3) / 2.0)
}

fn put(w: &mut Window, x: f64, y: f64) -> u32 {
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": y})).unwrap();
    u32::try_from(dropped["id"].as_u64().unwrap()).unwrap()
}

/// The vector's three squares of 1 by 1 in, drawn A (2, 2), B (4, 5), C (6, 8) and chosen in the order B, A, C.
fn window_with_three() -> (Window, [u32; 3]) {
    let mut w = edit_window([1400.0, 900.0]);
    let ids = [(2.0, 2.0), (4.0, 5.0), (6.0, 8.0)].map(|(x, y)| {
        let id = put(&mut w, x, y);
        w.state_mut().execute("shape.resize", &json!({"id": id, "x": x - 0.5, "y": y - 0.5, "width": 1.0, "height": 1.0})).unwrap();
        id
    });
    run_command(&mut w, "edit.select", json!({"ids": [ids[1], ids[0], ids[2]]}));
    w.rest();
    (w, ids)
}

#[test]
fn f8_opens_the_dialog_with_none_twice_and_ok_aligns_both_ways_in_one_step() {
    let (mut w, ids) = window_with_three();
    key(&mut w, Key::F8, Modifiers::NONE);
    assert_eq!(dialog(&w), json!({"vertical": "none", "horizontal": "none", "guide": false}), "both begin with None and the box clear");
    for name in [
        "alignshapes.vertical.top",
        "alignshapes.vertical.middle",
        "alignshapes.vertical.bottom",
        "alignshapes.vertical.none",
        "alignshapes.horizontal.left",
        "alignshapes.horizontal.center",
        "alignshapes.horizontal.right",
        "alignshapes.horizontal.none",
        "alignshapes.guide",
        "alignshapes.ok",
        "alignshapes.cancel",
        "dialog.help.align_shapes",
    ] {
        assert!(w.state().element(name).is_some(), "{name} is drawn");
    }
    click_on(&mut w, "alignshapes.vertical.top");
    click_on(&mut w, "alignshapes.horizontal.left");
    assert_eq!(dialog(&w), json!({"vertical": "top", "horizontal": "left", "guide": false}));
    let before = steps(&w);
    click_on(&mut w, "alignshapes.ok");
    assert_eq!(dialog(&w), Value::Null);
    assert_eq!((steps(&w), label(&w).as_deref()), (before + 1, Some("Align Shapes")), "one step for both directions");
    for id in ids {
        let got = middle(&w, id);
        assert!(near(got.0, 4.0, 1e-6) && near(got.1, 5.0, 1e-6), "{id}: {got:?}");
    }
    assert!(guides(&w).is_empty(), "the box was not ticked");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn with_one_shape_the_command_is_greyed_in_words_and_f8_opens_nothing() {
    let (mut w, ids) = window_with_three();
    run_command(&mut w, "edit.select", json!({"ids": [ids[0]]}));
    w.rest();
    let why = w.state().command_enabled("window.alignShapes").expect_err("greyed below two shapes");
    assert!(why.contains("two shapes or more"), "{why}");
    key(&mut w, Key::F8, Modifiers::NONE);
    assert_eq!(dialog(&w), Value::Null);
}

#[test]
fn ok_with_none_twice_closes_and_makes_no_step_and_cancel_and_escape_change_nothing() {
    let (mut w, ids) = window_with_three();
    let before = (steps(&w), ids.map(|id| bounds(&w, id)));
    for close in ["alignshapes.ok", "alignshapes.cancel"] {
        key(&mut w, Key::F8, Modifiers::NONE);
        click_on(&mut w, "alignshapes.guide");
        click_on(&mut w, close);
        assert_eq!(dialog(&w), Value::Null, "{close}");
        assert_eq!((steps(&w), ids.map(|id| bounds(&w, id))), before, "{close}: nothing changed");
    }
    key(&mut w, Key::F8, Modifiers::NONE);
    click_on(&mut w, "alignshapes.horizontal.left");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(dialog(&w), Value::Null);
    assert_eq!((steps(&w), ids.map(|id| bounds(&w, id))), before);
    assert!(guides(&w).is_empty());
}

#[test]
fn the_box_makes_a_guide_and_the_status_bar_says_how_many_no_guide_holds() {
    let (mut w, ids) = window_with_three();
    let turned = put(&mut w, 7.0, 3.0);
    w.state_mut().execute("shape.rotate", &json!({"ids": [turned], "by": 30.0})).unwrap();
    let line = w.state_mut().execute("shape.draw", &json!({"page": 1, "tool": "line", "points": [[8.0, 1.0], [9.0, 1.5]]})).unwrap();
    run_command(&mut w, "edit.select", json!({"ids": [ids[1], ids[0], ids[2], turned, line["id"]]}));
    w.rest();
    key(&mut w, Key::F8, Modifiers::NONE);
    click_on(&mut w, "alignshapes.horizontal.left");
    click_on(&mut w, "alignshapes.guide");
    click_on(&mut w, "alignshapes.ok");
    let made = guides(&w);
    assert_eq!(made.len(), 1, "one line guide for one direction: {made:?}");
    assert!(near(made[0].at, 3.5, 1e-6), "at B's left side: {made:?}");
    let mut held = held_to(&w, made[0].id);
    held.sort_unstable();
    let mut want = ids.to_vec();
    want.push(turned);
    want.sort_unstable();
    assert_eq!(held, want, "the turned shape too, and not the line, which is aligned");
    assert!(near(bounds(&w, u32::try_from(line["id"].as_u64().unwrap()).unwrap()).0, 3.5, 1e-6));
    let said = w.state().notice().unwrap_or_default().to_owned();
    assert!(said.contains("1 shape is not glued to the guide"), "{said:?}");
}

#[test]
fn the_search_box_finds_the_dialog_and_runs_it() {
    let (mut w, _) = window_with_three();
    let answer = w.state_mut().execute("window.search", &json!({"query": "align shapes"})).unwrap();
    w.rest();
    let rows = answer["rows"].as_array().unwrap();
    let n = rows.iter().position(|r| r["id"] == "window.alignShapes").unwrap_or_else(|| panic!("no row for the dialog: {rows:?}"));
    assert_eq!(rows[n]["label"], "Align Shapes");
    w.state_mut().execute("window.search", &json!({"run": n})).unwrap();
    w.rest();
    assert_eq!(dialog(&w)["vertical"], "none", "the row opens it");
}

#[test]
fn f4_does_align_shapes_again_with_the_choices_of_that_time_and_with_nothing_selected_says_why() {
    let (mut w, ids) = window_with_three();
    let (a, b) = (put(&mut w, 8.0, 3.0), put(&mut w, 9.0, 6.0));
    run_command(&mut w, "edit.select", json!({"ids": [ids[1], ids[0]]}));
    w.rest();
    key(&mut w, Key::F8, Modifiers::NONE);
    click_on(&mut w, "alignshapes.vertical.top");
    click_on(&mut w, "alignshapes.horizontal.left");
    click_on(&mut w, "alignshapes.guide");
    click_on(&mut w, "alignshapes.ok");
    run_command(&mut w, "edit.select", json!({"ids": [a, b]}));
    w.rest();
    let before = steps(&w);
    key(&mut w, Key::F4, Modifiers::NONE);
    w.rest();
    assert_eq!((steps(&w), label(&w).as_deref()), (before + 1, Some("Align Shapes")), "one step more");
    let (at_a, at_b) = (bounds(&w, a), bounds(&w, b));
    assert!(near(at_b.0, at_a.0, 1e-6) && near(at_b.3, at_a.3, 1e-6), "left and top again: {at_a:?} {at_b:?}");
    let points = w.state_mut().execute("guide.list", &json!({"page": 1})).unwrap()["points"].as_array().unwrap().len();
    assert_eq!(points, 2, "the box was ticked then, so there is a guide again");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().selection().is_empty());
    let (before, places) = (steps(&w), [a, b].map(|id| bounds(&w, id)));
    key(&mut w, Key::F4, Modifiers::NONE);
    let said = w.state().notice().unwrap_or_default().to_lowercase();
    assert!(said.contains("nothing is selected"), "{said:?}");
    assert_eq!((steps(&w), [a, b].map(|id| bounds(&w, id))), (before, places), "nothing changed");
}

/// Pictures of the dialog, of the guide it makes and of what Select All marks, light and dark, in a wide and a narrow window, written to the folder `ALIGN_SHOTS` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of Align Shapes to ALIGN_SHOTS, for a person to look at"]
fn a_look_at_align_shapes() {
    let dir = PathBuf::from(std::env::var_os("ALIGN_SHOTS").expect("ALIGN_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for (theme, size, wide) in [
        ("light", [1280.0_f32, 900.0], "wide"),
        ("dark", [1280.0, 900.0], "wide"),
        ("light", [640.0, 480.0], "narrow"),
        ("dark", [640.0, 480.0], "narrow"),
    ] {
        let textures = Textures::default();
        let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
        let mut w = fast_window_with(app, size, textures.clone());
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        let ids = [(2.0, 2.0), (4.0, 5.0), (6.0, 7.0)].map(|(x, y)| put(&mut w, x, y));
        run_command(&mut w, "edit.select", json!({"ids": [ids[1], ids[0], ids[2]]}));
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{theme}-{wide}-{name}.png")), paint(w, &textures));
        key(&mut w, Key::F8, Modifiers::NONE);
        w.rest();
        shot(&w, "1-dialog-as-it-opens");
        click_on(&mut w, "alignshapes.vertical.top");
        click_on(&mut w, "alignshapes.horizontal.left");
        click_on(&mut w, "alignshapes.guide");
        shot(&w, "2-dialog-top-left-and-the-box");
        click_on(&mut w, "alignshapes.ok");
        shot(&w, "3-after-ok-with-the-guide-point");
        key(&mut w, Key::Escape, Modifiers::NONE);
        key(&mut w, Key::A, Modifiers::COMMAND);
        w.rest();
        shot(&w, "4-select-all-takes-the-guide");
        assert_eq!(w.state().ui_panics(), 0);
    }
}
