//! Stencils made, edited and saved in the Shapes window (DOCSTENCIL aside): New Stencil, the mark of a change, the title's menu and Save As.

use std::path::PathBuf;
use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::prefs::{DesktopStore, MyShapesStore};
use diacraft_ui_egui::{DiacraftApp, SavePicker, SaveRequest};
use egui::accesskit::Toggled;
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::edit::text::editing::edit_window_with;
use crate::features::operations::operations::developer_window;
use crate::files::stencil_close::{Asked, new_master};
use crate::stencils::stencil_files::{scroll_into_the_titles, title_menu};
use crate::support::{Rest, TempDir, Window, fast_window, move_to, press, run_command};

const WIDE: [f32; 2] = [1280.0, 900.0];

/// A window whose Save dialog answers `dir/<the name it was asked to start with>`, records what it was asked, and whose My Shapes is `dir`.
fn window(dir: PathBuf, asked: &Asked) -> Window {
    let asked = Arc::clone(asked);
    let store: Arc<dyn MyShapesStore> = Arc::new(DesktopStore::new(dir.clone()));
    let save: SavePicker = Arc::new(move |request: SaveRequest| {
        let answer = dir.join(&request.name);
        asked.lock().unwrap().push(request);
        Some(answer)
    });
    edit_window_with(WIDE, |app| app.with_save_picker(save).with_my_shapes_store(store))
}

/// A click on the control called `name`, then the window comes to rest.
fn hit(w: &mut Window, name: &str) {
    press(w, name);
    w.rest();
}

fn element_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// The right-click menu of the title row of the stencil `name`, left open.
fn open_title_menu(w: &mut Window, name: &str) {
    use egui::{Event, Modifiers, PointerButton};
    let row = format!("shapes.stencil.{name}");
    // The window scrolls the list to the stencil on view, which may hide this row.
    scroll_into_the_titles(w, &row);
    let at = w.state().element(&row).unwrap().rect.center();
    for _ in 0..3 {
        move_to(w, at);
    }
    for pressed in [true, false] {
        crate::support::input(w, Event::PointerButton { pos: at, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
    }
    w.step();
    w.step();
}

/// The rows of the open title menu from the top, each with whether it can be used.
fn title_rows(w: &Window) -> Vec<(String, bool)> {
    let mut rows = crate::support::elements_named(w, "shapes.titleMenu.");
    rows.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y));
    rows.into_iter().map(|(name, _, enabled)| (name.trim_start_matches("shapes.titleMenu.").to_owned(), enabled)).collect()
}

fn enabled_of(rows: &[(String, bool)], name: &str) -> bool {
    rows.iter().find(|(row, _)| row == name).unwrap_or_else(|| panic!("no row {name} in {rows:?}")).1
}

fn toggled(w: &Window, label: &str) -> Option<Toggled> {
    w.get_by_label(label).accesskit_node().toggled()
}

fn last_command(w: &Window) -> (String, Value) {
    w.state().session().journal().last().cloned().expect("a command ran")
}

/// Whether `document.list` has the stencil `id` open for editing.
fn is_editing(w: &mut Window, id: &str) -> bool {
    let listed = w.state_mut().execute("document.list", &json!({})).unwrap();
    let wanted = format!("stencil:{id}");
    listed["documents"].as_array().unwrap().iter().any(|d| d["id"] == Value::String(wanted.clone()))
}

/// A stencil file of `masters` masters at `path`, made by another session.
fn saved_stencil(path: &std::path::Path, masters: usize) {
    let mut other = Session::new();
    other.execute("file.new", &json!({})).unwrap();
    let id = other.execute("stencil.new", &json!({})).unwrap()["id"].clone();
    for _ in 0..masters {
        other.execute("master.new", &json!({"stencil": id})).unwrap();
    }
    other.execute("stencil.save_as", &json!({"stencil": id, "path": path.to_str().unwrap()})).unwrap();
}

/// A window with the stencil file at `path` open to read only.
fn with_read_only(path: &std::path::Path, dir: PathBuf, asked: &Asked) -> Window {
    let mut w = window(dir, asked);
    run_command(&mut w, "stencil.open", json!({"path": path.to_str().unwrap()}));
    w
}

