//! My Shapes from the Shapes window (and -5): More Shapes, My Shapes, and a master's Add to My Shapes, with the card
//! of Add to New Stencil. Every test keeps My Shapes in a folder of its own, or in a store of its own.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::prefs::{DesktopStore, KeptIn, MyShapesError, MyShapesFile, MyShapesName, MyShapesStore};
use egui::accesskit::{Role, Toggled};
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::json;

use crate::edit::text::editing::{edit_window_with, key, type_text};
use crate::files::saving::ctrl;
use crate::files::stencil_close::{ask_to_close, press_to_the_end, stencil_unsaved};
use crate::stencils::stencil_files::write_stencil;
use crate::support::{Rest, TempDir, Window, elements_named, input, move_to, press, run_command, scroll_bars};

const WIDE: [f32; 2] = [1280.0, 900.0];

/// A store that cannot be looked at, as a browser whose storage is closed to the page.
struct NoFolder;

impl MyShapesStore for NoFolder {
    fn list(&self) -> Result<Vec<MyShapesFile>, MyShapesError> {
        Err(MyShapesError::Failed("the storage of this browser cannot be reached".to_owned()))
    }

    fn read(&self, _: &MyShapesName, _: u64) -> Result<Option<Vec<u8>>, MyShapesError> {
        Ok(None)
    }

    fn write(&self, _: &MyShapesName, _: &[u8]) -> Result<(), MyShapesError> {
        Err(MyShapesError::Refused("the storage of this browser cannot be reached".to_owned()))
    }

    fn kept_in(&self) -> KeptIn {
        KeptIn::Browser
    }
}

/// A window on a new drawing whose My Shapes is the folder `dir`.
fn window_sized(dir: &Path, size: [f32; 2]) -> Window {
    let store: Arc<dyn MyShapesStore> = Arc::new(DesktopStore::new(dir.to_path_buf()));
    edit_window_with(size, |app| app.with_my_shapes_store(store))
}

fn window(dir: &Path) -> Window {
    window_sized(dir, WIDE)
}

/// A click on the control `name`, then the window comes to rest.
fn hit(w: &mut Window, name: &str) {
    press(w, name);
    w.rest();
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn: {:?}", elements_named(w, "shapes."))).enabled
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn: {:?}", elements_named(w, "shapes."))).rect
}

/// The names of the elements whose name starts with `prefix`, with the prefix off, from the top.
fn named(w: &Window, prefix: &str) -> Vec<String> {
    let mut found = elements_named(w, prefix);
    found.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y).then(a.1.min.x.total_cmp(&b.1.min.x)));
    found.into_iter().map(|(name, ..)| name.trim_start_matches(prefix).to_owned()).collect()
}

/// A stencil file of one empty master, called Master.0, at `path`, made by another session.
fn stencil_file(path: &Path) {
    let mut other = Session::new();
    other.execute("file.new", &json!({})).unwrap();
    let id = other.execute("stencil.new", &json!({})).unwrap()["id"].clone();
    other.execute("master.new", &json!({"stencil": id})).unwrap();
    other.execute("stencil.save_as", &json!({"stencil": id, "path": path.to_str().unwrap()})).unwrap();
}

