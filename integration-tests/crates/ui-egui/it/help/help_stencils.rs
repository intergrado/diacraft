//! A block of a topic that draws a stencil's shapes (`![alt](stencil:id)`): a tile for each master with its name, drawn as the Shapes window draws it, without
//! opening the stencil. In the browser version a stencil's file is asked for only after the block has stayed in view. Driven frame by frame; the files come from a
//! host of the test's own.

use std::sync::Arc;
use std::time::Duration;

use diacraft_engine::stencil::builtin_stencil;
use diacraft_engine::stencil::store::Why;
use diacraft_ui_egui::stencils::cache::{MAX_FIGURE_BYTES, MAX_FIGURES, MAX_ICON_PIXEL_BYTES, MAX_ICONS};
use diacraft_ui_egui::{DiacraftApp, StencilFetch, StencilHost};
use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::edit::text::editing::{edit_window, edit_window_with};
use crate::help::help_pane::{Fake, drawn, home, open, packed, rect_of, served, topic};
use crate::host::stencil_fetch::{self, file, in_the_browser};
use crate::support::{Rest, Window, run_command};

const SIZE: [f32; 2] = [1280.0, 900.0];
/// A window tall enough for the blocks of Arrow Shapes and of Valves 1 to be in view at once.
const TALL: [f32; 2] = [1280.0, 2600.0];
/// What the pane waits for before it asks for a file.
const REST_IN_VIEW: Duration = Duration::from_millis(500);
const FAILED: &str = "The shapes of this stencil could not be loaded.";

fn block(alt: &str, id: &str) -> String {
    format!("![{alt}](stencil:{id})\n")
}

fn filler() -> String {
    "Text to scroll past.\n\n".repeat(80)
}

/// The window with a help tree of one topic, `tiles`, that holds `body`.
fn with_tiles(body: &str) -> Window {
    let fake = Fake::serving(packed(&[home(), topic("tiles", "Tiles", "", body)]));
    let mut w = served(&fake, |app| app);
    open(&mut w, json!({"topic": "tiles"}));
    w
}

/// The browser version: the help and the stencil files come from hosts the test answers.
fn in_browser(body: &str, size: [f32; 2]) -> (Window, Arc<stencil_fetch::Fake>) {
    let help = Fake::serving(packed(&[home(), topic("tiles", "Tiles", "", body)]));
    let files = Arc::new(stencil_fetch::Fake::default());
    let host: Arc<dyn StencilHost> = files.clone();
    let mut w = edit_window_with(size, |app: DiacraftApp| app.with_asset_host(help).with_stencil_host(host));
    open(&mut w, json!({"topic": "tiles"}));
    (w, files)
}

/// The names of the masters of the built-in stencil `id` that a person sees.
fn names(id: &str) -> Vec<&'static str> {
    builtin_stencil(id).unwrap().listed().filter(|m| !m.is_hidden()).map(|m| m.name).collect()
}

/// Whether there is a picture named `name` for a screen reader.
fn pictured(w: &Window, name: &str) -> bool {
    w.query_all_by_role_and_label(Role::Image, name).next().is_some()
}

fn assert_tiles(w: &Window, id: &str) {
    let wanted = names(id);
    assert!(!wanted.is_empty());
    for name in wanted {
        assert!(pictured(w, name), "{id}: no picture named {name}");
    }
}

fn listed(w: &mut Window) -> Vec<String> {
    w.state_mut().stencil_list().iter().map(|s| s.id.clone()).collect()
}

/// Lets the block that is in view stay there long enough to ask for its file.
fn stay(w: &mut Window) {
    w.advance(REST_IN_VIEW + Duration::from_millis(100));
    w.rest();
}

// ------------------------------------------------------------------------------------------------ what a topic shows

