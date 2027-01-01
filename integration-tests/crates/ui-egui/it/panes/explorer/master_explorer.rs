//! The Master Explorer: the shapes of the master in front as a tree. Rows are pressed and keys typed as a person's would
//! be, and what is checked is the selection, the drawing and the rows the pane drew.

use std::sync::Arc;

use diacraft_doc::Shape;
use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::accesskit::{Role, Toggled};
use egui::{Event, Key, Modifiers, PointerButton, Rect, pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::drawings::master_window::edit;
use crate::edit::text::editing::{edit_window_on, key};
use crate::support::{Rest, Window, click, drawing_window, elements_named, move_to, press, run_command};

const SIZE: [f32; 2] = [1280.0, 900.0];

/// What the pane, its check box and a program are told with the drawing in front.
const WAITS: &str = "Open a master in its window first.";

/// A new, empty master of the drawing, called Pipe. → its `ID`.
fn empty_master(w: &mut Window) -> u32 {
    let made = w.state_mut().execute("master.new", &json!({})).unwrap();
    let id = u32::try_from(made["id"].as_u64().expect("the id of the master")).unwrap();
    run_command(w, "master.properties", json!({"master": id, "name": "Pipe"}));
    id
}

/// A drawing whose master Pipe is in a window of its own, in front. → the window and the master's `ID`.
fn in_a_master() -> (Window, u32) {
    let mut w = drawing_window(SIZE);
    let master = empty_master(&mut w);
    edit(&mut w, master);
    (w, master)
}

/// Draws a rectangle on the master's page, `x` inches from the left. → its `ID`.
fn draw(w: &mut Window, x: f64) -> u64 {
    let made = w.state_mut().execute("shape.draw", &json!({"page": 1, "tool": "rectangle", "points": [[x, 0.1], [x + 0.3, 0.4]]})).unwrap();
    w.rest();
    made["id"].as_u64().expect("the id of the shape")
}

/// Groups `ids` on the master's page. → the group's `ID`.
fn group(w: &mut Window, ids: &[u64]) -> u64 {
    let made = w.state_mut().execute("shape.group", &json!({"page": 1, "ids": ids})).unwrap();
    w.rest();
    made["id"].as_u64().expect("the id of the group")
}

fn open_pane(w: &mut Window) {
    run_command(w, "window.pane", json!({"pane": "master_explorer", "shown": true}));
}

fn is_open(w: &Window) -> bool {
    w.state().element("pane.master_explorer").is_some()
}

fn part(id: u64) -> String {
    format!("masterexplorer.part.{id}")
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn: {:?}", elements_named(w, "masterexplorer."))).rect
}

/// The names of the rows of the parts, from the top.
fn part_rows(w: &Window) -> Vec<u64> {
    let mut rows = elements_named(w, "masterexplorer.part.");
    rows.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
    rows.iter().filter_map(|(name, ..)| name.rsplit('.').next()?.parse().ok()).collect()
}

/// A click near the right end of a row, clear of its arrow and words.
fn pick(w: &mut Window, name: &str) {
    let r = rect_of(w, name);
    click(w, pos2(r.right() - 12.0, r.center().y));
    w.rest();
}

fn selection(w: &Window) -> Vec<u32> {
    w.state().selection().to_vec()
}

fn state(w: &Window) -> Value {
    w.state().window_state()
}

fn narrow(ids: &[u64]) -> Vec<u32> {
    ids.iter().map(|id| u32::try_from(*id).unwrap()).collect()
}

/// Whether the row called `words` is marked, as a screen reader hears it.
fn marked(w: &Window, words: &str) -> bool {
    w.get_by_label(words).accesskit_node().toggled() == Some(Toggled::True)
}

/// The row that has the keyboard.
fn focused(w: &Window) -> Option<String> {
    let id = w.ctx.memory(|m| m.focused())?;
    let rect = w.ctx.read_response(id)?.rect;
    let row = w.state().elements().iter().find(|e| e.name.starts_with("masterexplorer.") && e.rect == rect);
    row.map(|e| e.name.clone())
}

fn press_key(w: &mut Window, k: Key) {
    key(w, k, Modifiers::NONE);
    w.step();
    w.step();
    w.rest();
}

fn right_click(w: &mut Window, name: &str) {
    let r = rect_of(w, name);
    let at = pos2(r.right() - 12.0, r.center().y);
    move_to(w, at);
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos: at, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

fn developer_box_enabled(w: &Window) -> bool {
    w.state().element("ribbon.Developer.MasterExplorer").expect("the Developer tab has the check box").enabled
}

#[test]
fn the_developer_box_waits_for_a_masters_window_and_opens_the_pane_in_it() {
    let mut w = drawing_window(SIZE);
    let master = empty_master(&mut w);
    run_command(&mut w, "window.developer", json!({"on": true}));
    run_command(&mut w, "window.tab", json!({"tab": "Developer"}));
    assert!(!developer_box_enabled(&w), "greyed with the drawing in front");
    let at = rect_of(&w, "ribbon.Developer.MasterExplorer").center();
    move_to(&mut w, at);
    for _ in 0..90 {
        w.step();
    }
    assert!(w.query_all_by_label_contains(WAITS).next().is_some(), "its tip says why");
    edit(&mut w, master);
    run_command(&mut w, "window.tab", json!({"tab": "Developer"}));
    assert!(developer_box_enabled(&w));
    press(&mut w, "ribbon.Developer.MasterExplorer");
    w.rest();
    assert!(is_open(&w), "ticked, the pane shows");
    press(&mut w, "ribbon.Developer.MasterExplorer");
    w.rest();
    assert!(!is_open(&w), "and it is taken away again");
}

#[test]
fn the_pane_lists_the_masters_name_its_shapes_and_a_groups_members() {
    let (mut w, _) = in_a_master();
    let a = draw(&mut w, 0.1);
    let b = draw(&mut w, 0.6);
    let group = group(&mut w, &[a, b]);
    open_pane(&mut w);
    assert!(drawn(&w, "masterexplorer.root"));
    // The master's page tab has its name too.
    w.get_by_role_and_label(Role::ListItem, "Pipe");
    assert_eq!(part_rows(&w), [group, a, b], "the group, open, and its two members");
    assert!(rect_of(&w, "masterexplorer.root").top() < rect_of(&w, &part(group)).top());
    w.get_by_role_and_label(Role::ListItem, &format!("Sheet.{a}"));
    hit_toggle(&mut w, group);
    assert_eq!(part_rows(&w), [group], "folded");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Presses the arrow of the group `id`.
fn hit_toggle(w: &mut Window, id: u64) {
    press(w, &format!("masterexplorer.toggle.{id}"));
    w.rest();
}

#[test]
fn a_click_on_a_member_selects_it_inside_its_group() {
    let (mut w, _) = in_a_master();
    let a = draw(&mut w, 0.1);
    let b = draw(&mut w, 0.6);
    group(&mut w, &[a, b]);
    open_pane(&mut w);
    pick(&mut w, &part(a));
    assert_eq!(selection(&w), narrow(&[a]), "{:?}", w.state().notice());
    pick(&mut w, &part(b));
    assert_eq!(selection(&w), narrow(&[b]), "a click selects one");
}

#[test]
fn a_shape_drawn_in_the_window_appears_and_undo_takes_it_away() {
    let (mut w, _) = in_a_master();
    open_pane(&mut w);
    assert!(part_rows(&w).is_empty());
    let a = draw(&mut w, 0.1);
    assert_eq!(part_rows(&w), [a]);
    run_command(&mut w, "edit.undo", json!({}));
    assert!(part_rows(&w).is_empty());
    assert!(drawn(&w, "masterexplorer.root"));
}

#[test]
fn the_pane_goes_with_the_drawing_in_front_and_comes_back_with_the_master() {
    let (mut w, _) = in_a_master();
    open_pane(&mut w);
    run_command(&mut w, "document.activate", json!({"document": "drawing"}));
    assert!(!is_open(&w), "gone with the drawing in front");
    run_command(&mut w, "document.activate", json!({"document": "master:1"}));
    assert!(is_open(&w), "and back with the master");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_pane_the_person_closed_stays_closed() {
    let (mut w, _) = in_a_master();
    open_pane(&mut w);
    press(&mut w, "pane.master_explorer.close");
    w.rest();
    run_command(&mut w, "document.activate", json!({"document": "drawing"}));
    run_command(&mut w, "document.activate", json!({"document": "master:1"}));
    assert!(!is_open(&w));
}

#[test]
fn a_selection_on_the_page_marks_its_row_and_opens_the_groups_above_it() {
    let (mut w, _) = in_a_master();
    let a = draw(&mut w, 0.1);
    let b = draw(&mut w, 0.6);
    let group = group(&mut w, &[a, b]);
    open_pane(&mut w);
    hit_toggle(&mut w, group);
    assert!(!drawn(&w, &part(a)));
    run_command(&mut w, "edit.select", json!({"ids": [a]}));
    assert!(drawn(&w, &part(a)), "the group opened");
    assert!(marked(&w, &format!("Sheet.{a}")) && !marked(&w, &format!("Sheet.{b}")));
}

#[test]
fn six_thousand_shapes_list_5000_rows_and_say_the_rest() {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let master = u32::try_from(session.execute("master.new", &json!({})).unwrap()["id"].as_u64().unwrap()).unwrap();
    session
        .edit("test: six thousand shapes in a master", |doc| {
            if let Some(held) = doc.masters.get_mut(0) {
                let held = Arc::make_mut(held);
                for id in 1..=6_000u32 {
                    held.shapes.push(Arc::new(Shape::new(id)));
                }
            }
            Ok(())
        })
        .unwrap();
    let mut w = edit_window_on(session, SIZE);
    edit(&mut w, master);
    open_pane(&mut w);
    let in_view = part_rows(&w).len();
    assert!((1..80).contains(&in_view), "only the rows in view are laid out: {in_view}");
    pick(&mut w, &part(1));
    press_key(&mut w, Key::End);
    assert!(drawn(&w, "masterexplorer.more"), "{:?}", focused(&w));
    w.get_by_label("More parts than 5,000: the rest are not listed.");
    assert!(drawn(&w, &part(5_000)) && !drawn(&w, &part(5_001)));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_program_that_deletes_the_shape_whose_menu_is_open_closes_the_menu() {
    let (mut w, _) = in_a_master();
    let a = draw(&mut w, 0.1);
    open_pane(&mut w);
    right_click(&mut w, &part(a));
    assert!(drawn(&w, "masterexplorer.menu.sheet"));
    run_command(&mut w, "shape.delete", json!({"ids": [a], "page": 1}));
    assert!(!drawn(&w, "masterexplorer.menu.sheet") && !drawn(&w, &part(a)));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_rows_menu_opens_the_shapesheet_of_the_shape() {
    let (mut w, _) = in_a_master();
    let a = draw(&mut w, 0.1);
    open_pane(&mut w);
    right_click(&mut w, &part(a));
    press(&mut w, "masterexplorer.menu.sheet");
    w.rest();
    assert_eq!(state(&w)["sheet"]["tabs"][0]["sheet"], json!({"kind": "shape", "page": 1, "id": a}), "{}", state(&w)["sheet"]);
}

#[test]
fn enter_opens_the_shapes_text_and_delete_and_f2_do_nothing_in_the_pane() {
    let (mut w, _) = in_a_master();
    let a = draw(&mut w, 0.1);
    open_pane(&mut w);
    pick(&mut w, &part(a));
    press_key(&mut w, Key::Delete);
    press_key(&mut w, Key::F2);
    assert_eq!(part_rows(&w), [a], "nothing was deleted");
    assert_eq!(state(&w)["editingText"], json!(false));
    press_key(&mut w, Key::Enter);
    assert_eq!(state(&w)["editingText"], json!(true), "{}", state(&w));
}

#[test]
fn the_arrows_home_and_end_move_the_keyboard_between_the_rows() {
    let (mut w, _) = in_a_master();
    let a = draw(&mut w, 0.1);
    let b = draw(&mut w, 0.6);
    let grouped = group(&mut w, &[a, b]);
    open_pane(&mut w);
    pick(&mut w, &part(grouped));
    press_key(&mut w, Key::End);
    assert_eq!(focused(&w), Some(part(b)));
    press_key(&mut w, Key::Home);
    assert_eq!(focused(&w).as_deref(), Some("masterexplorer.root"));
    press_key(&mut w, Key::ArrowDown);
    assert_eq!(focused(&w), Some(part(grouped)));
    press_key(&mut w, Key::ArrowLeft);
    assert_eq!(part_rows(&w), [grouped], "Left folds the group");
    press_key(&mut w, Key::ArrowRight);
    assert_eq!(part_rows(&w), [grouped, a, b], "Right opens it");
    press_key(&mut w, Key::ArrowDown);
    assert_eq!(focused(&w), Some(part(a)));
    press_key(&mut w, Key::ArrowUp);
    assert_eq!(focused(&w), Some(part(grouped)));
}

#[test]
fn with_the_drawing_in_front_every_way_to_open_the_pane_is_refused_in_words() {
    let mut w = drawing_window(SIZE);
    empty_master(&mut w);
    for (command, params) in [
        ("window.pane", json!({"pane": "master_explorer", "shown": true})),
        ("window.paneFloat", json!({"pane": "master_explorer", "floating": true})),
        ("window.paneDock", json!({"pane": "master_explorer"})),
    ] {
        let refused = w.state_mut().execute(command, &params).expect_err(command).to_string();
        assert!(refused.contains(WAITS), "{command}: {refused}");
    }
    w.rest();
    assert!(!is_open(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of the pane docked and floating, light and dark, at 480 and 1,600 points of width, written to the folder `MASTEREXPLORER_SHOTS` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Master Explorer to MASTEREXPLORER_SHOTS, for a person to look at"]
fn a_look_at_the_master_explorer() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let shots = std::path::PathBuf::from(std::env::var_os("MASTEREXPLORER_SHOTS").expect("MASTEREXPLORER_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&shots).unwrap();
    for theme in ["light", "dark"] {
        for (tag, size) in [("narrow", [480.0_f32, 620.0]), ("wide", [1600.0, 900.0])] {
            let textures = Textures::default();
            let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
            let mut w = crate::support::fast_window_with(app, size, textures.clone());
            w.rest();
            run_command(&mut w, "window.theme", json!({"theme": theme}));
            let master = empty_master(&mut w);
            edit(&mut w, master);
            let a = draw(&mut w, 0.1);
            let b = draw(&mut w, 0.6);
            let third = draw(&mut w, 1.1);
            group(&mut w, &[a, b]);
            run_command(&mut w, "shape.rename", json!({"id": third, "page": 1, "name": "Flange"}));
            run_command(&mut w, "edit.select", json!({"ids": [third]}));
            open_pane(&mut w);
            save_png(&shots.join(format!("{theme}-{tag}-1-docked.png")), paint(&w, &textures));
            run_command(&mut w, "window.paneFloat", json!({"pane": "master_explorer", "floating": true}));
            save_png(&shots.join(format!("{theme}-{tag}-2-floating.png")), paint(&w, &textures));
            assert_eq!(w.state().ui_panics(), 0);
        }
    }
}