/// The names of the masters of the stencil file at `path`, as a fresh session reads them.
fn masters_in(path: &Path) -> Vec<String> {
    let mut other = Session::new();
    other.execute("file.new", &json!({})).unwrap();
    let opened = other.execute("stencil.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    opened["masters"].as_array().expect("masters").iter().map(|m| m["name"].as_str().expect("a name").to_owned()).collect()
}

/// The ids of the stencils the engine has open.
fn engine_open(w: &mut Window) -> Vec<String> {
    let list = w.state_mut().execute("stencil.list", &json!({})).unwrap();
    list["stencils"].as_array().expect("stencils").iter().filter_map(|s| s["id"].as_str().map(str::to_owned)).collect()
}

/// The number of steps the drawing has to undo.
fn undo_steps(w: &Window) -> usize {
    w.state().session().history().expect("a drawing").undo_len()
}

/// More Shapes, then My Shapes.
fn open_my_shapes(w: &mut Window) {
    hit(w, "shapes.more");
    hit(w, "shapes.moreMenu.myShapes");
}

/// Escape closes one menu at a time: enough of them closes all.
fn close_menus(w: &mut Window) {
    for _ in 0..4 {
        key(w, Key::Escape, Modifiers::NONE);
    }
}

/// The stencil file `Mine.vssx` (Box, Triangle and others) of the folder `dir`, opened and on view.
fn show_mine(w: &mut Window, dir: &TempDir) -> PathBuf {
    let path = write_stencil(dir, "Mine.vssx");
    run_command(w, "stencil.open", json!({"path": path.to_str().unwrap()}));
    path
}

/// Opens `file` of My Shapes by the command. → its id.
fn open_mine(w: &mut Window, file: &str) -> String {
    let answer = w.state_mut().execute("stencil.open", &json!({"my_shapes": file})).unwrap();
    w.rest();
    answer["id"].as_str().expect("an id").to_owned()
}

/// The right button on the element `name`.
fn right_click(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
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

/// A click on the element `name` with Ctrl held, which adds its tile to the selection.
fn ctrl_click(w: &mut Window, name: &str) {
    let at: Pos2 = rect_of(w, name).center();
    for _ in 0..3 {
        move_to(w, at);
    }
    let held = Modifiers { ctrl: true, command: true, ..Modifiers::NONE };
    w.input_mut().events.push(Event::ModifiersChanged(held));
    for pressed in [true, false] {
        input(w, Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: held });
    }
    w.input_mut().events.push(Event::ModifiersChanged(Modifiers::NONE));
    w.step();
    w.rest();
}

/// The menu of the tile of `master`, then Add to My Shapes, left open.
fn open_add_to(w: &mut Window, master: &str) {
    right_click(w, &format!("shapes.tile.{master}"));
    hit(w, "shapes.tileMenu.addToMyShapes");
}

/// Add to My Shapes of `master`, to the stencil of the row `row`.
fn add_to(w: &mut Window, master: &str, row: &str) {
    open_add_to(w, master);
    hit(w, &format!("shapes.addTo.{row}"));
}

/// Runs `check` with a window that asks for the name of a new stencil of My Shapes, for a master of a stencil file.
pub(crate) fn with_the_card_of_a_new_stencil(check: &mut dyn FnMut(&mut Window)) {
    let (dir, other) = (TempDir::new("my-shapes-card"), TempDir::new("my-shapes-card-source"));
    let mut w = window(dir.path());
    show_mine(&mut w, &other);
    open_add_to(&mut w, "Box");
    hit(&mut w, "shapes.addToNew");
    check(&mut w);
}

/// The box of the card holds `name`, typed over what it held.
fn type_name(w: &mut Window, name: &str) {
    key(w, Key::A, ctrl());
    type_text(w, name);
}

/// Whether the folder of `dir` holds no file named `name`.
fn absent(dir: &TempDir, name: &str) -> bool {
    !dir.file(name).exists()
}

#[test]
fn my_shapes_lists_by_name_and_favorites_and_a_click_opens_and_closes_a_stencil() {
    let dir = TempDir::new("my-shapes-list");
    for name in ["Zeta", "Alpha", "Favorites"] {
        stencil_file(&dir.file(&format!("{name}.diacraft-stencil")));
    }
    let mut w = window(dir.path());
    let before = engine_open(&mut w).len();
    open_my_shapes(&mut w);
    assert_eq!(named(&w, "shapes.myShapes."), ["Alpha", "Zeta", "Favorites"]);
    assert!(!drawn(&w, "shapes.myShapesOpen.Alpha"));

    hit(&mut w, "shapes.myShapes.Alpha");
    assert_eq!(engine_open(&mut w).len(), before + 1);
    assert!(drawn(&w, "shapes.stencil.Alpha"), "it has its title row");
    assert!(drawn(&w, "shapes.tile.Master.0"), "and is shown");
    assert!(drawn(&w, "shapes.myShapesOpen.Alpha"), "its row is ticked, and the menu stays open");

    hit(&mut w, "shapes.myShapes.Alpha");
    assert_eq!(engine_open(&mut w).len(), before, "the ticked row closes it");
    assert!(!drawn(&w, "shapes.myShapesOpen.Alpha") && !drawn(&w, "shapes.stencil.Alpha"));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_stencil_with_changes_is_asked_about_before_my_shapes_closes_it() {
    let dir = TempDir::new("my-shapes-changed");
    stencil_file(&dir.file("Alpha.diacraft-stencil"));
    let mut w = window(dir.path());
    let id = open_mine(&mut w, "Alpha.diacraft-stencil");
    run_command(&mut w, "stencil.edit", json!({"stencil": id, "on": true}));
    run_command(&mut w, "master.new", json!({"stencil": id}));
    open_my_shapes(&mut w);
    hit(&mut w, "shapes.myShapes.Alpha");
    assert!(w.state().prompt_open(), "a stencil with changes asks");
    w.get_by_label("Do you want to save changes to Alpha?");
    press_to_the_end(&mut w, "prompt.cancel");
    assert!(!w.state().prompt_open());
    assert!(engine_open(&mut w).contains(&id) && stencil_unsaved(&mut w, &id), "Cancel keeps it with its change");
}

#[test]
fn add_to_favorites_makes_the_file_and_it_opens_with_the_master() {
    let dir = TempDir::new("my-shapes-favorites");
    let other = TempDir::new("my-shapes-favorites-source");
    let mut w = window(dir.path());
    show_mine(&mut w, &other);
    let steps = undo_steps(&w);
    open_add_to(&mut w, "Box");
    assert_eq!(named(&w, "shapes.addTo."), ["Favorites"], "Favorites stands in the list before it is made");
    hit(&mut w, "shapes.addTo.Favorites");
    assert_eq!(masters_in(&dir.file("Favorites.diacraft-stencil")), ["Box"]);
    assert_eq!(w.state().notice(), Some("Box was added to Favorites."));
    assert_eq!(undo_steps(&w), steps, "the drawing has no step for it");

    add_to(&mut w, "Box", "Favorites");
    assert_eq!(masters_in(&dir.file("Favorites.diacraft-stencil")), ["Box", "Box.1"]);

    open_my_shapes(&mut w);
    assert_eq!(named(&w, "shapes.myShapes."), ["Favorites"]);
    hit(&mut w, "shapes.myShapes.Favorites");
    assert!(drawn(&w, "shapes.tile.Box") && drawn(&w, "shapes.tile.Box.1"), "{:?}", named(&w, "shapes.tile."));
}

#[test]
fn a_master_of_a_stencil_that_comes_with_the_program_is_copied() {
    let dir = TempDir::new("my-shapes-built-in");
    let mut w = window(dir.path());
    add_to(&mut w, "Rectangle", "Favorites");
    assert_eq!(masters_in(&dir.file("Favorites.diacraft-stencil")), ["Rectangle"]);
}

#[test]
fn two_masters_go_to_a_stencil_that_is_not_open_and_nothing_asks_at_the_close() {
    let dir = TempDir::new("my-shapes-closed-target");
    let other = TempDir::new("my-shapes-closed-target-source");
    let target = dir.file("Alpha.diacraft-stencil");
    stencil_file(&target);
    let mut w = window(dir.path());
    show_mine(&mut w, &other);
    let open = engine_open(&mut w);
    hit(&mut w, "shapes.tile.Box");
    ctrl_click(&mut w, "shapes.tile.Triangle");
    add_to(&mut w, "Box", "Alpha");
    assert_eq!(masters_in(&target), ["Master.0", "Box", "Triangle"]);
    assert_eq!(w.state().notice(), Some("2 masters were added to Alpha."));
    assert_eq!(engine_open(&mut w), open, "no stencil was opened for it");
    let sent = ask_to_close(&mut w);
    assert!(!sent.contains(&egui::ViewportCommand::CancelClose), "nothing is unsaved: {sent:?}");
    assert!(!w.state().prompt_open());
}

#[test]
fn a_tile_that_is_not_selected_is_the_only_one_added() {
    let dir = TempDir::new("my-shapes-pointer");
    let other = TempDir::new("my-shapes-pointer-source");
    let mut w = window(dir.path());
    show_mine(&mut w, &other);
    hit(&mut w, "shapes.tile.Box");
    add_to(&mut w, "Triangle", "Favorites");
    assert_eq!(masters_in(&dir.file("Favorites.diacraft-stencil")), ["Triangle"]);
}

#[test]
fn a_stencil_open_for_editing_takes_the_masters_unsaved() {
    let dir = TempDir::new("my-shapes-editing-target");
    let other = TempDir::new("my-shapes-editing-source");
    let target = dir.file("Alpha.diacraft-stencil");
    stencil_file(&target);
    let mut w = window(dir.path());
    let id = open_mine(&mut w, "Alpha.diacraft-stencil");
    run_command(&mut w, "stencil.edit", json!({"stencil": id, "on": true}));
    let before = std::fs::read(&target).unwrap();
    show_mine(&mut w, &other);
    add_to(&mut w, "Box", "Alpha");
    assert_eq!(std::fs::read(&target).unwrap(), before, "the file waits for Save");
    assert!(stencil_unsaved(&mut w, &id));
    assert!(drawn(&w, "shapes.mark.Alpha"), "the title has its mark");
    run_command(&mut w, "window.stencil", json!({"stencil": id}));
    assert!(drawn(&w, "shapes.tile.Box"), "{:?}", named(&w, "shapes.tile."));
}

#[test]
fn add_to_new_stencil_asks_for_a_name_and_keeps_the_card_on_a_refusal() {
    let dir = TempDir::new("my-shapes-new");
    let other = TempDir::new("my-shapes-new-source");
    let alpha = dir.file("Alpha.diacraft-stencil");
    stencil_file(&alpha);
    let before = std::fs::read(&alpha).unwrap();
    let mut w = window(dir.path());
    show_mine(&mut w, &other);

    open_add_to(&mut w, "Box");
    hit(&mut w, "shapes.addToNew");
    assert!(drawn(&w, "myshapes.name"), "the card asks for a name");
    press_to_the_end(&mut w, "myshapes.ok");
    assert_eq!(masters_in(&dir.file("Stencil1.diacraft-stencil")), ["Box"], "the name offered is Stencil1");
    assert!(!drawn(&w, "myshapes.name"));

    open_add_to(&mut w, "Box");
    hit(&mut w, "shapes.addToNew");
    for name in ["Alpha", "Garden/1"] {
        type_name(&mut w, name);
        press_to_the_end(&mut w, "myshapes.ok");
        assert!(drawn(&w, "myshapes.name") && drawn(&w, "myshapes.error"), "{name} is refused in the card");
    }
    assert_eq!(std::fs::read(&alpha).unwrap(), before);
    type_name(&mut w, "Garden");
    press_to_the_end(&mut w, "myshapes.ok");
    assert!(!drawn(&w, "myshapes.name"));
    assert_eq!(masters_in(&dir.file("Garden.diacraft-stencil")), ["Box"]);
    assert_eq!(w.state().notice(), Some("Box was added to Garden."));

    open_add_to(&mut w, "Box");
    hit(&mut w, "shapes.addToNew");
    press_to_the_end(&mut w, "myshapes.ok");
    assert_eq!(masters_in(&dir.file("Stencil2.diacraft-stencil")), ["Box"], "Stencil1 is taken, so Stencil2 is offered");
}

#[test]
fn escape_closes_the_card_and_nothing_is_written() {
    let dir = TempDir::new("my-shapes-new-escape");
    let other = TempDir::new("my-shapes-new-escape-source");
    let mut w = window(dir.path());
    show_mine(&mut w, &other);
    open_add_to(&mut w, "Box");
    hit(&mut w, "shapes.addToNew");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!drawn(&w, "myshapes.name"));
    assert!(absent(&dir, "Stencil1.diacraft-stencil"));
}

#[test]
fn an_empty_folder_has_one_greyed_row() {
    let dir = TempDir::new("my-shapes-empty");
    let mut w = window(dir.path());
    open_my_shapes(&mut w);
    assert!(!enabled(&w, "shapes.myShapesEmpty"));
    w.get_by_label("No stencils yet");
    assert!(named(&w, "shapes.myShapes.").is_empty());
}

#[test]
fn a_long_list_shows_256_rows_counts_the_rest_and_scrolls_inside_a_small_window() {
    let dir = TempDir::new("my-shapes-long");
    for n in 0..300 {
        std::fs::write(dir.file(&format!("f{n:03}.diacraft-stencil")), b"x").unwrap();
    }
    let size = [480.0, 400.0];
    let mut w = window_sized(dir.path(), size);
    open_my_shapes(&mut w);
    assert_eq!(named(&w, "shapes.myShapes.").len(), 256);
    w.get_by_label("44 more in the folder");
    assert!(!enabled(&w, "shapes.myShapesMore"));
    let list = rect_of(&w, "shapes.myShapesMenu");
    let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(size[0], size[1]));
    assert!(screen.contains_rect(list), "{list:?} is inside {screen:?}");
    assert!(!scroll_bars(&w, list.expand(12.0)).is_empty(), "the list scrolls");
}

