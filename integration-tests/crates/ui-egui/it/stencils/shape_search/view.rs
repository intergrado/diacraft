//! The results in the place of the stencil list: no More Shapes, no title row and no divider while a search is on, and Stop search brings them back.

use egui::{Key, Modifiers};
use serde_json::json;

use super::{drag_tile_to, edit_window, every_tile_name, has_button, headings, hit, key, rect_of, search_for, state, tile_names, window};
use crate::support::{Rest, Window, elements_named, run_command};

/// The title rows as the window lists them, from the top: the Quick Shapes row, then each stencil's.
fn title_rows(w: &Window) -> Vec<String> {
    let mut rows = elements_named(w, "shapes.stencil.");
    rows.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y));
    rows.into_iter().map(|(n, ..)| n.trim_start_matches("shapes.stencil.").to_owned()).collect()
}

/// While a search is on, the results stand where More Shapes, the title list and the open stencil's tiles stood. No title row (the open
/// stencil's, Quick Shapes', or a Search Results one) is drawn, nor the divider that sizes the list; a stencil is on view only as the heading of its results.
#[test]
fn a_search_takes_the_place_of_the_stencil_list_and_shows_no_title_row() {
    let mut w = window();
    run_command(&mut w, "stencil.open", json!({"id": "plumbing"}));
    run_command(&mut w, "window.stencil", json!({"stencil": "flowchart"}));
    let before = title_rows(&w);
    assert!(
        before.len() >= 4 && before.contains(&"Quick Shapes".to_owned()) && before.contains(&"Basic Shapes".to_owned()),
        "the list holds several stencils: {before:?}"
    );
    let search = rect_of(&w, "shapes.search");
    search_for(&mut w, "arrow");
    assert_eq!(state(&w)["stencil"], "search");
    assert!(title_rows(&w).is_empty(), "no title row while the search is on: {:?}", title_rows(&w));
    for gone in ["shapes.titles", "shapes.divider", "shapes.stencil.Search Results", "shapes.stencil.Quick Shapes", "shapes.stencil.Basic Shapes"] {
        assert!(w.state().element(gone).is_none(), "{gone} is not drawn during a search");
    }
    // Basic Shapes shows only as a heading of its results, and the box stays where it was.
    assert!(headings(&w).contains(&"Basic Shapes".to_owned()), "{:?}", headings(&w));
    assert_eq!(rect_of(&w, "shapes.search"), search, "the box stays");
    assert!(w.state().element("shapes.filter").is_some());
    // The results begin under the box, with the gallery's own padding and neither More Shapes nor a list between.
    assert!(w.state().element("shapes.more").is_none(), "More Shapes is not drawn during a search");
    let first = headings(&w).into_iter().next().expect("a heading");
    let top = rect_of(&w, &format!("shapes.group.{first}")).min.y;
    assert!(top >= search.max.y && top - search.max.y < 30.0, "the first heading ({top}) stands under the search box ({})", search.max.y);
}

/// Stop search brings the list back as it was: the same title rows in the same order, the same stencil on view, its tiles, and the box empty, at a wide window and a narrow one.
#[test]
fn stop_search_brings_back_the_same_title_rows_and_the_same_stencil() {
    for size in [[1280.0, 900.0], [640.0, 520.0]] {
        let mut w = edit_window(size);
        run_command(&mut w, "stencil.open", json!({"id": "plumbing"}));
        run_command(&mut w, "window.stencil", json!({"stencil": "flowchart"}));
        w.rest();
        let (rows, tiles, shown) = (title_rows(&w), every_tile_name(&w), state(&w)["stencil"].clone());
        assert!(rows.len() >= 3, "{size:?}: {rows:?}");
        assert_eq!(shown, "flowchart");
        search_for(&mut w, "arrow");
        assert!(title_rows(&w).is_empty(), "{size:?}: {:?}", title_rows(&w));
        hit(&mut w, "shapes.search.button");
        let s = state(&w);
        assert!(s["shapeSearch"].is_null(), "{size:?}: {s}");
        assert_eq!((s["stencil"].clone(), s["shapeFilter"].as_str()), (shown, Some("")), "{size:?}");
        assert_eq!(title_rows(&w), rows, "{size:?}: the same title rows in the same order");
        assert_eq!(every_tile_name(&w), tiles, "{size:?}: the same tiles");
        assert!(w.state().element("shapes.titles").is_some() && w.state().element("shapes.divider").is_some());
        assert!(has_button(&w, "Start search") && !has_button(&w, "Stop search"));
    }
}

