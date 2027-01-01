//! The minimised strip during a search: a button for each heading, which opens the pane there, then the shapes the heading
//! shows.

use egui::{Key, Modifiers, Rect};
use egui_kittest::kittest::{By, Queryable};
use serde_json::json;

use super::{drag_tile_to, edit_window, every_tile_name, hit, key, rect_of, search_for, state, tile_names, wheel, window};
use crate::support::{Window, elements_named, run_command};

/// A heading of the results, as `stencil.search` answers it.
struct Heading {
    id: String,
    name: String,
    /// The id of its first shape.
    first: String,
    /// How many shapes it shows at first.
    shown: usize,
}

fn headings_of(w: &mut Window, words: &str) -> Vec<Heading> {
    let answer = w.state_mut().execute("stencil.search", &json!({ "text": words })).unwrap();
    let text = |v: &serde_json::Value| v.as_str().unwrap().to_owned();
    answer["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| {
            let masters = g["masters"].as_array().unwrap();
            Heading { id: text(&g["id"]), name: text(&g["name"]), first: text(&masters[0]["id"]), shown: masters.len().min(4) }
        })
        .collect()
}

/// The elements whose names start with `prefix`, from the top.
fn from_the_top(w: &Window, prefix: &str) -> Vec<(String, Rect)> {
    let mut found: Vec<(String, Rect)> = elements_named(w, prefix).into_iter().map(|(n, r, _)| (n, r)).collect();
    found.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y));
    found
}

#[test]
fn the_strip_lists_a_button_for_each_heading_and_then_the_shapes_it_shows() {
    let mut w = window();
    search_for(&mut w, "arrow");
    let in_pane = every_tile_name(&w);
    let headings = headings_of(&mut w, "arrow");
    hit(&mut w, "shapes.collapse");
    // One button for each heading, in their order, each named after its heading.
    let buttons = from_the_top(&w, "shapes.expandShapes.");
    let ids: Vec<&str> = buttons.iter().map(|(n, _)| n.trim_start_matches("shapes.expandShapes.")).collect();
    assert_eq!(ids, headings.iter().map(|h| h.id.as_str()).collect::<Vec<_>>());
    for heading in &headings {
        let label = format!("Expand shapes: {}", heading.name);
        assert!(w.query_all(By::new().role(egui::accesskit::Role::Button).label(&label)).next().is_some(), "{label}");
    }
    // Under each button, the shapes the heading shows, and in the order the pane had them.
    assert_eq!(every_tile_name(&w), in_pane);
    let tiles = from_the_top(&w, "shapes.tile");
    for (at, heading) in headings.iter().enumerate() {
        let from = buttons[at].1.max.y;
        let to = buttons.get(at + 1).map_or(f32::MAX, |(_, r)| r.min.y);
        let under = tiles.iter().filter(|(_, r)| r.center().y > from && r.center().y < to).count();
        assert_eq!(under, heading.shown, "{}", heading.name);
    }
    // A tile is dragged from the strip as before, and the search stays on.
    let first = tile_names(&w).into_iter().next().expect("a tile");
    drag_tile_to(&mut w, &first, 4.0, 4.0);
    assert_eq!(w.state().session().document().unwrap().pages.get(0).unwrap().shapes.len(), 1);
    assert!(!state(&w)["shapeSearch"].is_null());
}

#[test]
fn a_heading_button_of_the_strip_opens_the_pane_with_that_heading_in_view() {
    let mut w = edit_window([1280.0, 600.0]);
    search_for(&mut w, "arrow");
    let heading = headings_of(&mut w, "arrow").swap_remove(7);
    let group = format!("shapes.group.{}", heading.name);
    assert!(rect_of(&w, &group).min.y > rect_of(&w, "shapes.gallery").max.y, "the heading starts below the fold");
    hit(&mut w, "shapes.collapse");
    let button = format!("shapes.expandShapes.{}", heading.id);
    // The strip is scrolled until the button is in view.
    for _ in 0..40 {
        let strip = rect_of(&w, "shapes.strip.gallery");
        if strip.contains_rect(rect_of(&w, &button)) {
            break;
        }
        wheel(&mut w, strip.center(), 150.0);
    }
    hit(&mut w, &button);
    assert!(w.state().element("shapes.collapse").is_some(), "the pane is open");
    let (gallery, at) = (rect_of(&w, "shapes.gallery"), rect_of(&w, &group));
    assert!(at.min.y >= gallery.min.y - 0.5 && at.max.y <= gallery.max.y, "the heading ({at:?}) is in view ({gallery:?})");
}

/// From the keyboard: Tab reaches the heading buttons after the tiles, and Enter opens the pane with the keyboard on the heading's first shape.
#[test]
fn a_heading_button_takes_the_keyboard_and_enter_opens_the_pane_on_its_first_shape() {
    let mut w = window();
    search_for(&mut w, "arrow");
    let heading = headings_of(&mut w, "arrow").swap_remove(0);
    hit(&mut w, "shapes.collapse");
    key(&mut w, Key::F6, Modifiers::NONE);
    assert_eq!(state(&w)["shapesFocus"], "expand");
    for _ in 0..3 {
        key(&mut w, Key::Tab, Modifiers::NONE);
    }
    assert_eq!(state(&w)["shapesFocus"], format!("expandShapes:{}", heading.id), "More Shapes, a tile, then the first heading");
    key(&mut w, Key::Enter, Modifiers::NONE);
    w.run_steps(2);
    assert!(w.state().element("shapes.collapse").is_some(), "the pane is open");
    assert_eq!(state(&w)["shapesFocus"], format!("tile:{}", heading.first));
    assert!(w.state().session().document().unwrap().pages.get(0).unwrap().shapes.is_empty(), "no key reached the drawing");
}

#[test]
fn the_strip_is_empty_under_its_icon_when_nothing_is_found() {
    let mut w = window();
    search_for(&mut w, "zzzz");
    hit(&mut w, "shapes.collapse");
    assert!(w.state().element("shapes.stripMore").is_some());
    assert!(elements_named(&w, "shapes.expandShapes.").is_empty());
    assert!(elements_named(&w, "shapes.tile").is_empty());
    // And back to the stencil on view once the search is over.
    run_command(&mut w, "shapes.search", json!({"text": ""}));
    assert!(!elements_named(&w, "shapes.tile").is_empty());
}