#[test]
fn a_list_written_while_the_menu_is_open_is_read_again() {
    let dir = TempDir::new("my-shapes-written");
    stencil_file(&dir.file("Alpha.diacraft-stencil"));
    let mut w = window(dir.path());
    open_my_shapes(&mut w);
    assert_eq!(named(&w, "shapes.myShapes."), ["Alpha"]);
    run_command(&mut w, "master.add_to_my_shapes", json!({"stencil": "basic", "masters": ["rectangle"], "to": {"new": "Beta"}}));
    assert_eq!(named(&w, "shapes.myShapes."), ["Alpha", "Beta"]);
}

#[test]
fn the_accessibility_tree_has_every_row_with_its_name_and_its_tick() {
    let dir = TempDir::new("my-shapes-names");
    for name in ["Alpha", "Zeta"] {
        stencil_file(&dir.file(&format!("{name}.diacraft-stencil")));
    }
    let mut w = window(dir.path());
    open_my_shapes(&mut w);
    let toggled = |w: &Window, label: &str| w.get_by_label(label).accesskit_node().toggled();
    assert_eq!(toggled(&w, "Alpha"), Some(Toggled::False));
    assert_eq!(toggled(&w, "Zeta"), Some(Toggled::False));
    hit(&mut w, "shapes.myShapes.Zeta");
    // The open stencil's title row says its name too, as the button on view.
    let tick = w.get_by_role_and_label(Role::CheckBox, "Zeta").accesskit_node().toggled();
    assert_eq!(tick, Some(Toggled::True), "the row of the open stencil is a ticked check box");
}

