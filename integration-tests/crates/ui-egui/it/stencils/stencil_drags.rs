//! Shapes and masters dragged onto a stencil of the Shapes window, and within one (-3 and -6).

use std::path::PathBuf;
use std::time::Duration;

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{CursorIcon, Key, Modifiers, Pos2, Rect, pos2, vec2};
use serde_json::{Value, json};

use crate::edit::text::editing::{at, edit_window, frame_of, hold, key_without_waiting, shape_ids};
use crate::files::stencil_close::new_master;
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, button, drag, elements_named, fast_window_with, move_to, run_command};

const WIDE: [f32; 2] = [1280.0, 900.0];
/// Where the Rectangle of [`editing_window`] stands on the page, in inches.
const SHAPE: (f64, f64) = (5.0, 4.0);

/// A window on a landscape drawing with a Rectangle (shape 1) at [`SHAPE`], and Stencil1 on view, new and open for editing, with `masters` empty masters in it. → the window and the
/// stencil's id.
fn editing_window(masters: usize) -> (Window, String) {
    let mut w = edit_window(WIDE);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": SHAPE.0, "y": SHAPE.1}));
    let id = new_stencil(&mut w, masters);
    (w, id)
}

/// A new stencil on view, open for editing, with `masters` empty masters. → its id.
fn new_stencil(w: &mut Window, masters: usize) -> String {
    run_command(w, "stencil.new", json!({}));
    w.rest();
    let id = w.state_mut().current_stencil().expect("a stencil on view");
    for _ in 0..masters {
        new_master(w, Some(&id));
    }
    id
}

fn show(w: &mut Window, stencil: &str) {
    run_command(w, "window.stencil", json!({"stencil": stencil}));
    w.rest();
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn tile(w: &Window, name: &str) -> Rect {
    rect_of(w, &format!("shapes.tile.{name}"))
}

/// Drags the divider under the stencil titles down, so that every title row is in view.
fn tall_titles(w: &mut Window) {
    let divider = rect_of(w, "shapes.divider").center();
    drag(w, divider, vec2(0.0, 250.0));
    w.rest();
}

/// The names of the tiles on view, in reading order.
fn tile_names(w: &Window) -> Vec<String> {
    let mut tiles = elements_named(w, "shapes.tile.");
    tiles.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y).then(a.1.min.x.total_cmp(&b.1.min.x)));
    tiles.into_iter().map(|(n, ..)| n.trim_start_matches("shapes.tile.").to_owned()).collect()
}

/// A point in the left half of the tile of `name`: a drop there goes before it.
fn before(w: &Window, name: &str) -> Pos2 {
    let r = tile(w, name);
    pos2(r.left() + r.width() * 0.2, r.center().y)
}

/// The pointer goes down at `from` and on to `to`, and stays down.
fn press_and_move(w: &mut Window, from: Pos2, to: Pos2) {
    for _ in 0..3 {
        move_to(w, from);
    }
    button(w, from, true);
    for step in 1..=5 {
        move_to(w, from + (to - from) * (step as f32 / 5.0));
    }
}

/// The button comes up at `to`, and the window settles.
fn let_go(w: &mut Window, to: Pos2) {
    button(w, to, false);
    w.rest();
}

/// Drags the shape at the page point `from` to the screen point `to`, with `modifiers` held from the press to the release.
fn drag_shape(w: &mut Window, from: (f64, f64), to: Pos2, modifiers: Modifiers) {
    let from = at(w, from.0, from.1);
    for _ in 0..3 {
        move_to(w, from);
    }
    hold(w, modifiers);
    button(w, from, true);
    for step in 1..=5 {
        move_to(w, from + (to - from) * (step as f32 / 5.0));
    }
    button(w, to, false);
    hold(w, Modifiers::NONE);
    w.rest();
}

fn cursor(w: &Window) -> CursorIcon {
    w.output().platform_output.cursor_icon
}

fn notice(w: &Window) -> String {
    w.state().notice().unwrap_or_default().to_owned()
}

