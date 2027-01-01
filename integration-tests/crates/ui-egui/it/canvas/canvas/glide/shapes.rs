//! Shapes that a layout moves: where they are painted while time passes, and what ends their way.

use diacraft_ui_egui::canvas::picture::REST_AFTER;
use diacraft_ui_egui::work;
use egui::{Event, Key, Modifiers};
use serde_json::json;

use super::*;
use crate::support::{button, call, controlled_with, move_to};

#[test]
fn a_shape_that_align_moves_glides_quick_at_first_and_slow_at_the_end() {
    let textures = Textures::default();
    let mut w = gliding_window([1280.0, 900.0], &textures, |app| app);
    let ids = blue_and_red(&mut w);
    assert_red_at(&w, &textures, (6.0, 3.0), "before the command");
    align_left(&mut w, &ids);
    assert_eq!(pin_of(&w, ids[1]), (2.0, 3.0), "the drawing has the shape at its new place at once");
    assert!(gliding(&w));
    assert_red_at(&w, &textures, (6.0, 3.0), "at the start");
    // Half the time is seven eighths of the way: 4 inches less 3.5.
    after(&mut w, 100);
    assert_red_at(&w, &textures, (2.5, 3.0), "in the middle");
    after(&mut w, 60);
    assert_red_at(&w, &textures, (2.0 + 4.0 * 0.008, 3.0), "near the end");
    assert!(gliding(&w));
    after(&mut w, 40);
    assert!(!gliding(&w), "it lasts 200 milliseconds");
    assert_red_at(&w, &textures, (2.0, 3.0), "at the end");
    w.rest();
}

#[test]
fn a_glide_begins_as_the_page_was_and_ends_as_it_is() {
    let textures = Textures::default();
    let mut w = gliding_window([1280.0, 900.0], &textures, |app| app);
    let ids = blue_and_red(&mut w);
    // A line glued to both, which is laid anew; words; a shadow past the shape's box; a shape that stays.
    run_command(&mut w, "connector.add", json!({"page": 1, "from": {"id": ids[0]}, "to": {"id": ids[1]}}));
    run_command(&mut w, "shape.set_text", json!({"page": 1, "id": ids[1], "text": "On its way"}));
    run_command(&mut w, "shape.shadow", json!({"page": 1, "ids": [ids[1]], "preset": "bottom_right", "distance": 40}));
    drop_box(&mut w, (7.0, 6.5), "#00FF00");
    let was = paint(&w, &textures);
    align_left(&mut w, &ids);
    let start = paint(&w, &textures);
    // The line lies under the shapes while they move, so a few pixels at its ends are other ones.
    let few = differing(&w, &was, &start);
    assert!(few < 120, "{few} pixels differ from the page as it was");
    after(&mut w, 100);
    let middle = paint(&w, &textures);
    assert!(differing(&w, &was, &middle) > 5_000, "something moved");
    after(&mut w, 99);
    assert!(gliding(&w));
    let last = paint(&w, &textures);
    after(&mut w, 1);
    assert!(!gliding(&w));
    let is = paint(&w, &textures);
    let few = differing(&w, &last, &is);
    assert!(few < 120, "{few} pixels differ from the page as it is");
}

