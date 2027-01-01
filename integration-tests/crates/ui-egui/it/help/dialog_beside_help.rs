//! A dialog that opens while Help is showing stands beside the pane: in the middle of the room
//! beside it when that is at least 420 points wide, else in the middle of the window.

use std::path::Path;

use diacraft_ui_egui::DIALOGS;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::accesskit::Role;
use egui::{Id, Key, Modifiers, Rect, pos2};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::edit::text::editing::{edit_window, key, key_without_waiting, shape_ids, type_text};
use crate::files::stencil_close::ask_to_close;
use crate::help::help_map::{open, sources};
use crate::support::{Rest, Window, fast_window, run_command};

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

/// The rectangle of the dialog on top.
fn dialog_rect(w: &Window) -> Rect {
    w.ctx.memory(|m| m.top_modal_layer().and_then(|layer| m.area_rect(layer.id))).expect("a dialog is drawn")
}

fn screen(w: &Window) -> Rect {
    w.ctx.content_rect()
}

/// The window left of the pane, which the right dock holds.
fn room_left_of_the_pane(w: &Window) -> Rect {
    let window = screen(w);
    Rect::from_min_max(window.min, pos2(rect_of(w, "pane.help").left(), window.bottom()))
}

/// That the dialog on top stands in the middle of the room beside the pane, nothing of it under the pane.
fn assert_beside_the_pane(w: &Window, what: &str) {
    let (dialog, pane, room) = (dialog_rect(w), rect_of(w, "pane.help"), room_left_of_the_pane(w));
    assert!(!dialog.intersects(pane), "{what}: the pane {pane:?} covers the dialog {dialog:?}");
    assert!((dialog.center().x - room.center().x).abs() <= 1.0, "{what}: the dialog {dialog:?} is not in the middle of the room {room:?}");
    assert!(screen(w).contains_rect(dialog), "{what}: the dialog {dialog:?} is cut by the window");
}

/// That the dialog on top stands in the middle of the window, inside it.
fn assert_in_the_middle_of_the_window(w: &Window, what: &str) {
    let dialog = dialog_rect(w);
    assert!((dialog.center().x - screen(w).center().x).abs() <= 1.0, "{what}: the dialog {dialog:?} is not in the middle of the window");
    assert!(screen(w).contains_rect(dialog), "{what}: the dialog {dialog:?} is cut by the window");
}

/// A window of `size` with a rectangle on the page, selected.
fn with_a_shape(size: [f32; 2]) -> Window {
    let mut w = edit_window(size);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
    let ids = shape_ids(&w);
    run_command(&mut w, "edit.select", json!({ "ids": ids }));
    w
}

/// The window with Help open and then the dialog `command` opens.
fn help_then(size: [f32; 2], command: &str, params: Value) -> Window {
    let mut w = with_a_shape(size);
    run_command(&mut w, "window.help", json!({}));
    run_command(&mut w, command, params);
    w.rest();
    w
}

/// About DiaCraft (the case the report names), Page Setup, Define Shape Data and the question about an unsaved drawing.
#[test]
fn a_dialog_stands_in_the_middle_of_the_room_beside_the_pane() {
    let dialogs = [
        ("About", "app.about", json!({})),
        ("Page Setup", "window.pageSetup", json!({"tab": "Page Size"})),
        ("Shape Data", "window.defineShapeData", json!({})),
    ];
    for (what, command, params) in dialogs {
        let w = help_then([1280.0, 800.0], command, params);
        assert_beside_the_pane(&w, what);
    }
    let mut w = with_a_shape([1280.0, 800.0]);
    run_command(&mut w, "window.help", json!({}));
    ask_to_close(&mut w);
    assert!(w.state().element("dialog.help.card_unsaved").is_some(), "the question is up");
    assert_beside_the_pane(&w, "the question about unsaved changes");
}

/// Find floats over the drawing and is no modal: it opens over the drawing area, which ends at the pane.
#[test]
fn find_opens_beside_the_pane() {
    let w = help_then([1280.0, 800.0], "window.find", json!({}));
    let find = w.ctx.memory(|m| m.area_rect(Id::unique("find_dialog_window"))).expect("Find is drawn");
    let pane = rect_of(&w, "pane.help");
    assert!(!find.intersects(pane), "the pane {pane:?} covers Find {find:?}");
}

/// What the field Name of the dialog holds. The words of a field are a node of their own beside it, so the field is asked for by its role.
fn typed_name(w: &Window) -> Option<String> {
    w.get_by_role_and_label(Role::TextInput, "Name").value()
}

/// A pane opened under an open dialog moves it in the next frames, and the dialog keeps what was typed. Closing the pane moves it back.
#[test]
fn f1_in_an_open_dialog_moves_it_beside_the_pane_and_closing_the_pane_moves_it_back() {
    let mut w = with_a_shape([1280.0, 800.0]);
    run_command(&mut w, "window.addShapeDataSet", json!({}));
    type_text(&mut w, "Costs");
    assert_in_the_middle_of_the_window(&w, "before F1");
    key_without_waiting(&mut w, Key::F1, Modifiers::NONE);
    assert_beside_the_pane(&w, "two frames after F1");
    w.rest();
    assert_beside_the_pane(&w, "at rest after F1");
    assert_eq!(typed_name(&w).as_deref(), Some("Costs"));
    run_command(&mut w, "window.help", json!({"close": true}));
    w.rest();
    assert_in_the_middle_of_the_window(&w, "after the pane is closed");
    assert_eq!(typed_name(&w).as_deref(), Some("Costs"));
}