fn undo_label(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

fn undo_len(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn last_command(w: &Window) -> (String, Value) {
    w.state().session().journal().last().cloned().expect("a command ran")
}

fn selection(w: &Window) -> Value {
    w.state().window_state()["shapesSelection"].clone()
}

/// The names of the Quick Shapes of the stencil `id`, in order.
fn quick_names(w: &mut Window, id: &str) -> Vec<String> {
    let v = w.state_mut().execute("stencil.quick", &json!({ "stencil": id })).unwrap();
    v["stencils"][0]["masters"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap().to_owned()).collect()
}

// ---- shapes of the page -------------------------------------------------------------------------------------------------------------------------

/// A Rectangle dragged from the page between the first and second tile of Stencil1 stands second, named after its master, and the page holds it no more. One Undo gives both back.
#[test]
fn a_shape_dragged_between_two_tiles_becomes_the_master_there_and_leaves_the_page() {
    let (mut w, stencil) = editing_window(2);
    let frame = frame_of(&w, 1);
    let between = before(&w, "Master.1");
    drag_shape(&mut w, SHAPE, between, Modifiers::NONE);
    assert_eq!(tile_names(&w), ["Master.0", "Rectangle", "Master.1"], "{}", notice(&w));
    assert!(shape_ids(&w).is_empty(), "the shape left the page");
    assert_eq!(undo_label(&w).as_deref(), Some("Drop On Stencil"));
    let params = json!({"stencil": stencil, "page": 1, "shapes": [1], "at": 1, "take": true});
    assert_eq!(last_command(&w), ("master.from_shapes".to_owned(), params));
    assert_eq!(selection(&w), json!(["3"]), "what landed is selected");
    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    assert_eq!(shape_ids(&w), [1]);
    assert_eq!(frame_of(&w, 1), frame);
    assert_eq!(tile_names(&w), ["Master.0", "Master.1"]);
}

#[test]
fn with_ctrl_held_the_shape_is_copied_into_the_stencil_and_stays_on_the_page() {
    let (mut w, _) = editing_window(1);
    let to = before(&w, "Master.0");
    drag_shape(&mut w, SHAPE, to, Modifiers::COMMAND);
    assert_eq!(tile_names(&w), ["Rectangle", "Master.0"], "{}", notice(&w));
    assert_eq!(shape_ids(&w), [1]);
    assert_eq!(last_command(&w).1["take"], json!(false));
}

#[test]
fn escape_over_the_gallery_leaves_the_shape_where_it_was() {
    let (mut w, _) = editing_window(1);
    let (frame, steps) = (frame_of(&w, 1), undo_len(&w));
    let to = before(&w, "Master.0");
    let from = at(&w, SHAPE.0, SHAPE.1);
    press_and_move(&mut w, from, to);
    assert!(w.state().element("shapes.dropBar").is_some(), "the bar shows the place");
    key_without_waiting(&mut w, Key::Escape, Modifiers::NONE);
    w.step();
    let_go(&mut w, to);
    assert_eq!((frame_of(&w, 1), undo_len(&w)), (frame, steps));
    assert_eq!(tile_names(&w), ["Master.0"]);
    assert!(w.state().element("shapes.dropBar").is_none());
}

#[test]
fn a_shape_locked_against_deletion_is_refused_in_the_engines_words_and_nothing_changes() {
    let (mut w, _) = editing_window(1);
    run_command(&mut w, "shape.protect", json!({"ids": [1], "locks": {"delete": true}}));
    let (frame, steps) = (frame_of(&w, 1), undo_len(&w));
    let to = before(&w, "Master.0");
    drag_shape(&mut w, SHAPE, to, Modifiers::NONE);
    assert_eq!((frame_of(&w, 1), undo_len(&w), shape_ids(&w)), (frame, steps, vec![1]));
    assert_eq!(tile_names(&w), ["Master.0"]);
    assert!(notice(&w).contains("Protection dialog"), "{}", notice(&w));
}

#[test]
fn a_shape_over_a_stencil_that_is_not_open_for_editing_shows_the_no_drop_pointer_and_stays() {
    let mut w = edit_window(WIDE);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": SHAPE.0, "y": SHAPE.1}));
    let (frame, steps) = (frame_of(&w, 1), undo_len(&w));
    let from = at(&w, SHAPE.0, SHAPE.1);
    let to = tile(&w, "Square").center();
    press_and_move(&mut w, from, to);
    assert_eq!(cursor(&w), CursorIcon::NoDrop);
    assert!(w.state().element("shapes.dropBar").is_none());
    let_go(&mut w, to);
    assert_eq!((frame_of(&w, 1), undo_len(&w)), (frame, steps));
    assert!(notice(&w).contains("Basic Shapes comes with DiaCraft and cannot be changed"), "{}", notice(&w));
}

/// A search word in the box orders the tiles: the drop goes to the end.
#[test]
fn with_a_word_in_the_box_a_shape_goes_to_the_end() {
    let (mut w, _) = editing_window(2);
    run_command(&mut w, "window.shapeFilter", json!({"query": "Master"}));
    w.rest();
    let to = before(&w, "Master.0");
    drag_shape(&mut w, SHAPE, to, Modifiers::NONE);
    run_command(&mut w, "window.shapeFilter", json!({"query": ""}));
    w.rest();
    assert_eq!(tile_names(&w), ["Master.0", "Master.1", "Rectangle"], "{}", notice(&w));
}

/// The Shapes window floating over the page: a shape let go on a tile goes to the stencil and not to the page under it.
#[test]
fn a_shape_let_go_on_a_floating_shapes_window_goes_to_the_stencil() {
    let (mut w, _) = editing_window(1);
    run_command(&mut w, "shape.move", json!({"ids": [1], "dx": 3.0, "dy": 0.0}));
    run_command(&mut w, "window.paneFloat", json!({"pane": "shapes", "floating": true}));
    w.rest();
    let to = before(&w, "Master.0");
    drag_shape(&mut w, (SHAPE.0 + 3.0, SHAPE.1), to, Modifiers::NONE);
    assert_eq!(tile_names(&w), ["Rectangle", "Master.0"], "{}", notice(&w));
    assert!(shape_ids(&w).is_empty());
}

/// A drag that rests within 24 points of the bottom of the tiles scrolls them.
#[test]
fn a_drag_held_near_the_bottom_of_the_tiles_scrolls_them() {
    let (mut w, _) = editing_window(40);
    let gallery = rect_of(&w, "shapes.gallery");
    let first = tile(&w, "Master.0").top();
    let from = at(&w, SHAPE.0, SHAPE.1);
    let near_the_bottom = pos2(gallery.center().x, gallery.bottom() - 8.0);
    press_and_move(&mut w, from, near_the_bottom);
    for _ in 0..10 {
        w.step();
    }
    assert!(tile(&w, "Master.0").top() < first - 20.0, "{} {first}", tile(&w, "Master.0").top());
    key_without_waiting(&mut w, Key::Escape, Modifiers::NONE);
    let_go(&mut w, near_the_bottom);
}

// ---- tiles ----------------------------------------------------------------------------------------------------------------------------------

/// A Basic Shapes tile rested on Stencil1's title opens it, and let go among its tiles the copy stands at that place.
#[test]
fn a_tile_rested_on_a_title_opens_the_stencil_and_is_copied_where_it_is_let_go() {
    let (mut w, stencil) = editing_window(2);
    tall_titles(&mut w);
    show(&mut w, "basic");
    let from = tile(&w, "Rectangle").center();
    let title = rect_of(&w, "shapes.stencil.Stencil1").center();
    press_and_move(&mut w, from, title);
    assert_eq!(w.state_mut().current_stencil().as_deref(), Some("basic"), "not before its rest");
    w.advance(Duration::from_millis(700));
    w.step();
    w.step();
    assert_eq!(w.state_mut().current_stencil(), Some(stencil.clone()), "{}", notice(&w));
    let to = before(&w, "Master.1");
    move_to(&mut w, to);
    assert_eq!(cursor(&w), CursorIcon::Copy);
    let_go(&mut w, to);
    assert_eq!(tile_names(&w), ["Master.0", "Rectangle", "Master.1"], "{}", notice(&w));
    let params = json!({"from": "basic", "masters": ["rectangle"], "stencil": stencil, "at": 1});
    assert_eq!(last_command(&w), ("master.copy_to".to_owned(), params));
    assert!(w.state().session().document().unwrap().pages.get(0).unwrap().shapes.len() == 1, "nothing was dropped on the page");
}

#[test]
fn a_tile_let_go_on_a_title_is_copied_to_the_end_and_again_with_a_number() {
    let (mut w, stencil) = editing_window(2);
    tall_titles(&mut w);
    for _ in 0..2 {
        show(&mut w, "basic");
        let from = tile(&w, "Rectangle").center();
        let title = rect_of(&w, "shapes.stencil.Stencil1").center();
        press_and_move(&mut w, from, title);
        let_go(&mut w, title);
    }
    show(&mut w, &stencil);
    let names = tile_names(&w);
    assert_eq!(&names[..3], ["Master.0", "Master.1", "Rectangle"], "{}", notice(&w));
    assert!(names.len() == 4 && names[3].starts_with("Rectangle."), "{names:?}");
}

#[test]
fn a_tile_over_the_title_of_a_stencil_that_is_not_open_for_editing_shows_the_no_drop_pointer_and_says_why() {
    let (mut w, _) = editing_window(1);
    tall_titles(&mut w);
    let from = tile(&w, "Master.0").center();
    let basic = rect_of(&w, "shapes.stencil.Basic Shapes").center();
    press_and_move(&mut w, from, basic);
    assert_eq!(cursor(&w), CursorIcon::NoDrop);
    let steps = undo_len(&w);
    let_go(&mut w, basic);
    assert_eq!(undo_len(&w), steps);
    assert!(notice(&w).contains("Basic Shapes comes with DiaCraft and cannot be changed"), "{}", notice(&w));
}

/// The second of two selected tiles dragged to the front stands first, alone, and is the only one selected; dragged onto its own place it is no step.
#[test]
fn a_tile_dragged_within_an_editable_stencil_moves_there_and_is_alone_selected() {
    let (mut w, stencil) = editing_window(6);
    // A new stencil starts with no Quick Shapes, so every tile stands below the divider.
    let four = tile(&w, "Master.4").center();
    crate::support::click(&mut w, four);
    hold(&mut w, Modifiers::COMMAND);
    let five = tile(&w, "Master.5").center();
    crate::support::click(&mut w, five);
    hold(&mut w, Modifiers::NONE);
    w.rest();
    let to = before(&w, "Master.4");
    drag(&mut w, five, to - five);
    w.rest();
    assert_eq!(tile_names(&w), ["Master.0", "Master.1", "Master.2", "Master.3", "Master.5", "Master.4"], "{}", notice(&w));
    assert_eq!(selection(&w), json!(["6"]));
    assert_eq!(last_command(&w), ("master.move".to_owned(), json!({"stencil": stencil, "masters": ["6"], "to": 4})));
    assert_eq!(undo_label(&w).as_deref(), Some("Move Master"));
    let steps = undo_len(&w);
    let five = tile(&w, "Master.5").center();
    let own = before(&w, "Master.5");
    drag(&mut w, five, own - five);
    w.rest();
    assert_eq!(undo_len(&w), steps, "no step for a move that changes nothing");
}

#[test]
fn above_the_divider_a_tile_of_an_editable_stencil_becomes_a_quick_shape() {
    let (mut w, stencil) = editing_window(6);
    let from = tile(&w, "Master.5").center();
    // A new stencil starts with no Quick Shapes: its hint is what stands above the divider.
    let onto = rect_of(&w, "shapes.quickHint").center();
    drag(&mut w, from, onto - from);
    w.rest();
    assert_eq!(quick_names(&mut w, &stencil), ["Master.5"], "{}", notice(&w));
    assert_eq!(last_command(&w).0, "stencil.add_quick");
}

// ---- a look at it ------------------------------------------------------------------------------------------------------------------------------

/// Pictures of a drag over an editable stencil, with its bar, and over a read-only one, in light and dark, for a person to read (`STENCIL_DROP_FRAMES`).
#[test]
fn a_drag_over_a_stencil_is_drawn_in_light_and_dark() {
    for theme in ["light", "dark"] {
        for editable in [true, false] {
            let textures = Textures::default();
            let session = diacraft_testkit::fixtures::landscape_session();
            let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
            let mut w = fast_window_with(app, WIDE, textures.clone());
            w.rest();
            run_command(&mut w, "window.theme", json!({"theme": theme}));
            run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": SHAPE.0, "y": SHAPE.1}));
            if editable {
                new_stencil(&mut w, 3);
            }
            let to = if editable { before(&w, "Master.1") } else { tile(&w, "Square").center() };
            let from = at(&w, SHAPE.0, SHAPE.1);
            press_and_move(&mut w, from, to);
            w.step();
            assert_eq!(w.state().element("shapes.dropBar").is_some(), editable);
            if let Some(dir) = std::env::var_os("STENCIL_DROP_FRAMES") {
                let name = format!("{theme}-{}.png", if editable { "editable" } else { "read-only" });
                save_png(&PathBuf::from(dir).join(name), paint(&w, &textures));
            }
            let_go(&mut w, from + vec2(1.0, 0.0));
        }
    }
}