#[test]
fn new_stencil_from_more_shapes_is_on_view_and_has_a_mark_after_a_change_and_none_after_a_save() {
    let dir = TempDir::new("stencil-editing-new");
    let asked = Asked::default();
    let mut w = window(dir.path().to_path_buf(), &asked);
    hit(&mut w, "shapes.more");
    assert!(element_enabled(&w, "shapes.moreMenu.newMetric") && element_enabled(&w, "shapes.moreMenu.newUs"));
    hit(&mut w, "shapes.moreMenu.newMetric");
    assert_eq!(last_command(&w), ("stencil.new".to_owned(), json!({"units": "metric"})));
    assert_eq!(w.state_mut().current_stencil().as_deref(), Some("file-1"), "the new stencil is on view");
    assert!(w.state().element("shapes.mark.Stencil1").is_none(), "no mark before a change");

    new_master(&mut w, Some("file-1"));
    assert!(w.state().element("shapes.mark.Stencil1").is_some(), "a change puts the mark");
    w.get_by_label("Stencil1, not saved");

    title_menu(&mut w, "Stencil1", "save");
    assert_eq!(asked.lock().unwrap().len(), 1, "no file yet: the Save dialog");
    assert_eq!(asked.lock().unwrap()[0].directory.as_deref(), Some(dir.path()), "it starts in My Shapes");
    assert!(dir.file("Stencil1.diacraft-stencil").is_file());
    assert!(w.state().element("shapes.mark.Stencil1").is_none(), "a save takes the mark away");
}

#[test]
fn the_developer_tabs_buttons_make_stencils_in_each_units_and_are_greyed_with_no_drawing() {
    let dir = TempDir::new("stencil-editing-developer");
    let mut w = developer_window(&dir, "", [1600.0, 900.0]);
    hit(&mut w, "ribbon.Developer.NewBlankStencilUS");
    assert_eq!(last_command(&w), ("stencil.new".to_owned(), json!({"units": "us"})));
    hit(&mut w, "ribbon.Developer.NewBlankStencilMetric");
    assert_eq!(last_command(&w), ("stencil.new".to_owned(), json!({"units": "metric"})));
    assert_eq!(w.state_mut().current_stencil().as_deref(), Some("file-2"), "the latest is on view");

    let mut bare = fast_window(DiacraftApp::new(Session::new(), None), [1600.0, 900.0]);
    bare.rest();
    run_command(&mut bare, "window.developer", json!({"on": true}));
    run_command(&mut bare, "window.tab", json!({"tab": "Developer"}));
    assert!(!element_enabled(&bare, "ribbon.Developer.NewBlankStencilUS"), "no drawing is open");
    hit(&mut bare, "shapes.more");
    assert!(!element_enabled(&bare, "shapes.moreMenu.newMetric") && !element_enabled(&bare, "shapes.moreMenu.newUs"));
}

#[test]
fn a_title_menu_offers_what_the_stencil_allows() {
    let dir = TempDir::new("stencil-editing-menus");
    let path = dir.file("Pipes.diacraft-stencil");
    saved_stencil(&path, 1);
    let mut w = with_read_only(&path, dir.path().to_path_buf(), &Asked::default());

    open_title_menu(&mut w, "Basic Shapes");
    let rows = title_rows(&w);
    let names: Vec<&str> = rows.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["edit", "save", "saveAs", "properties", "order", "reset", "float", "close"]);
    assert!(!enabled_of(&rows, "edit"), "a stencil of DiaCraft cannot be edited");
    assert!(!enabled_of(&rows, "save") && enabled_of(&rows, "saveAs") && !enabled_of(&rows, "properties"));
    crate::edit::text::editing::key(&mut w, egui::Key::Escape, egui::Modifiers::NONE);

    open_title_menu(&mut w, "Pipes");
    let rows = title_rows(&w);
    assert!(enabled_of(&rows, "edit") && !enabled_of(&rows, "save") && enabled_of(&rows, "saveAs"), "{rows:?}");
    assert_eq!(toggled(&w, "Edit Stencil"), Some(Toggled::False));
    crate::edit::text::editing::key(&mut w, egui::Key::Escape, egui::Modifiers::NONE);

    title_menu(&mut w, "Pipes", "edit");
    new_master(&mut w, Some("file-1"));
    open_title_menu(&mut w, "Pipes");
    let rows = title_rows(&w);
    assert!(enabled_of(&rows, "edit") && enabled_of(&rows, "save") && enabled_of(&rows, "saveAs"), "{rows:?}");
    assert_eq!(toggled(&w, "Edit Stencil"), Some(Toggled::True), "it is ticked while editing");
}

