//! The rows of a master's menu and the keys of the gallery that change the masters of a stencil open for editing (to -5,
//! and -5, vectors).

mod icon_editor;

use std::path::PathBuf;

use diacraft_testkit::fixtures::landscape_session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, pos2};
use serde_json::{Value, json};

use crate::drawings::strip::hover;
use crate::edit::text::editing::{at, edit_window, edit_window_with, frame_of, key, shape_ids, type_text};
use crate::files::saving::ctrl;
use crate::stencils::stencil_files::{open_from_the_flyout, window, write_stencil};
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, TempDir, Window, click, elements_named, fast_window, fast_window_with, input, move_to, press, run_command};

const WIDE: [f32; 2] = [1280.0, 900.0];

// ------------------------------------------------------------------------------------------------------------------------------ the rows

/// The rows of a master's menu that change its stencil.
const CHANGING: [&str; 6] = ["cut", "paste", "newMaster", "deleteMaster", "renameMaster", "editMaster"];

// ------------------------------------------------------------------------------------------------------------------------------ the window

/// A click on the control `name`, then the window comes to rest.
pub(crate) fn hit(w: &mut Window, name: &str) {
    press(w, name);
    w.rest();
}

/// A right click at `at`, and the menu it opens left open.
pub(crate) fn right_click_at(w: &mut Window, at: Pos2) {
    for _ in 0..3 {
        move_to(w, at);
    }
    for pressed in [true, false] {
        input(w, Event::PointerButton { pos: at, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
    }
    w.step();
    w.step();
    w.rest();
}

/// A right click on the control `name`.
pub(crate) fn right_click(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    right_click_at(w, at);
}

/// A place of the gallery under its tiles.
pub(crate) fn empty_place(w: &Window) -> Pos2 {
    let gallery = w.state().element("shapes.gallery").expect("the gallery is drawn").rect;
    pos2(gallery.center().x, gallery.bottom() - 12.0)
}

/// The rows of the menu whose names start with `prefix`, from the top, each with whether it can be used.
fn rows(w: &Window, prefix: &str) -> Vec<(String, bool)> {
    let mut rows = elements_named(w, prefix);
    rows.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y));
    rows.into_iter().map(|(name, _, enabled)| (name.trim_start_matches(prefix).to_owned(), enabled)).collect()
}

pub(crate) fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

pub(crate) fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

/// A new stencil open for editing, on view in `w`, holding a master of each of `names`, each of one rectangle. The page is left as it was. → its id.
fn stencil_in(w: &mut Window, names: &[&str]) -> String {
    let id = w.state_mut().execute("stencil.new", &json!({})).unwrap()["id"].as_str().unwrap().to_owned();
    for name in names {
        let drawn = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0})).unwrap();
        run_command(w, "master.from_shapes", json!({"stencil": id, "page": 1, "shapes": [drawn["id"]], "name": name}));
        run_command(w, "shape.delete", json!({"ids": [drawn["id"]], "page": 1}));
    }
    run_command(w, "window.stencil", json!({"stencil": id}));
    id
}

/// A window with a new stencil as [`stencil_in`] makes it. → the window and the stencil's id.
pub(crate) fn editing(names: &[&str]) -> (Window, String) {
    let mut w = edit_window(WIDE);
    let id = stencil_in(&mut w, names);
    (w, id)
}

/// The names of the masters the stencil `id` lists now.
pub(crate) fn masters(w: &mut Window, id: &str) -> Vec<String> {
    let list = w.state_mut().execute("stencil.list", &json!({})).unwrap();
    let stencils = list["stencils"].as_array().unwrap();
    let found = stencils.iter().find(|s| s["id"] == id);
    let listed = found.and_then(|s| s["masters"].as_array()).cloned().unwrap_or_default();
    listed.iter().map(|m| m["name"].as_str().unwrap().to_owned()).collect()
}

/// The name of the step one Undo takes back.
pub(crate) fn last_step(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label().map(str::to_owned))
}