/// Rests the pointer on the element `name` until its tip is up, and says whether a label holds `words`.
fn tip_says(w: &mut Window, name: &str, words: &str) -> bool {
    let at = rect_of(w, name).center();
    move_to(w, at);
    for _ in 0..90 {
        w.step();
    }
    w.query_all_by_label_contains(words).next().is_some()
}

#[test]
fn with_no_folder_both_rows_are_greyed_and_say_why() {
    let store: Arc<dyn MyShapesStore> = Arc::new(NoFolder);
    let mut w = edit_window_with(WIDE, |app| app.with_my_shapes_store(store));
    hit(&mut w, "shapes.more");
    assert!(!enabled(&w, "shapes.moreMenu.myShapes"));
    assert!(tip_says(&mut w, "shapes.moreMenu.myShapes", "cannot be reached"));
    close_menus(&mut w);
    right_click(&mut w, "shapes.tile.Rectangle");
    assert!(!enabled(&w, "shapes.tileMenu.addToMyShapes"));
    assert!(tip_says(&mut w, "shapes.tileMenu.addToMyShapes", "cannot be reached"));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of the two submenus, light and dark, at 480 and 1,600 points of width, written to the folder `MYSHAPES_SHOTS` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the My Shapes menus to MYSHAPES_SHOTS, for a person to look at"]
fn a_look_at_my_shapes_menus() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let shots = PathBuf::from(std::env::var_os("MYSHAPES_SHOTS").expect("MYSHAPES_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&shots).unwrap();
    let dir = TempDir::new("my-shapes-look");
    for name in ["Alpha", "Zeta", "Favorites"] {
        stencil_file(&dir.file(&format!("{name}.diacraft-stencil")));
    }
    for theme in ["light", "dark"] {
        for (tag, size) in [("narrow", [480.0_f32, 620.0]), ("wide", [1600.0, 900.0])] {
            let textures = Textures::default();
            let store: Arc<dyn MyShapesStore> = Arc::new(DesktopStore::new(dir.path().to_path_buf()));
            let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
                .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer())
                .with_my_shapes_store(store);
            let mut w = crate::support::fast_window_with(app, size, textures.clone());
            w.rest();
            run_command(&mut w, "window.theme", json!({"theme": theme}));
            open_mine(&mut w, "Alpha.diacraft-stencil");
            open_my_shapes(&mut w);
            save_png(&shots.join(format!("{theme}-{tag}-1-my-shapes.png")), paint(&w, &textures));
            close_menus(&mut w);
            open_add_to(&mut w, "Master.0");
            save_png(&shots.join(format!("{theme}-{tag}-2-add-to.png")), paint(&w, &textures));
            hit(&mut w, "shapes.addToNew");
            save_png(&shots.join(format!("{theme}-{tag}-3-new-stencil.png")), paint(&w, &textures));
            assert_eq!(w.state().ui_panics(), 0);
        }
    }
}