#[test]
fn the_topic_of_basic_shapes_shows_a_tile_with_the_name_of_each_of_its_masters() {
    let mut w = edit_window(SIZE);
    open(&mut w, json!({"topic": "stencils-general"}));
    assert!(w.query_all_by_role_and_label(Role::Group, "Shapes of Basic Shapes").next().is_some(), "the grid is named");
    assert_tiles(&w, "basic");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn each_tile_is_a_picture_with_the_shapes_name_and_the_grid_has_the_alt_text() {
    let w = with_tiles(&block("Shapes of Valves 1", "valves-1"));
    assert!(drawn(&w, "help.shapes.valves-1"), "the grid is there");
    assert!(w.query_all_by_role_and_label(Role::Group, "Shapes of Valves 1").next().is_some());
    assert_tiles(&w, "valves-1");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_stencil_that_is_closed_stays_closed_after_its_tiles_were_drawn() {
    let fake = Fake::serving(packed(&[home(), topic("tiles", "Tiles", "", &block("Shapes of Valves 1", "valves-1"))]));
    let mut w = served(&fake, |app| app);
    let before = w.state().tiles_read();
    open(&mut w, json!({"topic": "tiles"}));
    assert!(w.state().tiles_read() > before, "its figures were read");
    assert!(!listed(&mut w).contains(&"valves-1".to_owned()), "and it is not open");
    assert!(!w.state().session().stencils().open_builtins().contains(&"valves-1"));
}

#[test]
fn a_stencil_this_build_does_not_know_is_its_alt_text() {
    let w = with_tiles(&block("Shapes of a later stencil", "no-such-stencil"));
    assert!(drawn(&w, "help.caption"), "the alt text is a caption");
    assert!(!drawn(&w, "help.shapes.no-such-stencil"));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_block_scrolled_out_of_view_reads_no_figure_until_it_comes_into_view() {
    let body = format!("{}## Far {{#far}}\n\n{}", filler(), block("Shapes of Valves 1", "valves-1"));
    let fake = Fake::serving(packed(&[home(), topic("tiles", "Tiles", "", &body)]));
    let mut w = served(&fake, |app| app);
    let before = w.state().tiles_read();
    open(&mut w, json!({"topic": "tiles"}));
    assert!(drawn(&w, "help.shapes.valves-1"), "the grid stands where it is");
    assert_eq!(w.state().tiles_read(), before, "no figure is read for a tile out of view");
    open(&mut w, json!({"topic": "tiles", "anchor": "far"}));
    assert!(w.state().tiles_read() > before, "in view, they are read");
}

#[test]
fn two_topics_looked_at_one_after_the_other_keep_the_cache_within_its_caps() {
    let first = format!("{}{}", block("Shapes of Flowchart", "flowchart"), block("Shapes of Valves 1", "valves-1"));
    let second = format!("{}{}", block("Shapes of Arrows", "arrows"), block("Shapes of Basic Shapes", "basic"));
    let fake = Fake::serving(packed(&[home(), topic("one", "One", "", &first), topic("two", "Two", "", &second)]));
    let mut w = edit_window_with(TALL, |app| app.with_asset_host(fake.clone()));
    for id in ["one", "two", "one"] {
        open(&mut w, json!({"topic": id}));
        assert!(w.state().tiles_read() <= MAX_FIGURES + MAX_ICONS, "{id}: {}", w.state().tiles_read());
        assert!(w.state().tile_bytes() <= MAX_FIGURE_BYTES + MAX_ICON_PIXEL_BYTES, "{id}: {}", w.state().tile_bytes());
    }
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn light_and_dark_draw_the_tiles_with_their_names() {
    let mut w = with_tiles(&block("Shapes of Valves 1", "valves-1"));
    for theme in ["light", "dark"] {
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        w.rest();
        assert_tiles(&w, "valves-1");
        assert!(drawn(&w, "help.shapes.valves-1"), "{theme}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

// ------------------------------------------------------------------------------------------------ the files of the browser version

#[test]
fn the_panes_height_is_the_same_before_and_after_the_art_comes() {
    in_the_browser(|| {
        let body = format!("{}## After {{#after}}\n", block("Shapes of Valves 1", "valves-1"));
        let (mut w, files) = in_browser(&body, SIZE);
        assert_tiles(&w, "valves-1");
        let before = rect_of(&w, "help.heading.after");
        let grid = rect_of(&w, "help.shapes.valves-1");
        stay(&mut w);
        assert_eq!(files.asked_for(), ["valves-1"]);
        files.answer("valves-1", file("valves-1"));
        w.rest();
        assert!(w.state().tiles_read() > 0, "the art has come");
        assert_eq!(rect_of(&w, "help.heading.after"), before);
        assert_eq!(rect_of(&w, "help.shapes.valves-1"), grid);
    });
}

#[test]
fn a_file_is_asked_for_after_half_a_second_in_view_and_one_block_at_a_time() {
    in_the_browser(|| {
        let body = format!("{}{}", block("Shapes of Arrows", "arrows"), block("Shapes of Valves 1", "valves-1"));
        let (mut w, files) = in_browser(&body, TALL);
        assert_tiles(&w, "arrows");
        assert!(files.asked_for().is_empty(), "nothing is asked for at once");
        w.advance(Duration::from_millis(200));
        w.rest();
        assert!(files.asked_for().is_empty(), "nor before half a second has passed");
        stay(&mut w);
        assert_eq!(files.asked_for(), ["arrows"], "the first block's file only");
        stay(&mut w);
        assert_eq!(files.asked_for(), ["arrows"], "nothing else while it is on its way");
        files.answer("arrows", file("arrows"));
        w.rest();
        stay(&mut w);
        assert_eq!(files.asked_for(), ["arrows", "valves-1"], "then the next");
        assert_eq!(w.state().ui_panics(), 0);
    });
}

#[test]
fn a_block_that_was_only_scrolled_past_asks_for_no_file() {
    in_the_browser(|| {
        let body = format!("{}{}## Far {{#far}}\n\n{}", block("Shapes of Arrows", "arrows"), filler(), block("Shapes of Valves 1", "valves-1"));
        let (mut w, files) = in_browser(&body, SIZE);
        w.advance(Duration::from_millis(200));
        w.rest();
        open(&mut w, json!({"topic": "tiles", "anchor": "far"}));
        for _ in 0..3 {
            stay(&mut w);
        }
        assert_eq!(files.asked_for(), ["valves-1"], "the block that was passed by asked for nothing");
    });
}

#[test]
fn a_file_that_cannot_be_had_leaves_the_names_and_says_so_once() {
    in_the_browser(|| {
        let (mut w, files) = in_browser(&block("Shapes of Arrows", "arrows"), SIZE);
        stay(&mut w);
        files.answer("arrows", StencilFetch::Failed(Why::Server(404)));
        w.rest();
        stay(&mut w);
        assert_eq!(w.query_all_by_label(FAILED).count(), 1);
        assert_tiles(&w, "arrows");
        assert_eq!(files.asked_for(), ["arrows"], "it is not asked for again by itself");
        assert_eq!(w.state().ui_panics(), 0);
    });
}