pub(crate) fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn selection(w: &Window) -> Value {
    w.state().window_state()["shapesSelection"].clone()
}

/// The number of shapes on the first page.
fn shapes(w: &Window) -> usize {
    shape_ids(w).len()
}

#[test]
fn the_rows_that_change_a_master_are_grey_on_a_stencil_of_diacraft_and_say_why() {
    let mut w = edit_window(WIDE);
    right_click(&mut w, "shapes.tile.Rectangle");
    for row in CHANGING {
        assert!(!enabled(&w, &format!("shapes.tileMenu.{row}")), "{row} is grey on a stencil of DiaCraft");
    }
    assert!(enabled(&w, "shapes.tileMenu.copy"));
    let tip = hover(&mut w, "shapes.tileMenu.renameMaster");
    assert!(tip.iter().any(|t| t.contains("comes with DiaCraft and cannot be changed")), "{tip:?}");
}

#[test]
fn the_rows_that_change_a_master_are_grey_on_a_file_open_to_read_only_and_say_why() {
    let dir = TempDir::new("master-menu-read-only");
    let mut w = window(write_stencil(&dir, "Mine.vssx"));
    open_from_the_flyout(&mut w);
    right_click(&mut w, "shapes.tile.Box");
    for row in CHANGING {
        assert!(!enabled(&w, &format!("shapes.tileMenu.{row}")), "{row} is grey on a file open to read only");
    }
    let tip = hover(&mut w, "shapes.tileMenu.deleteMaster");
    assert!(tip.iter().any(|t| t.contains("is not open for editing: choose Edit Stencil on its title first")), "{tip:?}");
}

#[test]
fn the_rows_that_change_a_master_are_live_on_a_stencil_open_for_editing() {
    let (mut w, _) = editing(&["Box", "Star"]);
    right_click(&mut w, "shapes.tile.Box");
    for row in ["cut", "newMaster", "deleteMaster", "renameMaster", "editMaster"] {
        assert!(enabled(&w, &format!("shapes.tileMenu.{row}")), "{row} is live on a stencil open for editing");
    }
    assert!(!enabled(&w, "shapes.tileMenu.paste"), "nothing to paste yet");
    assert!(!enabled(&w, "shapes.tileMenu.pasteShortcut"), "no master shortcuts");
    hit(&mut w, "shapes.tileMenu.editMaster");
    assert_eq!(rows(&w, "shapes.editMenu."), [("shape".to_owned(), true), ("properties".to_owned(), true), ("icon".to_owned(), true)]);
    hit(&mut w, "shapes.gallery");

    run_command(&mut w, "shapes.copy", json!({"master": "rectangle"}));
    right_click(&mut w, "shapes.tile.Box");
    assert!(enabled(&w, "shapes.tileMenu.paste"), "a master on the clipboard can be pasted");
}

#[test]
fn the_empty_part_of_a_gallery_of_a_stencil_open_for_editing_has_paste_and_new_master() {
    let (mut w, _) = editing(&["Box"]);
    let place = empty_place(&w);
    right_click_at(&mut w, place);
    assert_eq!(rows(&w, "shapes.galleryMenu."), [("paste".to_owned(), false), ("newMaster".to_owned(), true)]);

    let mut w = edit_window(WIDE);
    let place = empty_place(&w);
    right_click_at(&mut w, place);
    assert!(rows(&w, "shapes.galleryMenu.").is_empty(), "no menu on a stencil of DiaCraft");
}

#[test]
fn a_right_click_selects_a_master_of_a_stencil_open_for_editing_alone() {
    let (mut w, _) = editing(&["Box", "Star"]);
    hit(&mut w, "shapes.tile.Box");
    let before = selection(&w);
    right_click(&mut w, "shapes.tile.Star");
    let after = selection(&w);
    assert_eq!(after.as_array().map_or(0, Vec::len), 1, "one master: {after}");
    assert_ne!(after, before, "the one under the pointer");
}