#[test]
fn edit_stencil_begins_and_ends_the_editing_and_is_greyed_for_a_stencil_with_no_file() {
    let dir = TempDir::new("stencil-editing-toggle");
    let path = dir.file("Pipes.diacraft-stencil");
    saved_stencil(&path, 1);
    let mut w = with_read_only(&path, dir.path().to_path_buf(), &Asked::default());
    assert!(!is_editing(&mut w, "file-1"));
    title_menu(&mut w, "Pipes", "edit");
    assert!(is_editing(&mut w, "file-1"));
    assert!(w.state().element("shapes.mark.Pipes").is_none(), "editing alone is no change");
    title_menu(&mut w, "Pipes", "edit");
    assert!(!is_editing(&mut w, "file-1"), "with no change it ends with no question");
    assert!(!w.state().prompt_open());

    hit(&mut w, "shapes.more");
    hit(&mut w, "shapes.moreMenu.newUs");
    open_title_menu(&mut w, "Stencil1");
    assert!(!enabled_of(&title_rows(&w), "edit"), "a stencil with no file has nothing to go back to");
}

#[test]
fn edit_stencil_says_that_a_file_changed_on_the_disk() {
    let dir = TempDir::new("stencil-editing-changed");
    let path = dir.file("Pipes.diacraft-stencil");
    saved_stencil(&path, 1);
    let mut w = with_read_only(&path, dir.path().to_path_buf(), &Asked::default());
    saved_stencil(&path, 3);
    title_menu(&mut w, "Pipes", "edit");
    let said = w.state().notice().unwrap_or_default().to_owned();
    assert!(said.contains("Pipes") && said.contains("changed on the disk"), "{said:?}");
}

#[test]
fn save_as_of_a_stencil_of_diacraft_puts_the_copy_where_it_stood_and_shows_it() {
    let dir = TempDir::new("stencil-editing-save-as");
    let asked = Asked::default();
    let mut w = window(dir.path().to_path_buf(), &asked);
    let at = |w: &mut Window, id: &str| w.state_mut().stencil_list().iter().position(|s| s.id == id);
    let before = at(&mut w, "basic").expect("Basic Shapes is open");
    title_menu(&mut w, "Basic Shapes", "saveAs");
    assert_eq!(asked.lock().unwrap()[0].name, "Basic Shapes.diacraft-stencil");
    assert_eq!(asked.lock().unwrap()[0].directory.as_deref(), Some(dir.path()), "it starts in My Shapes");
    assert!(dir.file("Basic Shapes.diacraft-stencil").is_file());
    assert_eq!(at(&mut w, "file-2"), Some(before), "the copy stands where the original stood");
    assert_eq!(w.state_mut().current_stencil().as_deref(), Some("file-2"), "and is on view");
}

#[test]
fn a_new_stencil_is_made_and_saved_with_the_shapes_window_floating_and_with_its_strip_closed() {
    for floating in [true, false] {
        let dir = TempDir::new("stencil-editing-placed");
        let mut w = window(dir.path().to_path_buf(), &Asked::default());
        let more = if floating {
            run_command(&mut w, "window.paneFloat", json!({"pane": "shapes", "floating": true}));
            "shapes.more"
        } else {
            run_command(&mut w, "window.shapes", json!({"shown": false}));
            "shapes.stripMore"
        };
        hit(&mut w, more);
        hit(&mut w, "shapes.moreMenu.newUs");
        assert_eq!(w.state_mut().current_stencil().as_deref(), Some("file-1"), "floating: {floating}");
        if floating {
            new_master(&mut w, Some("file-1"));
            title_menu(&mut w, "Stencil1", "save");
            assert!(dir.file("Stencil1.diacraft-stencil").is_file());
        }
    }
}
