//! **Connector tool uses the selected master**: with a connector master selected in the Shapes window, every connector the Connector tool draws is
//! of that master; with none, it draws the plain one.

use diacraft_engine::draw::{EndGlue, connector_info};
use egui::{Key, Modifiers, pos2};
use serde_json::json;

use crate::edit::text::editing::{drag_with, edit_window, key, shape_ids};
use crate::support::{Rest, Window, click, run_command};

const LEFT: (f64, f64) = (2.0, 4.0);
const RIGHT: (f64, f64) = (6.0, 4.0);

fn page_of(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

/// A drawing with the UML Class stencil on view and two classes side by side, Snap off.
fn classes() -> Window {
    let mut w = edit_window([1280.0, 1200.0]);
    run_command(&mut w, "stencil.open", json!({"id": "uml-class"}));
    assert!(w.state_mut().show_stencil("uml-class"), "the stencil is open");
    w.rest();
    run_command(&mut w, "snap.set", json!({"snap": false}));
    let page = page_of(&w);
    for (x, y) in [LEFT, RIGHT] {
        run_command(&mut w, "shape.drop", json!({"master": "uml-class.class", "page": page, "x": x, "y": y}));
    }
    w
}

/// Clicks the tile of the master named `name`.
#[track_caller]
fn select_tile(w: &mut Window, name: &str) {
    let tile = w.state().element(&format!("shapes.tile.{name}")).unwrap_or_else(|| panic!("no tile {name}")).rect.center();
    click(w, tile);
    w.rest();
}

fn choose_the_tool(w: &mut Window) {
    run_command(w, "tool.connector", json!({}));
}

/// Draws with the tool from `from` to `to`. → the one shape made.
#[track_caller]
fn drawn(w: &mut Window, from: (f64, f64), to: (f64, f64)) -> u32 {
    let before = shape_ids(w);
    drag_with(w, from, to, Modifiers::NONE);
    let made: Vec<u32> = shape_ids(w).into_iter().filter(|id| !before.contains(id)).collect();
    assert_eq!(made.len(), 1, "one connector: {made:?}");
    made[0]
}

/// The name of the master the shape `id` is an instance of; `None` for one of none, as the plain connector is.
fn master_of(w: &Window, id: u32) -> Option<String> {
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap();
    let master = page.shapes.iter().find(|shape| shape.id == id).unwrap().master?;
    doc.masters.iter().find(|held| held.id == master).and_then(|held| held.name.as_deref()).map(str::to_owned)
}

/// The classes of the drawing, in the order they were dropped.
fn class_ids(w: &Window) -> Vec<u32> {
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap();
    page.shapes.iter().map(|shape| shape.id).filter(|id| master_of(w, *id).as_deref() == Some("Class")).collect()
}

/// What each end of the connector `id` is glued to the whole of.
fn wholes(w: &Window, id: u32) -> Vec<u32> {
    let info = connector_info(w.state().session().document().unwrap(), page_of(w), id);
    let whole = |glue: Option<EndGlue>| if let Some(EndGlue::Whole { shape }) = glue { Some(shape) } else { None };
    [info.begin, info.end].into_iter().filter_map(whole).collect()
}

/// Whether each end of the connector `id` is glued.
fn glued(w: &Window, id: u32) -> (bool, bool) {
    let info = connector_info(w.state().session().document().unwrap(), page_of(w), id);
    (info.begin.is_some(), info.end.is_some())
}

#[track_caller]
fn assert_said(w: &Window, words: &str) {
    assert_eq!(w.state().notice(), Some(words));
}

#[test]
fn every_drag_draws_the_connector_master_selected() {
    let mut w = classes();
    select_tile(&mut w, "Association");
    choose_the_tool(&mut w);
    assert_said(&w, "Drawing with Association.");
    for _ in 0..2 {
        let line = drawn(&mut w, LEFT, RIGHT);
        assert_eq!(master_of(&w, line).as_deref(), Some("Association"));
        assert_eq!(glued(&w, line), (true, true));
        assert_eq!(wholes(&w, line), class_ids(&w), "let go on a row, each end is on its class");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn another_master_selected_with_the_tool_on_is_said_and_drawn() {
    let mut w = classes();
    select_tile(&mut w, "Association");
    choose_the_tool(&mut w);
    select_tile(&mut w, "Directed Association");
    assert_said(&w, "Drawing with Directed Association.");
    let line = drawn(&mut w, LEFT, RIGHT);
    assert_eq!(master_of(&w, line).as_deref(), Some("Directed Association"));
}

#[test]
fn a_drag_let_go_on_empty_paper_leaves_that_end_free() {
    let mut w = classes();
    select_tile(&mut w, "Association");
    choose_the_tool(&mut w);
    let line = drawn(&mut w, LEFT, (4.0, 2.0));
    assert_eq!(master_of(&w, line).as_deref(), Some("Association"));
    assert_eq!(glued(&w, line), (true, false));
}

#[test]
fn a_shape_master_selected_draws_the_plain_connector() {
    let mut w = classes();
    select_tile(&mut w, "Class");
    choose_the_tool(&mut w);
    let line = drawn(&mut w, LEFT, RIGHT);
    assert_eq!(master_of(&w, line), None);
}

#[test]
fn a_master_of_a_stencil_that_is_not_on_view_has_no_say() {
    let mut w = classes();
    run_command(&mut w, "stencil.open", json!({"id": "basic"}));
    assert!(w.state_mut().show_stencil("uml-class"), "the stencil is open");
    w.rest();
    select_tile(&mut w, "Association");
    assert!(w.state_mut().show_stencil("basic"), "the stencil is open");
    w.rest();
    choose_the_tool(&mut w);
    let line = drawn(&mut w, LEFT, RIGHT);
    assert_eq!(master_of(&w, line), None);
}

#[test]
fn escape_ends_the_master_drawn() {
    let mut w = classes();
    select_tile(&mut w, "Association");
    choose_the_tool(&mut w);
    // The drag gives the drawing the keyboard, so the Escape is the drawing's and not the Shapes window's.
    drawn(&mut w, LEFT, RIGHT);
    key(&mut w, Key::Escape, Modifiers::NONE);
    choose_the_tool(&mut w);
    let line = drawn(&mut w, LEFT, RIGHT);
    assert_eq!(master_of(&w, line), None);
}

#[test]
fn a_press_on_an_empty_place_of_the_gallery_ends_the_master_drawn() {
    let mut w = classes();
    select_tile(&mut w, "Association");
    let gallery = w.state().element("shapes.gallery").expect("the gallery").rect;
    // The margin left of the tiles.
    click(&mut w, pos2(gallery.left() + 2.0, gallery.center().y));
    w.rest();
    choose_the_tool(&mut w);
    let line = drawn(&mut w, LEFT, RIGHT);
    assert_eq!(master_of(&w, line), None);
}