#[test]
fn the_edit_master_rows_open_the_master_window_and_the_properties() {
    let (mut w, _) = editing(&["Box"]);
    right_click(&mut w, "shapes.tile.Box");
    hit(&mut w, "shapes.tileMenu.editMaster");
    hit(&mut w, "shapes.editMenu.properties");
    assert!(drawn(&w, "master.name"), "the dialog of the master's properties is open");
    hit(&mut w, "master.cancel");
    right_click(&mut w, "shapes.tile.Box");
    hit(&mut w, "shapes.tileMenu.editMaster");
    hit(&mut w, "shapes.editMenu.shape");
    let listed = w.state_mut().execute("document.list", &json!({})).unwrap();
    let windows = listed["documents"].as_array().unwrap().iter().filter(|d| d["id"].as_str().is_some_and(|id| id.starts_with("master:"))).count();
    assert_eq!(windows, 1, "the master has a window: {listed}");
}

// ------------------------------------------------------------------------------------------------------------------------------ rename

#[test]
fn f2_and_enter_rename_a_master_and_escape_and_an_empty_name_leave_it() {
    let (mut w, id) = editing(&["Box", "Star"]);
    hit(&mut w, "shapes.tile.Box");
    key(&mut w, Key::F2, Modifiers::NONE);
    assert!(drawn(&w, "shapes.rename"), "F2 opens the box over the tile");
    let tile = w.state().element("shapes.tile.Box").unwrap().rect;
    let typed = w.state().element("shapes.rename").unwrap().rect;
    assert!(typed.width() >= 119.0 && typed.width() + 0.5 >= tile.width(), "as wide as the tile and at least 120: {typed:?}");
    assert!(typed.bottom() <= tile.bottom() + 0.5 && typed.center().y > tile.center().y, "over the lower edge: {typed:?} {tile:?}");
    type_text(&mut w, "Crate");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(!drawn(&w, "shapes.rename"));
    assert_eq!(masters(&mut w, &id), ["Crate", "Star"]);
    assert_eq!(last_step(&w).as_deref(), Some("Master Properties"));

    let taken = steps(&w);
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "Nope");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!drawn(&w, "shapes.rename"));
    assert_eq!(masters(&mut w, &id), ["Crate", "Star"], "Escape keeps the old name");

    key(&mut w, Key::F2, Modifiers::NONE);
    key(&mut w, Key::Delete, Modifiers::NONE);
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(masters(&mut w, &id), ["Crate", "Star"], "an empty name is dropped");
    assert_eq!(steps(&w), taken, "neither made a step");
    assert_eq!(shapes(&w), 0, "no key of the box reached the page");
}

#[test]
fn a_taken_name_shows_with_the_number_it_got_and_a_press_elsewhere_keeps_the_name() {
    let (mut w, id) = editing(&["Box", "Star"]);
    right_click(&mut w, "shapes.tile.Box");
    hit(&mut w, "shapes.tileMenu.renameMaster");
    assert!(drawn(&w, "shapes.rename"));
    type_text(&mut w, "star");
    let place = empty_place(&w);
    click(&mut w, place);
    w.rest();
    assert!(!drawn(&w, "shapes.rename"), "a press elsewhere ends the box");
    assert_eq!(masters(&mut w, &id), ["star.1", "Star"]);
    assert!(drawn(&w, "shapes.tile.star.1"), "the tile shows the name it got");
}

#[test]
fn the_box_closes_when_its_master_goes_away() {
    let (mut w, id) = editing(&["Box", "Star"]);
    hit(&mut w, "shapes.tile.Box");
    key(&mut w, Key::F2, Modifiers::NONE);
    run_command(&mut w, "master.delete", json!({"stencil": id, "masters": ["Box"]}));
    assert!(!drawn(&w, "shapes.rename"));
    assert_eq!(masters(&mut w, &id), ["Star"]);
    assert_eq!(w.state().notice(), None, "no error is said for a master that is gone");
    assert_eq!(w.state().ui_panics(), 0);
}

