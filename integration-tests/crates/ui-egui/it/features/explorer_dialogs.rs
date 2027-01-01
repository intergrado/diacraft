//! The rows of Drawing Explorer that open a dialog or switch a stencil: Protect Document on the drawing's row, Define Styles
//! and Delete Style on the styles', Show Document Stencil on the Masters folder's, and the two dialogs. Rows and buttons are
//! pressed as a person would, and what is checked is the drawing they changed.

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers};
use serde_json::{Value, json};

use crate::edit::text::editing::{edit_window, key, type_text};
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, click, elements_named, fast_window_with, move_to, press, run_command};

fn rect_of(w: &Window, name: &str) -> egui::Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn right_click(w: &mut Window, name: &str) {
    let r = rect_of(w, name);
    let to = egui::pos2(r.right() - 12.0, r.center().y);
    move_to(w, to);
    for pressed in [true, false] {
        w.input_mut().events.push(egui::Event::PointerButton {
            pos: to,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        w.step();
    }
    w.rest();
}

/// Right-clicks the row `name` and presses its menu's row `row`.
fn choose(w: &mut Window, name: &str, row: &str) {
    right_click(w, name);
    press(w, &format!("explorer.menu.{row}"));
    w.rest();
}

fn menu_rows(w: &mut Window, name: &str) -> Vec<String> {
    right_click(w, name);
    let mut rows = elements_named(w, "explorer.menu.");
    rows.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
    let rows = rows.into_iter().map(|(n, ..)| n.trim_start_matches("explorer.menu.").to_owned()).collect();
    key(w, Key::Escape, Modifiers::NONE);
    w.rest();
    rows
}

fn state(w: &Window) -> Value {
    w.state().window_state()
}

fn run(w: &mut Window, id: &str, params: Value) -> Value {
    let answer = w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"));
    w.rest();
    answer
}

fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn styles(w: &mut Window) -> Vec<Value> {
    run(w, "style.list", json!({}))["styles"].as_array().unwrap().clone()
}

fn style_named(w: &mut Window, name: &str) -> Value {
    styles(w).into_iter().find(|s| s["name"] == json!(name)).unwrap_or_else(|| panic!("no style {name}"))
}

/// A window with the explorer open and one rectangle (`ID` 1) on the page, not selected.
fn window_with_explorer() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    run_command(&mut w, "window.pane", json!({"pane": "drawing_explorer", "shown": true}));
    w.rest();
    w
}

fn open_branch(w: &mut Window, branch: &str) {
    run_command(w, "window.explorerBranch", json!({"branch": branch, "open": true}));
}

/// The row of the style called `name` in the open Styles folder.
fn style_row(w: &mut Window, name: &str) -> String {
    let id = style_named(w, name)["id"].as_u64().unwrap();
    format!("explorer.style.{id}")
}

fn replace_text(w: &mut Window, element: &str, text: &str) {
    press(w, element);
    w.rest();
    key(w, Key::A, Modifiers::COMMAND);
    type_text(w, text);
}

// ---- the menus -------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_rows_of_the_drawing_of_styles_and_of_masters_offer_their_commands() {
    let mut w = window_with_explorer();
    assert_eq!(menu_rows(&mut w, "explorer.drawing"), ["properties", "protect", "sheet"]);
    assert_eq!(menu_rows(&mut w, "explorer.branch.styles"), ["definestyles"]);
    assert_eq!(menu_rows(&mut w, "explorer.branch.masters"), ["newmaster", "documentstencil"]);
    run(&mut w, "style.add", json!({"name": "Mine"}));
    open_branch(&mut w, "styles");
    let row = style_row(&mut w, "Mine");
    assert_eq!(menu_rows(&mut w, &row), ["definestyles", "deletestyle", "sheet"]);
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- Protect Document ------------------------------------------------------------------------------------------------------------------

#[test]
fn protect_document_of_the_drawings_row_ticks_the_boxes_and_ok_sends_one_step() {
    let mut w = window_with_explorer();
    choose(&mut w, "explorer.drawing", "protect");
    for name in ["styles", "shapes", "preview", "backgrounds", "masters"] {
        assert!(drawn(&w, &format!("protectdocument.box.{name}")), "{name}");
    }
    assert_eq!(state(&w)["protectDocument"], json!({"styles": false, "shapes": false, "preview": false, "backgrounds": false, "masters": false}));
    let tops: Vec<f32> =
        ["styles", "backgrounds", "shapes", "masters", "preview"].iter().map(|n| rect_of(&w, &format!("protectdocument.box.{n}")).top()).collect();
    assert!(tops.windows(2).all(|pair| pair[0] < pair[1]), "the boxes stand in their order: {tops:?}");
    let before = steps(&w);
    press(&mut w, "protectdocument.box.styles");
    press(&mut w, "protectdocument.box.backgrounds");
    assert_eq!(steps(&w), before, "nothing is written before OK");
    press(&mut w, "protectdocument.ok");
    w.rest();
    assert_eq!(state(&w)["protectDocument"], Value::Null, "the dialog is closed");
    assert_eq!(steps(&w), before + 1);
    let held = run(&mut w, "document.protection", json!({}));
    assert_eq!(held, json!({"styles": true, "shapes": false, "preview": false, "backgrounds": true, "masters": false}));
    // It opens with what the drawing holds, and Cancel and Escape write nothing.
    choose(&mut w, "explorer.drawing", "protect");
    assert_eq!(state(&w)["protectDocument"]["styles"], json!(true));
    press(&mut w, "protectdocument.box.shapes");
    press(&mut w, "protectdocument.cancel");
    w.rest();
    assert_eq!(run(&mut w, "document.protection", json!({}))["shapes"], json!(false));
    choose(&mut w, "explorer.drawing", "protect");
    press(&mut w, "protectdocument.box.shapes");
    key(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    assert_eq!(state(&w)["protectDocument"], Value::Null);
    assert_eq!(steps(&w), before + 1);
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- Delete Style ----------------------------------------------------------------------------------------------------------------------

#[test]
fn delete_style_of_a_styles_row_deletes_it_and_is_grey_for_a_built_in_one() {
    let mut w = window_with_explorer();
    run(&mut w, "style.add", json!({"name": "Mine"}));
    open_branch(&mut w, "styles");
    let row = style_row(&mut w, "Mine");
    let before = steps(&w);
    choose(&mut w, &row, "deletestyle");
    assert!(styles(&mut w).iter().all(|s| s["name"] != json!("Mine")));
    assert_eq!(steps(&w), before + 1);
    let root = style_row(&mut w, "No Style");
    right_click(&mut w, &root);
    assert!(!enabled(&w, "explorer.menu.deletestyle"), "a built-in style stays");
}

// ---- Define Styles ---------------------------------------------------------------------------------------------------------------------

/// The window with the Define Styles dialog open from the Styles folder.
fn window_with_define_styles() -> Window {
    let mut w = window_with_explorer();
    choose(&mut w, "explorer.branch.styles", "definestyles");
    assert!(drawn(&w, "definestyles.name"), "{:?}", w.state().notice());
    w
}

#[test]
fn define_styles_adds_a_style_and_keeps_the_dialog_open() {
    let mut w = window_with_define_styles();
    assert_eq!(state(&w)["defineStyles"]["name"], json!(""), "with nothing selected the Name box stands on a new style");
    assert!(drawn(&w, "definestyles.ok") && !drawn(&w, "definestyles.apply"), "with nothing selected the foot has OK");
    replace_text(&mut w, "definestyles.name", "Thick");
    press(&mut w, "definestyles.includes.fill");
    press(&mut w, "definestyles.hidden");
    press(&mut w, "definestyles.add");
    w.rest();
    let made = style_named(&mut w, "Thick");
    assert_eq!((made["fill"].clone(), made["text"].clone(), made["hidden"].clone()), (json!(false), json!(true), json!(true)), "{made}");
    assert_ne!(state(&w)["defineStyles"], Value::Null, "the dialog stays");
    assert_eq!(state(&w)["defineStyles"]["name"], json!("Thick"), "and shows the style in Name");
    // OK with nothing changed writes nothing more.
    let before = steps(&w);
    press(&mut w, "definestyles.ok");
    w.rest();
    assert_eq!(state(&w)["defineStyles"], Value::Null);
    assert_eq!(steps(&w), before);
}

#[test]
fn define_styles_changes_the_style_named_and_cancel_keeps_it_as_it_was() {
    let mut w = window_with_define_styles();
    run(&mut w, "style.add", json!({"name": "Mine"}));
    let id = style_named(&mut w, "Mine")["id"].as_u64().unwrap();
    press(&mut w, "definestyles.name.list");
    assert!(drawn(&w, "definestyles.name.item.new"), "the list begins with a new style");
    press(&mut w, &format!("definestyles.name.item.{id}"));
    w.rest();
    assert_eq!(state(&w)["defineStyles"]["name"], json!("Mine"));
    press(&mut w, "definestyles.includes.line");
    press(&mut w, "definestyles.cancel");
    w.rest();
    assert_eq!(style_named(&mut w, "Mine")["line"], json!(true));
    choose(&mut w, "explorer.branch.styles", "definestyles");
    press(&mut w, "definestyles.name.list");
    press(&mut w, &format!("definestyles.name.item.{id}"));
    press(&mut w, "definestyles.includes.line");
    press(&mut w, "definestyles.ok");
    w.rest();
    assert_eq!(style_named(&mut w, "Mine")["line"], json!(false), "OK saves");
}

#[test]
fn with_a_shape_selected_apply_stands_in_the_place_of_ok_gives_the_style_and_closes() {
    let mut w = window_with_explorer();
    run(&mut w, "style.add", json!({"name": "Mine"}));
    let id = u32::try_from(style_named(&mut w, "Mine")["id"].as_u64().unwrap()).unwrap();
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    open_branch(&mut w, "styles");
    let row = style_row(&mut w, "Mine");
    choose(&mut w, &row, "definestyles");
    assert_eq!(state(&w)["defineStyles"]["name"], json!("Mine"), "the row's style is shown");
    assert!(drawn(&w, "definestyles.apply") && !drawn(&w, "definestyles.ok"));
    press(&mut w, "definestyles.includes.fill");
    let before = steps(&w);
    press(&mut w, "definestyles.apply");
    w.rest();
    assert_eq!(state(&w)["defineStyles"], Value::Null, "Apply closes the dialog");
    assert_eq!(steps(&w), before + 1, "the change and the giving are one step");
    assert_eq!(w.state().session().history().unwrap().next_undo_label(), Some("Define Styles"));
    assert_eq!(style_named(&mut w, "Mine")["fill"], json!(false), "the change is written");
    let d = w.state().session().document().unwrap();
    let at = d.find_shape(diacraft_doc::Owner::Page(1), 1).unwrap();
    let links = d.shape(&at).unwrap().sheet.links;
    assert_eq!((links.line, links.fill, links.text), (Some(id), None, Some(id)), "a style that includes no fill gives no link for it");
}

#[test]
fn a_shape_selected_starts_on_its_style_and_a_new_name_is_added_and_given_in_one_step() {
    let mut w = window_with_explorer();
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    choose(&mut w, "explorer.branch.styles", "definestyles");
    assert_eq!(state(&w)["defineStyles"]["name"], json!("No Style"), "a shape with no style of its own has style 0");
    replace_text(&mut w, "definestyles.name", "Fresh");
    let before = steps(&w);
    press(&mut w, "definestyles.apply");
    w.rest();
    assert_eq!(steps(&w), before + 1);
    let id = u32::try_from(style_named(&mut w, "Fresh")["id"].as_u64().unwrap()).unwrap();
    let d = w.state().session().document().unwrap();
    let at = d.find_shape(diacraft_doc::Owner::Page(1), 1).unwrap();
    assert_eq!(d.shape(&at).unwrap().sheet.links.line, Some(id));
}

#[test]
fn rename_opens_the_rename_dialog() {
    let mut w = window_with_define_styles();
    run(&mut w, "style.add", json!({"name": "Mine"}));
    let id = style_named(&mut w, "Mine")["id"].as_u64().unwrap();
    press(&mut w, "definestyles.name.list");
    press(&mut w, &format!("definestyles.name.item.{id}"));
    press(&mut w, "definestyles.rename");
    w.rest();
    replace_text(&mut w, "renamestyle.name", "Theirs");
    press(&mut w, "renamestyle.ok");
    w.rest();
    assert_eq!(style_named(&mut w, "Theirs")["id"], json!(id));
    assert_eq!(w.state().session().history().unwrap().next_undo_label(), Some("Define Styles"));
    assert_eq!(state(&w)["defineStyles"]["name"], json!("Theirs"), "Define Styles shows the new name");
}

#[test]
fn a_rename_keeps_a_changed_box_and_ok_writes_the_change_with_the_new_name() {
    let mut w = window_with_define_styles();
    run(&mut w, "style.add", json!({"name": "Mine"}));
    let id = style_named(&mut w, "Mine")["id"].as_u64().unwrap();
    press(&mut w, "definestyles.name.list");
    press(&mut w, &format!("definestyles.name.item.{id}"));
    press(&mut w, "definestyles.includes.line");
    assert_eq!(state(&w)["defineStyles"]["line"], json!(false), "the Line box is cleared");
    press(&mut w, "definestyles.rename");
    w.rest();
    replace_text(&mut w, "renamestyle.name", "Theirs");
    press(&mut w, "renamestyle.ok");
    w.rest();
    assert_eq!(state(&w)["defineStyles"]["line"], json!(false), "the cleared box stays after the rename: {}", state(&w)["defineStyles"]);
    press(&mut w, "definestyles.ok");
    w.rest();
    let theirs = style_named(&mut w, "Theirs");
    assert_eq!((theirs["id"].clone(), theirs["line"].clone()), (json!(id), json!(false)), "the style has the new name and no line: {theirs}");
}

#[test]
fn text_opens_the_text_dialog_for_the_style() {
    let mut w = window_with_define_styles();
    run(&mut w, "style.add", json!({"name": "Mine"}));
    let id = style_named(&mut w, "Mine")["id"].as_u64().unwrap();
    press(&mut w, "definestyles.name.list");
    press(&mut w, &format!("definestyles.name.item.{id}"));
    press(&mut w, "definestyles.textbutton");
    w.rest();
    assert_eq!(state(&w)["textDialog"], json!("Font"), "{:?}", w.state().notice());
    press(&mut w, "textdialog.bold");
    press(&mut w, "textdialog.ok");
    w.rest();
    assert_eq!(state(&w)["textDialog"], Value::Null);
    let d = w.state().session().document().unwrap();
    let style = d.styles.iter().find(|s| u64::from(s.id) == id).unwrap();
    assert!(style.sheet.section(&diacraft_doc::SectionKey::new("Character", None)).is_some(), "the style holds the letters");
}

#[test]
fn shape_opens_a_dialog_for_the_line_and_the_fill_of_the_style() {
    let mut w = window_with_define_styles();
    run(&mut w, "style.add", json!({"name": "Mine"}));
    let id = style_named(&mut w, "Mine")["id"].as_u64().unwrap();
    press(&mut w, "definestyles.name.list");
    press(&mut w, &format!("definestyles.name.item.{id}"));
    press(&mut w, "definestyles.shapebutton");
    w.rest();
    replace_text(&mut w, "styleshape.line.weight", "3 pt");
    press(&mut w, "styleshape.ok");
    w.rest();
    let d = w.state().session().document().unwrap();
    let style = d.styles.iter().find(|s| u64::from(s.id) == id).unwrap();
    let weight = style.sheet.cell("LineWeight").and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap();
    assert!((weight - 3.0 / 72.0).abs() < 1.0e-6, "{weight}");
}

// ---- what Protect Document grays --------------------------------------------------------------------------------------------------------

#[test]
fn styles_protection_grays_define_styles_and_delete_style_and_refuses_the_window_command() {
    let mut w = window_with_explorer();
    run(&mut w, "style.add", json!({"name": "Mine"}));
    run(&mut w, "document.protect", json!({"styles": true}));
    open_branch(&mut w, "styles");
    right_click(&mut w, "explorer.branch.styles");
    assert!(!enabled(&w, "explorer.menu.definestyles"));
    key(&mut w, Key::Escape, Modifiers::NONE);
    let row = style_row(&mut w, "Mine");
    right_click(&mut w, &row);
    assert!(!enabled(&w, "explorer.menu.definestyles") && !enabled(&w, "explorer.menu.deletestyle"));
    key(&mut w, Key::Escape, Modifiers::NONE);
    let error = w.state_mut().execute("window.defineStyles", &json!({})).unwrap_err().to_string();
    assert!(error.contains("Styles") && error.contains("Protect Document"), "{error}");
}

#[test]
fn background_protection_grays_delete_page_of_a_background_page_alone() {
    let mut w = window_with_explorer();
    run(&mut w, "page.add", json!({"name": "Back", "background": true}));
    run(&mut w, "page.add", json!({"name": "Second"}));
    run(&mut w, "document.protect", json!({"backgrounds": true}));
    open_branch(&mut w, "background_pages");
    right_click(&mut w, "explorer.page.2");
    assert!(!enabled(&w, "explorer.menu.deletepage"));
    assert!(enabled(&w, "explorer.menu.pagesetup"), "nothing else of the page is stopped");
    key(&mut w, Key::Escape, Modifiers::NONE);
    right_click(&mut w, "explorer.page.3");
    assert!(enabled(&w, "explorer.menu.deletepage"));
}

// ---- Show Document Stencil -------------------------------------------------------------------------------------------------------------

fn shown(w: &Window) -> bool {
    state(w)["documentStencil"] == json!(true)
}

#[test]
fn the_document_stencil_is_one_switch_in_three_places() {
    let mut w = window_with_explorer();
    run_command(&mut w, "window.developer", json!({"on": true}));
    run_command(&mut w, "window.tab", json!({"tab": "Developer"}));
    assert!(!shown(&w));
    assert!(!drawn(&w, "shapes.stencil.Document Stencil"));
    // The Masters folder's row turns it on.
    let before = steps(&w);
    choose(&mut w, "explorer.branch.masters", "documentstencil");
    assert!(shown(&w), "{:?}", w.state().notice());
    assert_eq!(steps(&w), before, "it is no step of the history");
    assert!(drawn(&w, "shapes.stencil.Document Stencil"));
    assert_eq!(state(&w)["stencil"], json!("document"), "showing it opens it");
    assert!(drawn(&w, "shapes.tile.Rectangle"), "the drawing's own masters are its tiles");
    // Developer > Document Stencil turns it off, and More Shapes on again.
    press(&mut w, "ribbon.Developer.DocumentStencil");
    w.rest();
    assert!(!shown(&w));
    assert!(!drawn(&w, "shapes.stencil.Document Stencil"));
    press(&mut w, "shapes.more");
    press(&mut w, "shapes.moreMenu.documentStencil");
    w.rest();
    assert!(shown(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_document_stencil_row_stands_after_quick_shapes_and_closes_it() {
    let mut w = window_with_explorer();
    run_command(&mut w, "window.documentStencil", json!({"shown": true}));
    w.rest();
    let mut rows = elements_named(&w, "shapes.stencil.");
    rows.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
    let names: Vec<String> = rows.into_iter().map(|(n, ..)| n.trim_start_matches("shapes.stencil.").to_owned()).collect();
    assert_eq!(&names[..2], ["Quick Shapes", "Document Stencil"], "{names:?}");
    run_command(&mut w, "shapes.closeStencil", json!({"id": "document"}));
    w.rest();
    assert!(!shown(&w));
}

#[test]
fn a_master_of_the_document_stencil_drops_as_an_instance_of_it() {
    let mut w = window_with_explorer();
    run_command(&mut w, "window.documentStencil", json!({"shown": true}));
    run_command(&mut w, "window.stencil", json!({"stencil": "Document Stencil"}));
    w.rest();
    let tile = rect_of(&w, "shapes.tile.Rectangle");
    click(&mut w, tile.center());
    let before = steps(&w);
    run_command(&mut w, "shapes.insertSelected", json!({}));
    w.rest();
    assert_eq!(steps(&w), before + 1, "{:?}", w.state().notice());
    let d = w.state().session().document().unwrap();
    assert_eq!(d.masters.len(), 1, "no second master");
    assert_eq!(d.pages.iter().next().unwrap().shapes.len(), 2);
}

// ---- the drawing's masters ---------------------------------------------------------------------------------------------------------------

#[test]
fn new_master_of_the_masters_folder_makes_a_master_of_the_drawing() {
    let mut w = window_with_explorer();
    let masters = |w: &Window| w.state().session().document().unwrap().masters.len();
    let before = masters(&w);
    choose(&mut w, "explorer.branch.masters", "newmaster");
    assert_eq!(state(&w)["masterProperties"]["master"], Value::Null, "{:?}", w.state().notice());
    type_text(&mut w, "Crate");
    press(&mut w, "master.ok");
    w.rest();
    assert!(state(&w)["masterProperties"].is_null(), "{}", state(&w)["masterProperties"]);
    assert_eq!(masters(&w), before + 1);
}

#[test]
fn master_shapes_protection_grays_the_rows_that_change_a_master_of_the_drawing() {
    let mut w = window_with_explorer();
    run(&mut w, "document.protect", json!({"masters": true}));
    right_click(&mut w, "explorer.branch.masters");
    assert!(!enabled(&w, "explorer.menu.newmaster"));
    assert!(enabled(&w, "explorer.menu.documentstencil"), "showing the stencil changes no master");
    key(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    open_branch(&mut w, "masters");
    w.rest();
    let id = w.state().session().document().unwrap().masters.iter().next().unwrap().id;
    right_click(&mut w, &format!("explorer.master.{id}"));
    for row in ["editmaster", "rename", "deletemaster"] {
        assert!(!enabled(&w, &format!("explorer.menu.{row}")), "{row}");
    }
    key(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    run_command(&mut w, "window.documentStencil", json!({"shown": true}));
    w.rest();
    right_click(&mut w, "shapes.tile.Rectangle");
    for row in ["cut", "paste", "newMaster", "deleteMaster", "renameMaster", "editMaster"] {
        assert!(!enabled(&w, &format!("shapes.tileMenu.{row}")), "{row}");
    }
    assert!(enabled(&w, "shapes.tileMenu.copy"), "a copy changes no master");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_document_stencil_stays_shown_with_the_drawing() {
    let mut w = window_with_explorer();
    run_command(&mut w, "window.documentStencil", json!({"shown": true}));
    w.rest();
    assert_eq!(run(&mut w, "document_stencil.settings", json!({}))["on"], json!(true));
    run(&mut w, "document_stencil.set", json!({"on": false}));
    assert!(!shown(&w));
    assert!(!drawn(&w, "shapes.stencil.Document Stencil"));
}

/// With a master's window in front, the Show Document Stencil check box reads and turns the drawing's switch, and the window has no change.
#[test]
fn the_document_stencil_check_box_turns_the_drawing_with_a_masters_window_in_front() {
    let mut w = window_with_explorer();
    let master = w.state().session().document().unwrap().masters.iter().next().unwrap().id;
    run(&mut w, "document_stencil.set", json!({"on": true}));
    run_command(&mut w, "master.edit", json!({"master": master}));
    assert!(shown(&w), "the check box reads the drawing's switch: {:?}", state(&w)["documentStencil"]);
    press(&mut w, "shapes.more");
    press(&mut w, "shapes.moreMenu.documentStencil");
    w.rest();
    assert!(!shown(&w), "the check box turns the drawing's stencil off");
    let listed = w.state_mut().execute("document.list", &json!({})).unwrap();
    let entry = listed["documents"].as_array().unwrap().iter().find(|d| d["id"] == "master:1").cloned().expect("the master's window");
    assert_eq!(entry["unsaved"], json!(false), "the master's window has no change: {listed}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of the menus and dialogs, in the light and the dark theme, for a person to look at.
#[test]
#[ignore = "writes pictures of the dialogs to EXPLORER_SHOTS, for a person to look at"]
fn a_look_at_the_dialogs() {
    let dir = std::path::PathBuf::from(std::env::var_os("EXPLORER_SHOTS").expect("EXPLORER_SHOTS names the folder to write to"));
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
        let mut w = fast_window_with(app, [1100.0, 760.0], textures.clone());
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
        run_command(&mut w, "window.pane", json!({"pane": "drawing_explorer", "shown": true}));
        run_command(&mut w, "style.add", json!({"name": "Thick"}));
        let save = |w: &Window, name: &str| save_png(&dir.join(format!("{name}-{theme}.png")), paint(w, &textures));
        for (row, name) in [("explorer.drawing", "drawing-menu"), ("explorer.branch.masters", "masters-menu")] {
            right_click(&mut w, row);
            save(&w, name);
            key(&mut w, Key::Escape, Modifiers::NONE);
        }
        choose(&mut w, "explorer.drawing", "protect");
        save(&w, "protect-document");
        press(&mut w, "protectdocument.cancel");
        choose(&mut w, "explorer.branch.styles", "definestyles");
        save(&w, "define-styles");
        press(&mut w, "definestyles.name.list");
        save(&w, "define-styles-names");
        key(&mut w, Key::Escape, Modifiers::NONE);
        let mine = style_named(&mut w, "Thick")["id"].as_u64().unwrap();
        run_command(&mut w, "window.defineStyles", json!({"style": mine}));
        press(&mut w, "definestyles.shapebutton");
        save(&w, "style-shape");
        press(&mut w, "styleshape.cancel");
        press(&mut w, "definestyles.rename");
        save(&w, "rename-style");
        press(&mut w, "renamestyle.cancel");
        press(&mut w, "definestyles.cancel");
        run_command(&mut w, "window.documentStencil", json!({"shown": true}));
        run_command(&mut w, "window.stencil", json!({"stencil": "Document Stencil"}));
        save(&w, "document-stencil");
    }
}
