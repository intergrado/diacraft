//! The File view's column, in each language the window is offered in: it is as wide as its widest label needs, with a margin at each side.

use diacraft_engine::Session;
use diacraft_i18n::{Catalogs, install};
use diacraft_ui_egui::DiacraftApp;
use egui::{Rect, Shape};
use serde_json::json;

use crate::stencils::stencils::{Textures, paint};
use crate::support::{Rest, Window, drawing_window, fast_window_at_with, run_command};
use crate::window::theme::kept_letters::fill_the_picture_of_letters;

const LANGUAGES: [&str; 10] = ["en", "da", "de", "es", "fr", "it", "ja", "pt-br", "sv", "zh-hans"];

/// The labels of the column's entries, which also name the entries' elements.
const LABELS: [&str; 14] =
    ["Home", "New", "Open", "Info", "Save", "Save As", "Print", "Export", "Close", "Recover", "Account", "About", "Feedback", "Options"];

/// The room a label keeps at each side of the column, the column as narrow as it goes, and as wide.
const MARGIN: f32 = 4.0;
const NARROWEST: f32 = 92.0;
const WIDEST: f32 = 92.0 * 1.6;

/// A text the last frame painted: its words, the room it takes, how many rows it has and whether it was cut.
struct Painted {
    words: String,
    at: Rect,
    rows: usize,
    cut: bool,
}

fn texts(w: &Window) -> Vec<Painted> {
    fn walk(shape: &Shape, found: &mut Vec<Painted>) {
        match shape {
            Shape::Text(text) => found.push(Painted {
                words: text.galley.job.text.clone(),
                at: text.galley.rect.translate(text.pos.to_vec2()),
                rows: text.galley.rows.len(),
                cut: text.galley.elided,
            }),
            Shape::Vec(inner) => inner.iter().for_each(|shape| walk(shape, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    w.output().shapes.iter().for_each(|clipped| walk(&clipped.shape, &mut found));
    found
}

/// The File view of a window tall enough for all entries of the column, in `language`.
fn file_view(language: &str) -> Window {
    let mut w = drawing_window([1200.0, 1200.0]);
    run_command(&mut w, "window.displayLanguage", json!({ "code": language }));
    run_command(&mut w, "window.backstage", json!({ "page": "Open" }));
    w.rest();
    w
}

fn element(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

/// The words painted in the entry of the column named `label`.
fn words_of_entry(w: &Window, label: &str) -> Vec<Painted> {
    let entry = element(w, &format!("backstage.{label}"));
    texts(w).into_iter().filter(|text| entry.y_range().contains(text.at.center().y) && entry.x_range().contains(text.at.center().x)).collect()
}

fn assert_labels_lie_inside(w: &Window, language: &str) {
    for label in LABELS {
        let entry = element(w, &format!("backstage.{label}"));
        let words = words_of_entry(w, label);
        assert!(!words.is_empty(), "{language}: `{label}` has no words");
        for text in words {
            assert!(!text.cut, "{language}: {:?} is cut", text.words);
            assert!(
                text.at.left() >= entry.left() + MARGIN && text.at.right() <= entry.right() - MARGIN,
                "{language}: {:?} takes {:?} in the column {:?}",
                text.words,
                text.at.x_range(),
                entry.x_range()
            );
        }
    }
}

#[test]
fn every_label_of_the_column_lies_whole_inside_it_in_every_language() {
    for language in LANGUAGES {
        let w = file_view(language);
        let width = element(&w, "backstage.Home").width();
        assert!((NARROWEST - 0.5..=WIDEST + 0.5).contains(&width), "{language}: the column is {width} wide");
        if language == "en" {
            assert!((width - NARROWEST).abs() < 0.5, "English looks as before, {width}");
        }
        assert_labels_lie_inside(&w, language);
    }
}

#[test]
fn a_label_too_wide_for_the_widest_column_goes_on_two_lines() {
    let long = "Speichern unter neuem Namen";
    install(Catalogs::from_owned("de", &format!("command\tSave As\t{long}\n")));
    let w = file_view("de");
    let width = element(&w, "backstage.Home").width();
    assert!((width - WIDEST).abs() < 0.5, "the column stops growing at {WIDEST}, is {width}");
    let words = words_of_entry(&w, "Save As");
    assert_eq!(words.len(), 1);
    assert_eq!((words[0].words.as_str(), words[0].rows), (long, 2));
    assert_labels_lie_inside(&w, "de");
}

/// A window that keeps the pictures it gives its graphics card, on a new drawing.
fn painted_window() -> (Window, Textures) {
    let textures = Textures::default();
    let mut w = fast_window_at_with(DiacraftApp::new(Session::new(), None), [1000.0, 900.0], 1.0, textures.clone());
    w.rest();
    (w, textures)
}

/// The pixels of the column with the Open page beside it, in `theme`. The File view is closed again.
fn column_in(w: &mut Window, textures: &Textures, theme: &str) -> Vec<[u8; 3]> {
    run_command(w, "window.theme", json!({ "theme": theme }));
    run_command(w, "window.backstage", json!({ "page": "Open" }));
    let column = LABELS.iter().map(|label| element(w, &format!("backstage.{label}"))).reduce(Rect::union).unwrap();
    let (width, _, frame) = paint(w, textures);
    run_command(w, "window.backstage", json!({ "page": "close" }));
    let (left, right) = (column.left().ceil() as usize, column.right().floor() as usize);
    let rows = column.top().ceil() as usize..column.bottom().floor() as usize;
    rows.flat_map(|y| {
        frame[y * width + left..y * width + right].iter().map(|px| [px[0], px[1], px[2]].map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8))
    })
    .collect()
}

/// How many of a hundred pixels differ.
fn apart(one: &[[u8; 3]], other: &[[u8; 3]]) -> f32 {
    assert_eq!(one.len(), other.len(), "the columns are of one size");
    let differ = one.iter().zip(other).filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 2)).count();
    100.0 * differ as f32 / one.len() as f32
}

#[test]
fn the_labels_of_the_column_look_as_in_a_fresh_window_after_a_change_of_the_theme_and_after_a_new_picture_of_the_letters() {
    let fresh = ["light", "dark"].map(|theme| {
        let (mut w, textures) = painted_window();
        column_in(&mut w, &textures, theme)
    });
    assert!(fresh.iter().all(|column| column.iter().any(|px| px != &column[0])), "the column shows something");
    let (mut w, textures) = painted_window();
    for (step, theme) in ["light", "dark", "light", "dark"].into_iter().enumerate() {
        let now = column_in(&mut w, &textures, theme);
        let differ = apart(&now, &fresh[usize::from(theme == "dark")]);
        assert!(differ == 0.0, "step {step}, {theme}: {differ} of a hundred pixels of the column are not those of a fresh window");
    }
    fill_the_picture_of_letters(&mut w);
    let differ = apart(&column_in(&mut w, &textures, "dark"), &fresh[1]);
    assert!(differ == 0.0, "after a new picture of the letters {differ} of a hundred pixels of the column are not those of a fresh window");
}