// ------------------------------------------------------------------------------------------------------------------------------ delete

#[test]
fn delete_takes_an_unused_master_at_once_and_the_key_and_the_menu_name_their_steps() {
    let (mut w, id) = editing(&["Box", "Star", "Tri"]);
    let before = steps(&w);
    hit(&mut w, "shapes.tile.Box");
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(!drawn(&w, "master.delete.ok"), "no question for a master nothing uses");
    assert_eq!(masters(&mut w, &id), ["Star", "Tri"]);
    assert_eq!((last_step(&w).as_deref(), steps(&w)), (Some("Delete"), before + 1));

    hit(&mut w, "shapes.tile.Star");
    key(&mut w, Key::Backspace, Modifiers::NONE);
    assert_eq!(masters(&mut w, &id), ["Tri"]);
    assert_eq!((last_step(&w).as_deref(), steps(&w)), (Some("Delete"), before + 2));

    right_click(&mut w, "shapes.tile.Tri");
    hit(&mut w, "shapes.tileMenu.deleteMaster");
    assert!(masters(&mut w, &id).is_empty());
    assert_eq!(last_step(&w).as_deref(), Some("Delete Master"));
    assert_eq!(shapes(&w), 0);
}

#[test]
fn delete_under_a_filter_gives_the_keyboard_to_the_next_shown_master_and_leaves_the_page_alone() {
    let (mut w, id) = editing(&["Alpha", "Beta", "Alpha2"]);
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 5.0, "y": 5.0})).unwrap();
    let shape = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    w.state_mut().select(&[shape]);
    w.rest();
    run_command(&mut w, "window.shapeFilter", json!({"query": "Alpha"}));
    assert_eq!(w.state().window_state()["shapeFilter"], "Alpha");
    assert!(!drawn(&w, "shapes.tile.Beta"), "Beta is hidden by the filter");
    hit(&mut w, "shapes.tile.Alpha");
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert_eq!(masters(&mut w, &id), ["Beta", "Alpha2"], "the first Alpha went");
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert_eq!(masters(&mut w, &id), ["Beta", "Alpha2"], "nothing is selected in the stencil, so nothing goes");
    let focus = w.state().window_state()["shapesFocus"].as_str().unwrap_or_default().to_owned();
    assert!(focus.starts_with("tile:"), "the keyboard stays on a master that is shown: {focus}");
    assert_eq!(shape_ids(&w), [shape], "the selected shape stays");
    assert_eq!(w.state().selection(), [shape], "and stays selected");
}

#[test]
fn a_pasted_master_that_the_filter_hides_clears_the_filter() {
    let (mut w, id) = editing(&["Alpha", "Beta", "Alpha2"]);
    hit(&mut w, "shapes.tile.Beta");
    input(&mut w, Event::Copy);
    w.rest();
    run_command(&mut w, "window.shapeFilter", json!({"query": "Alpha"}));
    assert_eq!(w.state().window_state()["shapeFilter"], "Alpha");
    assert!(!drawn(&w, "shapes.tile.Beta"), "Beta is hidden by the filter");
    let place = empty_place(&w);
    click(&mut w, place);
    w.rest();
    input(&mut w, Event::Paste(String::new()));
    w.rest();
    let now = masters(&mut w, &id);
    let pasted = now.last().expect("four masters").clone();
    assert!(now.len() == 4 && now.starts_with(&["Alpha", "Beta", "Alpha2"].map(str::to_owned)) && pasted.starts_with("Beta."), "{now:?}");
    assert_eq!(w.state().window_state()["shapeFilter"], "", "the filter is cleared for the paste");
    assert!(drawn(&w, &format!("shapes.tile.{pasted}")), "the pasted master is drawn: {}", w.state().window_state());
}

