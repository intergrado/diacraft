//! A word with two meanings shows the row of its place, and a sentence with boxes in it is painted around them in the order the translation gives them.
//!
//! The catalog is one of the test's own, which holds the few texts a test meets (nextest runs each test in a process of its own).

use std::sync::{Arc, Mutex};

use diacraft_i18n::{Catalogs, install};
use diacraft_ui_egui::dialog_words::{OPEN_STENCIL, dialog_words};
use egui::Shape;
use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::dialogs::page_setup::page_setup_rest::open_tab;
use crate::edit::text::editing::{drag_tile_to, edit_window, shape_ids};
use crate::files::export::{exporting_window, open_file_view};
use crate::files::picture_export::accept_options;
use crate::files::web_page_export::start_export;
use crate::panes::panes::{open, type_in};
use crate::support::{Rest, TempDir, Window, press, run_command};

const GERMAN: &str = "\tAll\tAlle Seiten\n\
    \tNext\tWeiter\n\
    \tChange\tErsetzen\n\
    comments.pane\tAll\tAlle Kommentare\n\
    comments.pane\tNext\tNächster Kommentar\n\
    comments.pane\tChange\tAutor ändern\n\
    \tFit to {across} sheets across by {down} down\tAuf {down} hoch und {across} breit anpassen\n\
    \tOpen a stencil\tSchablone öffnen\n\
    sample\tOrder process\tBestellablauf\n\
    @msg\tShape Data definitions are protected\tDie Definitionen der Formdaten sind geschützt\n\
    \tExported {name}.\t{name} exportiert.\n\
    \t{name} was not exported. {why} The drawing is as it was.\t{name} wurde nicht exportiert. {why} Die Zeichnung ist wie vorher.\n\
    @msg\tA weight cannot be less than 0.\tEin Gewicht kann nicht kleiner als 0 sein.\n\
    pages.range\tTo\tbis\n";

fn german_window() -> Window {
    in_german(|| edit_window([1280.0, 900.0]))
}

/// The window that `build` makes, showing German. A test makes one: the catalog is installed once in a process.
fn in_german(build: impl FnOnce() -> Window) -> Window {
    let catalogs = install(Catalogs::from_owned("de", GERMAN));
    assert!(catalogs.problems().is_empty(), "{:?}", catalogs.problems());
    let mut w = build();
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    w.rest();
    w
}

/// Every text the last frame painted.
fn painted(w: &Window) -> Vec<String> {
    fn open(shape: &Shape, into: &mut Vec<String>) {
        match shape {
            Shape::Vec(inner) => inner.iter().for_each(|s| open(s, into)),
            Shape::Text(t) => into.push(t.galley.text().to_owned()),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for clipped in &w.output().shapes {
        open(&clipped.shape, &mut found);
    }
    found
}

#[test]
fn the_comments_pane_shows_the_words_of_its_own_rows() {
    let mut w = german_window();
    run_command(&mut w, "comment.author", json!({"name": "Ada Lovelace"}));
    run_command(&mut w, "comment.add", json!({"page": 1, "text": "Ada asks"}));
    run_command(&mut w, "window.pane", json!({"pane": "comments", "shown": true}));
    w.rest();
    let texts = painted(&w);
    for wanted in ["Nächster Kommentar", "Alle Kommentare", "Autor ändern"] {
        assert!(texts.iter().any(|t| t == wanted), "{wanted}: {texts:?}");
    }
}

#[test]
fn a_translation_orders_the_boxes_of_a_sentence_of_page_setup() {
    let mut w = german_window();
    open_tab(&mut w, "Print Setup");
    let texts = painted(&w);
    for wanted in ["Auf", "hoch und", "breit anpassen"] {
        assert!(texts.iter().any(|t| t == wanted), "{wanted}: {texts:?}");
    }
    let left = |label: &str| w.get_by_role_and_label(Role::TextInput, label).rect().min.x;
    assert!(left("Sheets down") < left("Sheets across"), "the box of the sheets down comes first, as the sentence has it");
}

#[test]
fn the_words_of_a_file_dialog_are_the_windows_language() {
    let _window = german_window();
    assert_eq!(dialog_words(OPEN_STENCIL), "Schablone öffnen");
}

#[test]
fn the_sample_page_shows_a_samples_name_in_the_windows_language() {
    let mut w = german_window();
    run_command(&mut w, "window.sampleDetail", json!({"sample": "order_process"}));
    w.rest();
    let texts = painted(&w);
    assert!(texts.iter().any(|t| t == "Bestellablauf"), "{texts:?}");
}

#[test]
fn the_heading_of_a_protected_set_is_in_the_windows_language() {
    let mut w = german_window();
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "shapedata.define", json!({"id": id, "fields": [{"label": "Owner", "name": "Owner", "value": "Ada", "ask": false}]}));
    run_command(&mut w, "shapedata.set_add", json!({"name": "Asset", "source": "shape", "shape": id}));
    run_command(&mut w, "shapedata.set_apply", json!({"sets": ["Asset"], "ids": [id]}));
    run_command(&mut w, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "LockCustProp", "formula": "1"}));
    run_command(&mut w, "window.deleteShapeDataSet", json!({"name": "Asset"}));
    w.rest();
    let texts = painted(&w);
    assert!(texts.iter().any(|t| t == "Die Definitionen der Formdaten sind geschützt"), "{texts:?}");
}

#[test]
fn an_export_that_is_written_says_so_in_the_windows_language() {
    let dir = TempDir::new("export-german");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let mut w = in_german(|| exporting_window(Some(dir.file("plain")), &asked));
    open_file_view(&mut w);
    press(&mut w, "backstage.Export");
    accept_options(&mut w);
    assert_eq!(w.state().notice(), Some("plain.png exportiert."));
}

#[test]
fn an_export_that_fails_says_so_in_the_windows_language() {
    let dir = TempDir::new("export-german-folder");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let mut w = in_german(|| exporting_window(Some(dir.file("no such folder").join("x.png")), &asked));
    open_file_view(&mut w);
    press(&mut w, "backstage.Export");
    accept_options(&mut w);
    let words = w.state().open_error().expect("a failure is shown over the drawing");
    assert!(words.starts_with("x.png wurde nicht exportiert. ") && words.ends_with("Die Zeichnung ist wie vorher."), "{words}");
}

#[test]
fn the_last_page_of_a_range_has_its_own_word() {
    let dir = TempDir::new("export-german-range");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let mut w = in_german(|| exporting_window(Some(dir.file("page.html")), &asked));
    start_export(&mut w);
    let texts = painted(&w);
    assert!(texts.iter().any(|t| t == "bis"), "{texts:?}");
}

#[test]
fn a_refusal_under_a_box_of_the_format_pane_is_in_the_windows_language() {
    let mut w = german_window();
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    open(&mut w, "format_shape");
    w.rest();
    type_in(&mut w, "pane.format.line.weight", "-1");
    w.rest();
    let texts = painted(&w);
    assert!(texts.iter().any(|t| t == "Ein Gewicht kann nicht kleiner als 0 sein."), "{texts:?}");
    assert!(texts.iter().all(|t| t != "A weight cannot be less than 0."), "{texts:?}");
}