/// A window with no room of 420 points beside the pane: the dialog stands in the middle of the window, and the pane covers part of it as before.
#[test]
fn a_window_too_narrow_for_both_leaves_the_dialog_in_the_middle_of_it() {
    for width in [640.0, 690.0] {
        for (command, what) in [("app.about", "About"), ("window.zoomDialog", "Zoom")] {
            let w = help_then([width, 480.0], command, json!({}));
            assert_in_the_middle_of_the_window(&w, what);
        }
        let w = help_then([width, 480.0], "app.about", json!({}));
        assert!(dialog_rect(&w).intersects(rect_of(&w, "pane.help")), "About is wider than what is left of a window {width} wide");
    }
}

/// Over the File view the pane is at the right edge, and the question about an unsaved drawing stands left of it.
#[test]
fn a_question_over_the_file_view_stands_beside_the_pane_at_the_edge() {
    let mut w = with_a_shape([1280.0, 800.0]);
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    ask_to_close(&mut w);
    assert!(w.state().element("dialog.help.card_unsaved").is_some(), "the question is up over the File view");
    assert_in_the_middle_of_the_window(&w, "before F1");
    key(&mut w, Key::F1, Modifiers::NONE);
    w.rest();
    assert_beside_the_pane(&w, "over the File view");
}

/// The splash of a start with Help kept open from the last run stays in the middle of the window.
#[test]
fn the_splash_at_the_start_stays_in_the_middle_of_the_window() {
    let mut app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
    app.execute("window.help", &json!({})).unwrap();
    let mut w = fast_window(app.with_start_splash(), [1280.0, 800.0]);
    w.rest();
    assert!(w.state().element("pane.help").is_some(), "Help is open");
    assert_in_the_middle_of_the_window(&w, "the splash");
}

/// Every dialog that a command opens, with Help open in a window of 900 by 600 points: beside the pane when it fits there, else in the middle of the window.
#[test]
fn every_dialog_of_a_900_by_600_window_stands_clear_of_the_pane_when_it_fits() {
    let mut swept = 0;
    for dialog in DIALOGS {
        // The question of a second close waits on a file being written, and Find is no modal (its own test).
        if matches!(dialog.id, "card_close_wait" | "find") {
            continue;
        }
        let Some(mut w) = open(dialog.id, None) else { continue };
        w.set_size(egui::vec2(900.0, 600.0));
        w.rest();
        run_command(&mut w, "window.help", json!({}));
        w.rest();
        let (rect, pane, room) = (dialog_rect(&w), rect_of(&w, "pane.help"), room_left_of_the_pane(&w));
        assert!(screen(&w).expand(1.0).contains_rect(rect), "{}: {rect:?} is cut by the window", dialog.id);
        if rect.width() <= room.width() {
            assert!(!rect.intersects(pane), "{}: the pane {pane:?} covers the dialog {rect:?}", dialog.id);
        } else {
            assert_in_the_middle_of_the_window(&w, dialog.id);
        }
        swept += 1;
    }
    assert!(swept > 50, "only {swept} dialogs were opened");
}

/// Every dialog is made by the one helper (`window/widgets/modal_place.rs`), so that each stands beside the pane: a `Modal::new` elsewhere fails here.
#[test]
fn every_modal_of_the_window_is_made_by_the_one_helper() {
    let mut files = Vec::new();
    sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    let others: Vec<String> = files
        .iter()
        .filter(|file| !file.ends_with("window/widgets/modal_place.rs"))
        .filter(|file| {
            let text = std::fs::read_to_string(file).unwrap();
            let shipped = text.split("#[cfg(test)]").next().unwrap_or_default();
            shipped.contains("Modal::new(") || shipped.contains("Modal::default_area(")
        })
        .map(|file| file.display().to_string())
        .collect();
    assert!(others.is_empty(), "make these dialogs with crate::modal: {others:?}");
}

/// Pictures of dialogs with Help open, written to the folder `HELPDIALOGS_SHOTS` names, for a person to look at: the dialogs of the reporter's case at
/// 1,100 by 700 (the pane opened by F1), and dialogs of a 900 by 600 window. Not a test of anything.
#[test]
#[ignore = "writes pictures of dialogs beside Help to HELPDIALOGS_SHOTS, for a person to look at"]
fn a_look_at_dialogs_beside_the_pane() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("HELPDIALOGS_SHOTS").expect("HELPDIALOGS_SHOTS names the folder to write to"));
    let dialogs: [(&str, [f32; 2], &str, Value); 8] = [
        ("about-1100", [1100.0, 700.0], "app.about", json!({})),
        ("page-setup-900", [900.0, 600.0], "window.pageSetup", json!({"tab": "Layout and Routing"})),
        ("options-900", [900.0, 600.0], "window.options", json!({"tab": "Advanced"})),
        ("shape-data-900", [900.0, 600.0], "window.defineShapeData", json!({})),
        ("text-900", [900.0, 600.0], "window.textDialog", json!({"tab": "Font"})),
        ("snap-glue-900", [900.0, 600.0], "window.snapGlue", json!({"tab": "General"})),
        ("symbols-900", [900.0, 600.0], "window.symbols", json!({})),
        ("licenses-900", [900.0, 600.0], "app.licenses", json!({})),
    ];
    for (name, size, command, params) in dialogs {
        let textures = Textures::default();
        let session = diacraft_testkit::fixtures::landscape_session();
        let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
        let mut w = egui_kittest::Harness::builder().with_size(size).with_step_dt(1.0 / 60.0).renderer(textures.clone()).build_eframe(|_| {
            app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
        });
        w.rest();
        run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
        let ids = shape_ids(&w);
        run_command(&mut w, "edit.select", json!({ "ids": ids }));
        key(&mut w, Key::F1, Modifiers::NONE);
        run_command(&mut w, command, params);
        w.rest();
        save_png(&dir.join(format!("{name}.png")), paint(&w, &textures));
    }
}