#[test]
fn tab_from_the_empty_gallery_goes_on_to_another_part_and_shift_back_to_the_title() {
    let (mut w, id) = editing(&["Only"]);
    hit(&mut w, "shapes.tile.Only");
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(masters(&mut w, &id).is_empty(), "the last master is deleted");
    assert_eq!(w.state().window_state()["shapesFocus"], "gallery", "the empty gallery has the keyboard: {}", w.state().window_state());
    key(&mut w, Key::Tab, Modifiers::NONE);
    assert_eq!(w.state().window_state()["shapesFocus"], "collapse", "Tab goes on from the title: {}", w.state().window_state());
    key(&mut w, Key::Tab, Modifiers::SHIFT);
    assert_eq!(w.state().window_state()["shapesFocus"], format!("title:{id}"), "Shift+Tab goes back to the title: {}", w.state().window_state());
}

/// A window's app on a drawing of three shapes of the master `Process` of its Document Stencil, and a Shapes window that shows that stencil.
fn three_instances_app() -> DiacraftApp {
    let mut session = landscape_session();
    let drawn = session.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0})).unwrap();
    let made = session.execute("master.from_shapes", &json!({"page": 1, "shapes": [drawn["id"]], "name": "Process"})).unwrap();
    session.execute("shape.delete", &json!({"ids": [drawn["id"]], "page": 1})).unwrap();
    for x in [2.0, 4.0, 6.0] {
        session.execute("shape.drop", &json!({"master": "Process", "stencil": "document", "page": 1, "x": x, "y": 4.0})).unwrap();
    }
    let master = made["id"].to_string();
    let list = json!({"stencils": [{"id": "document", "name": "Document Stencil", "builtin": false, "editable": true,
        "masters": [{"id": master, "name": "Process", "width": 1.0, "height": 0.75}]}]});
    DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()).with_stencil_list(&list)
}

/// Readies a window of [`three_instances_app`] with the Document Stencil on view.
fn show_the_instances(w: &mut Window) {
    w.rest();
    run_command(w, "view.zoom", json!({"percent": 100}));
    run_command(w, "window.stencil", json!({"stencil": "document"}));
}

fn with_three_instances() -> Window {
    let mut w = fast_window(three_instances_app(), WIDE);
    show_the_instances(&mut w);
    w
}

/// Runs `check` with a window that asks whether to delete the master Process, which three shapes use.
pub(crate) fn a_master_in_use_is_deleted(check: &mut dyn FnMut(&mut Window)) {
    let mut w = with_three_instances();
    hit(&mut w, "shapes.tile.Process");
    key(&mut w, Key::Delete, Modifiers::NONE);
    check(&mut w);
}

/// The instances of a master among the shapes of the first page.
fn instances(w: &Window) -> usize {
    let doc = w.state().session().document().unwrap();
    doc.pages.get(0).unwrap().shapes.iter().filter(|s| s.master.is_some()).count()
}

fn drawing_masters(w: &Window) -> usize {
    w.state().session().document().unwrap().masters.len()
}

#[test]
fn delete_on_a_master_in_use_asks_and_cancel_changes_nothing() {
    let mut w = with_three_instances();
    let masters_before = drawing_masters(&w);
    let before = steps(&w);
    hit(&mut w, "shapes.tile.Process");
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(drawn(&w, "master.delete.ok") && drawn(&w, "master.delete.cancel"));
    assert!(drawn(&w, "dialog.help.card_delete_master"), "the card has its help button");
    let asked = hover(&mut w, "master.delete.cancel");
    let question = "Process is used by 3 shapes in this drawing. Delete the master and keep them as plain shapes?";
    assert!(asked.iter().any(|t| t == question), "{asked:?}");
    hit(&mut w, "master.delete.cancel");
    assert!(!drawn(&w, "master.delete.ok"));
    assert_eq!((instances(&w), drawing_masters(&w), steps(&w)), (3, masters_before, before));
}