#[test]
fn the_layouts_glide_and_the_commands_that_are_none_jump() {
    let layouts = [
        ("page.relayout", json!({"page": 1, "style": "flowchart"})),
        ("shape.autoalign", json!({"page": 1})),
        ("shape.autospace", json!({"page": 1})),
        ("shape.autoalign_space", json!({"page": 1})),
    ];
    for (command, params) in layouts {
        let textures = Textures::default();
        let mut w = gliding_window([1280.0, 900.0], &textures, |app| app);
        let ids = [(2.0, 6.0), (3.7, 6.2), (5.6, 5.8)].map(|at| drop_box(&mut w, at, "#FF0000"));
        for pair in ids.windows(2) {
            run_command(&mut w, "connector.add", json!({"page": 1, "from": {"id": pair[0]}, "to": {"id": pair[1]}}));
        }
        let before = ids.map(|id| pin_of(&w, id));
        run_and_step(&mut w, command, params);
        assert_ne!(ids.map(|id| pin_of(&w, id)), before, "`{command}` moves something");
        assert!(gliding(&w), "`{command}` glides");
        after(&mut w, 200);
        assert!(!gliding(&w));
    }
    let textures = Textures::default();
    let mut w = gliding_window([1280.0, 900.0], &textures, |app| app);
    let ids = blue_and_red(&mut w);
    for (command, params) in [
        ("shape.move_by", json!({"page": 1, "ids": [ids[1]], "dx": 0.5, "dy": 0.0})),
        ("shape.move", json!({"page": 1, "ids": [ids[1]], "dx": 0.0, "dy": 0.5})),
        ("shape.drop", json!({"page": 1, "master": "rectangle", "x": 7.0, "y": 7.0})),
    ] {
        run_and_step(&mut w, command, params);
        assert!(!gliding(&w), "`{command}` jumps");
    }
}

#[test]
fn an_undo_jumps_and_one_in_the_middle_of_a_glide_ends_it() {
    let textures = Textures::default();
    let mut w = gliding_window([1280.0, 900.0], &textures, |app| app);
    let ids = blue_and_red(&mut w);
    align_left(&mut w, &ids);
    after(&mut w, 50);
    assert!(gliding(&w));
    run_and_step(&mut w, "edit.undo", json!({}));
    assert!(!gliding(&w));
    assert_red_at(&w, &textures, (6.0, 3.0), "the old place, at once");
    run_and_step(&mut w, "edit.redo", json!({}));
    assert!(!gliding(&w), "a redo jumps too");
    assert_red_at(&w, &textures, (2.0, 3.0), "the new place, at once");
}

#[test]
fn a_press_a_key_and_a_command_in_the_middle_end_a_glide_and_the_pointer_does_not() {
    let textures = Textures::default();
    let mut w = gliding_window([1280.0, 900.0], &textures, |app| app);
    let ids = blue_and_red(&mut w);
    let pointer = bare(&w);
    type Act = fn(&mut Window, egui::Pos2);
    let acts: [(&str, Act); 4] = [
        ("a press", |w, at| drop(button(w, at, true))),
        ("a key", |w, _| {
            let key = Event::Key { key: Key::F13, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE };
            w.input_mut().events.push(key);
            w.step();
        }),
        ("a command", |w, _| run_and_step(w, "view.zoom", json!({"percent": 100}))),
        ("the wheel", |w, _| {
            let turn = Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: egui::vec2(0.0, 0.0),
                phase: egui::TouchPhase::Move,
                modifiers: Modifiers::NONE,
                source: egui::MouseWheelSource::Unknown,
            };
            w.input_mut().events.push(turn);
            w.step();
        }),
    ];
    for (what, act) in acts {
        align_left(&mut w, &ids);
        after(&mut w, 50);
        move_to(&mut w, pointer);
        assert!(gliding(&w), "the pointer may move");
        act(&mut w, pointer);
        assert!(!gliding(&w), "{what} ends it");
        assert_red_at(&w, &textures, (2.0, 3.0), what);
        button(&mut w, pointer, false);
        run_command(&mut w, "edit.undo", json!({}));
    }
}

#[test]
fn a_press_in_the_middle_picks_the_shape_where_it_is_and_not_where_it_is_painted() {
    let textures = Textures::default();
    let mut w = gliding_window([1280.0, 900.0], &textures, |app| app);
    let ids = blue_and_red(&mut w);
    align_left(&mut w, &ids);
    after(&mut w, 20);
    let place = at(&w, 2.0, 3.0);
    button(&mut w, place, true);
    button(&mut w, place, false);
    assert_eq!(w.state().window_state()["selection"], json!([ids[1]]));
}