/// A shape dragged out of the results is one shape on the page, the results stay on view, and its stencil gains no title row, during the search or after Stop search.
#[test]
fn a_drop_from_the_results_keeps_them_on_view_and_adds_no_title_row() {
    let mut w = window();
    let before = title_rows(&w);
    search_for(&mut w, "arrow");
    drag_tile_to(&mut w, "Bent Arrow", 4.0, 4.0);
    let doc = w.state().session().document().unwrap();
    assert_eq!(doc.pages.get(0).unwrap().shapes.len(), 1, "one shape dropped");
    assert!(!state(&w)["shapeSearch"].is_null(), "the results stay on view");
    assert_eq!(state(&w)["stencil"], "search");
    assert!(title_rows(&w).is_empty(), "no title row appeared during the search: {:?}", title_rows(&w));
    assert!(w.state().element("shapes.tile.Bent Arrow").is_some(), "its tile is still in the results");
    hit(&mut w, "shapes.search.button");
    assert_eq!(title_rows(&w), before, "the stencil of the shape has no title row after Stop search either");
}

/// Pictures of the Shapes window before a search, while it is on and after Stop search, at a wide and a narrow window, written to the folder `SEARCHVIEW_SHOTS` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Shapes window to SEARCHVIEW_SHOTS, for a person to look at"]
fn a_look_at_the_search_view() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("SEARCHVIEW_SHOTS").expect("SEARCHVIEW_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for (tag, size) in [("wide", [1280.0_f32, 900.0]), ("narrow", [640.0, 520.0])] {
        let textures = Textures::default();
        let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
            .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w = crate::support::fast_window_with(app, size, textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        run_command(&mut w, "stencil.open", json!({"id": "plumbing"}));
        run_command(&mut w, "window.stencil", json!({"stencil": "flowchart"}));
        w.rest();
        save_png(&dir.join(format!("{tag}-1-before.png")), paint(&w, &textures));
        search_for(&mut w, "arrow");
        w.rest();
        save_png(&dir.join(format!("{tag}-2-during.png")), paint(&w, &textures));
        hit(&mut w, "shapes.search.button");
        save_png(&dir.join(format!("{tag}-3-after.png")), paint(&w, &textures));
        search_for(&mut w, "arrow");
        hit(&mut w, "shapes.collapse");
        w.rest();
        save_png(&dir.join(format!("{tag}-4-strip.png")), paint(&w, &textures));
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// Once More Shapes leaves the open pane: not during the search, back after Stop search, and in the minimised strip all the time.
#[test]
fn more_shapes_is_back_after_stop_search_and_the_strip_keeps_it_throughout() {
    let mut w = window();
    assert!(w.state().element("shapes.more").is_some());
    search_for(&mut w, "arrow");
    assert!(w.state().element("shapes.more").is_none(), "no More Shapes during the search");
    hit(&mut w, "shapes.search.button");
    assert!(w.state().element("shapes.more").is_some(), "More Shapes is back");
    run_command(&mut w, "shapes.search", json!({"text": "arrow"}));
    hit(&mut w, "shapes.collapse");
    assert!(w.state().element("shapes.stripMore").is_some(), "the strip keeps its icon during the search");
    run_command(&mut w, "shapes.search", json!({"text": ""}));
    assert!(w.state().element("shapes.stripMore").is_some(), "and after it");
}

/// The keys of the pane pass over the row that is not drawn: Shift+Tab from a tile of the results goes back to the search box, with no stop at More Shapes.
#[test]
fn the_keys_of_the_pane_pass_over_more_shapes_during_a_search() {
    let mut w = window();
    search_for(&mut w, "arrow");
    let first = tile_names(&w).into_iter().next().expect("a tile");
    hit(&mut w, &format!("shapes.tile.{first}"));
    key(&mut w, Key::Tab, Modifiers::SHIFT);
    assert_eq!(state(&w)["shapesFocus"], "search", "no More Shapes to stop at");
    // F6 goes to the pane's top, and Tab on to the search box.
    let mut w = window();
    search_for(&mut w, "arrow");
    key(&mut w, Key::Escape, Modifiers::NONE);
    key(&mut w, Key::F6, Modifiers::NONE);
    assert_eq!(state(&w)["shapesFocus"], "collapse");
    key(&mut w, Key::Tab, Modifiers::NONE);
    assert_eq!(state(&w)["shapesFocus"], "search");
}