#[test]
fn ok_on_the_question_leaves_plain_shapes_where_they_were_and_one_undo_brings_all_back() {
    let mut w = with_three_instances();
    let masters_before = drawing_masters(&w);
    let boxes: Vec<_> = shape_ids(&w).into_iter().map(|id| frame_of(&w, id)).collect();
    right_click(&mut w, "shapes.tile.Process");
    hit(&mut w, "shapes.tileMenu.deleteMaster");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(!drawn(&w, "master.delete.ok"), "Enter is OK");
    assert_eq!((instances(&w), drawing_masters(&w), shapes(&w)), (0, masters_before - 1, 3));
    assert_eq!(shape_ids(&w).into_iter().map(|id| frame_of(&w, id)).collect::<Vec<_>>(), boxes);
    assert_eq!(last_step(&w).as_deref(), Some("Delete Master"));

    let empty = at(&w, 9.0, 7.0);
    click(&mut w, empty);
    w.rest();
    key(&mut w, Key::Z, ctrl());
    assert_eq!((instances(&w), drawing_masters(&w)), (3, masters_before));
}

#[test]
fn a_question_about_a_master_that_a_program_deletes_closes() {
    let mut w = with_three_instances();
    hit(&mut w, "shapes.tile.Process");
    key(&mut w, Key::Delete, Modifiers::NONE);
    run_command(&mut w, "master.delete", json!({"masters": ["Process"]}));
    w.state_mut()
        .set_stencil_list(&json!({"stencils": [{"id": "document", "name": "Document Stencil", "builtin": false, "editable": true, "masters": []}]}));
    w.rest();
    assert!(!drawn(&w, "master.delete.ok"));
    assert_eq!(w.state().notice(), None);
    assert_eq!(w.state().ui_panics(), 0);
}

// ------------------------------------------------------------------------------------------------------------------------------ cut and paste

#[test]
fn ctrl_x_and_ctrl_v_move_a_master_to_the_end() {
    let (mut w, id) = editing(&["Box", "Star"]);
    hit(&mut w, "shapes.tile.Box");
    input(&mut w, Event::Cut);
    w.rest();
    assert_eq!(masters(&mut w, &id), ["Star"]);
    assert_eq!(last_step(&w).as_deref(), Some("Cut"));
    input(&mut w, Event::Paste(String::new()));
    w.rest();
    assert_eq!(masters(&mut w, &id), ["Star", "Box"]);
    assert_eq!(selection(&w).as_array().map_or(0, Vec::len), 1, "the pasted master is the selection");
    assert_eq!(shapes(&w), 0, "nothing on the page");
}

#[test]
fn a_shape_of_diacraft_copied_and_pasted_joins_the_stencil_and_not_the_page() {
    let (mut w, id) = editing(&[]);
    run_command(&mut w, "window.stencil", json!({"stencil": "basic"}));
    hit(&mut w, "shapes.tile.Rectangle");
    input(&mut w, Event::Copy);
    w.rest();
    run_command(&mut w, "window.stencil", json!({"stencil": id}));
    let place = empty_place(&w);
    click(&mut w, place);
    w.rest();
    input(&mut w, Event::Paste(String::new()));
    w.rest();
    assert_eq!(masters(&mut w, &id), ["Rectangle"]);
    assert_eq!(shapes(&w), 0, "nothing on the page");
}

#[test]
fn ctrl_v_of_a_desktop_pastes_into_the_stencil_and_not_the_page() {
    let mut w = edit_window_with(WIDE, |app| app.with_raw_clipboard_keys());
    run_command(&mut w, "shapes.copy", json!({"master": "rectangle"}));
    let id = stencil_in(&mut w, &[]);
    let place = empty_place(&w);
    click(&mut w, place);
    w.rest();
    key(&mut w, Key::V, ctrl());
    assert_eq!(masters(&mut w, &id), ["Rectangle"]);
    assert_eq!(shapes(&w), 0, "nothing on the page");
}

