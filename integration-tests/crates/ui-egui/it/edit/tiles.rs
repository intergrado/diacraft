//! The integration tests of `edit::tiles`: a tile's drag while the Shapes window's search results change under it.

pub(crate) mod drag_outline;
pub(crate) mod seated_ghost;

use egui::vec2;
use serde_json::json;

use crate::edit::text::editing::{at, edit_window};
use crate::support::{Rest, TempDir, Window, button, move_to, run_command};

/// A window with a stencil file of the masters `names` open, which is `file-1`.
fn with_stencil(dir: &TempDir, names: &[&str]) -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    let path = dir.file("zorbs.vssx");
    let names: Vec<String> = names.iter().map(|n| (*n).to_owned()).collect();
    std::fs::write(&path, crate::stencils::stencil_files::masters_named(&names)).unwrap();
    run_command(&mut w, "stencil.open", json!({"path": path.to_str().unwrap()}));
    w
}

/// Presses on the tile of `name` and moves off it with the button still down.
fn start_drag(w: &mut Window, name: &str) {
    let from = w.state().element(&format!("shapes.tile.{name}")).expect("the tile is drawn").rect.center();
    move_to(w, from);
    button(w, from, true);
    move_to(w, from + vec2(20.0, 20.0));
    move_to(w, from + vec2(40.0, 40.0));
}

/// Takes the pointer to the page and lets the button go there → how many shapes the page holds.
fn let_go_on_the_page(w: &mut Window) -> usize {
    let to = at(w, 4.0, 4.0);
    move_to(w, to);
    button(w, to, false);
    w.rest();
    w.state().session().document().unwrap().pages.get(0).unwrap().shapes.len()
}

/// A tile that the next search puts behind More results is no longer a source: its drag is called off, even if More results shows the tile again before the button is let go.
#[test]
fn a_drag_is_called_off_when_the_next_search_puts_its_tile_behind_more_results() {
    let dir = TempDir::new("tile-folded");
    let mut w = with_stencil(&dir, &["Qorb 1", "Qorb 2", "Qorb 3", "Qorb 4", "Zorb"]);
    run_command(&mut w, "shapes.search", json!({"text": "zorb"}));
    start_drag(&mut w, "Zorb");
    run_command(&mut w, "shapes.search", json!({"text": "zorb qorb", "mode": "any"}));
    assert!(w.state().element("shapes.tile.Zorb").is_none(), "Zorb is behind More results");
    run_command(&mut w, "shapes.moreResults", json!({"stencil": "file-1"}));
    assert_eq!(let_go_on_the_page(&mut w), 0, "the drag was called off");
}

/// A tile that stays in its heading's first four is still the source.
#[test]
fn a_drag_goes_on_when_the_next_search_keeps_its_tile_among_the_first_four() {
    let dir = TempDir::new("tile-kept");
    let mut w = with_stencil(&dir, &["Qorb 1", "Qorb 2", "Qorb 3", "Zorb"]);
    run_command(&mut w, "shapes.search", json!({"text": "zorb"}));
    start_drag(&mut w, "Zorb");
    run_command(&mut w, "shapes.search", json!({"text": "zorb qorb", "mode": "any"}));
    assert!(w.state().element("shapes.tile.Zorb").is_some(), "Zorb is the fourth");
    assert_eq!(let_go_on_the_page(&mut w), 1, "the drag went on to its drop");
}

/// A tile past the first four that More results shows is a source like any other.
#[test]
fn a_drag_of_a_tile_more_results_showed_goes_on() {
    let dir = TempDir::new("tile-shown");
    let mut w = with_stencil(&dir, &["Qorb 1", "Qorb 2", "Qorb 3", "Qorb 4", "Zorb"]);
    run_command(&mut w, "shapes.search", json!({"text": "zorb qorb", "mode": "any"}));
    run_command(&mut w, "shapes.moreResults", json!({"stencil": "file-1"}));
    start_drag(&mut w, "Zorb");
    run_command(&mut w, "window.shapeFilter", json!({"query": "zorb qorb "}));
    assert_eq!(let_go_on_the_page(&mut w), 1);
}