#[test]
fn with_the_setting_off_or_a_wish_for_less_movement_everything_jumps() {
    let asked = |answer: Option<bool>| move |app: DiacraftApp| app.with_less_movement(move || answer);
    for (what, answer, on, glides) in [
        ("nothing is wished", Some(false), true, true),
        ("the setting is off", Some(false), false, false),
        ("the person wants less movement", Some(true), true, false),
        ("the system has not answered", None, true, false),
    ] {
        let textures = Textures::default();
        let mut w = gliding_window([1280.0, 900.0], &textures, asked(answer));
        let ids = blue_and_red(&mut w);
        run_command(&mut w, "window.transitions", json!({"on": on}));
        align_left(&mut w, &ids);
        let state = w.state().window_state()["transitions"].clone();
        assert_eq!(state, json!({"on": on, "lessMovement": answer, "gliding": glides}), "{what}");
        if !glides {
            assert_red_at(&w, &textures, (2.0, 3.0), what);
        }
    }
}

#[test]
fn a_programs_command_jumps() {
    let (mut w, tx) = controlled_with(|app| app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_glides());
    run_command(&mut w, "file.new", json!({}));
    let ids = blue_and_red(&mut w);
    run_command(&mut w, "view.fitPage", json!({}));
    call(&mut w, &tx, "engine.execute", json!({"command": "shape.align", "params": {"page": 1, "ids": ids, "how": "left"}})).unwrap();
    assert_eq!(pin_of(&w, ids[1]), (2.0, 3.0));
    assert!(!gliding(&w));
    // The same command of a person glides in the same window.
    run_command(&mut w, "edit.undo", json!({}));
    align_left(&mut w, &ids);
    assert!(gliding(&w));
}

#[test]
fn a_frame_in_which_nothing_glides_costs_nothing() {
    let textures = Textures::default();
    let mut w = gliding_window([1280.0, 900.0], &textures, |app| app);
    let ids = blue_and_red(&mut w);
    let asked = |w: &Window| w.state().picture_state()["requested"].as_u64().unwrap();
    let kept = |textures: &Textures| textures.0.lock().unwrap().len();
    // The view has stood still for long enough that the page is drawn in full, and not first in haste.
    w.advance(REST_AFTER);
    w.rest();
    let (requested, held) = (asked(&w), kept(&textures));
    work::reset();
    for _ in 0..20 {
        w.step();
    }
    assert_eq!(work::work().glide_frames, 0, "no frame looked at a glide");
    assert_eq!(asked(&w), requested, "no picture was asked for");
    align_left(&mut w, &ids);
    for _ in 0..4 {
        after(&mut w, 40);
    }
    assert_eq!(work::work().glide_frames, 5, "one look in each frame of a glide");
    assert_eq!(asked(&w), requested + 1, "the page's own picture is asked for once");
    after(&mut w, 40);
    w.rest();
    work::reset();
    for _ in 0..20 {
        w.step();
    }
    assert_eq!(work::work().glide_frames, 0);
    assert_eq!(kept(&textures), held, "the pictures of the glide are let go");
}

#[test]
fn of_two_windows_side_by_side_the_one_behind_jumps() {
    let textures = Textures::default();
    let mut w = gliding_window([1500.0, 900.0], &textures, |app| app);
    let ids = blue_and_red(&mut w);
    // Each window shows the whole page.
    run_command(&mut w, "view.fitPage", json!({}));
    run_command(&mut w, "window.newView", json!({}));
    run_command(&mut w, "window.arrangeAll", json!({}));
    let tile = |w: &Window, view: u32| w.state().element(&format!("tile.{view}")).unwrap_or_else(|| panic!("tile {view}")).rect;
    let (front, behind) = (tile(&w, 2), tile(&w, 1));
    let red = |w: &Window, area: Rect| painted_in(&paint(w, &textures), area, RED).expect("the red box is painted").center().x;
    let was = (red(&w, front), red(&w, behind));
    align_left(&mut w, &ids);
    assert!(gliding(&w));
    assert!((red(&w, front) - was.0).abs() < 2.0, "the window in front sets out from the old place");
    // The window behind asks for its picture in its own turn.
    for _ in 0..4 {
        w.step();
    }
    assert!(gliding(&w), "the clock stood still");
    assert!(red(&w, behind) < was.1 - 20.0, "the window behind shows the new place");
    after(&mut w, 200);
    assert!(red(&w, front) < was.0 - 20.0);
}