// ------------------------------------------------------------------------------------------------------------------------------ undo

#[test]
fn ctrl_z_and_ctrl_y_do_nothing_in_the_gallery_and_a_press_on_the_page_gives_them_back() {
    let (mut w, id) = editing(&["Box", "Star", "Tri"]);
    hit(&mut w, "shapes.tile.Box");
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert_eq!(masters(&mut w, &id), ["Star", "Tri"]);
    let taken = steps(&w);
    for (pressed, held) in [(Key::Z, ctrl()), (Key::Y, ctrl()), (Key::Z, Modifiers { shift: true, ..ctrl() })] {
        key(&mut w, pressed, held);
    }
    assert_eq!((masters(&mut w, &id), steps(&w)), (vec!["Star".to_owned(), "Tri".to_owned()], taken));

    let empty = at(&w, 9.0, 7.0);
    click(&mut w, empty);
    w.rest();
    key(&mut w, Key::Z, ctrl());
    assert_eq!(masters(&mut w, &id), ["Box", "Star", "Tri"]);
}

// ------------------------------------------------------------------------------------------------------------------------------ floating

#[test]
fn the_keys_work_with_the_shapes_window_floating() {
    let (mut w, id) = editing(&["Box", "Star"]);
    run_command(&mut w, "window.paneFloat", json!({"pane": "shapes", "floating": true}));
    hit(&mut w, "shapes.tile.Box");
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "Crate");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(masters(&mut w, &id), ["Crate", "Star"]);
    hit(&mut w, "shapes.tile.Crate");
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert_eq!(masters(&mut w, &id), ["Star"]);
}

// ------------------------------------------------------------------------------------------------------------------------------ pictures

/// Pictures of the menu, its submenu, the dialog, the rename box and the question, light and dark, at 480 and 1,600 points of width, written to the folder `MASTER_SHOTS`
/// names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the master menu, box, question and dialog to MASTER_SHOTS, for a person to look at"]
fn a_look_at_the_master_menus_and_dialogs() {
    let shots = PathBuf::from(std::env::var_os("MASTER_SHOTS").expect("MASTER_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&shots).unwrap();
    for theme in ["light", "dark"] {
        for (tag, size) in [("narrow", [480.0_f32, 620.0]), ("wide", [1600.0, 900.0])] {
            let textures = Textures::default();
            let save = |w: &Window, name: &str| save_png(&shots.join(format!("{theme}-{tag}-{name}.png")), paint(w, &textures));
            let app = DiacraftApp::new(landscape_session(), None).with_inline_pictures(bundled_drawer());
            let mut w = fast_window_with(app, size, textures.clone());
            w.rest();
            run_command(&mut w, "window.theme", json!({"theme": theme}));
            let id = stencil_in(&mut w, &["Box", "Star"]);
            right_click(&mut w, "shapes.tile.Box");
            save(&w, "1-menu");
            hit(&mut w, "shapes.tileMenu.editMaster");
            save(&w, "2-submenu");
            hit(&mut w, "shapes.editMenu.properties");
            save(&w, "3-properties");
            hit(&mut w, "master.cancel");
            hit(&mut w, "shapes.tile.Box");
            key(&mut w, Key::F2, Modifiers::NONE);
            save(&w, "4-rename");
            key(&mut w, Key::Escape, Modifiers::NONE);
            run_command(&mut w, "window.masterProperties", json!({"stencil": id}));
            save(&w, "5-new-master");

            let mut w = fast_window_with(three_instances_app(), size, textures.clone());
            show_the_instances(&mut w);
            run_command(&mut w, "window.theme", json!({"theme": theme}));
            hit(&mut w, "shapes.tile.Process");
            key(&mut w, Key::Delete, Modifiers::NONE);
            save(&w, "6-question");
            assert_eq!(w.state().ui_panics(), 0);
        }
    }
}
