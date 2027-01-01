//! The face a window whose program carries none (the web build) fetches for a Japanese or a Chinese catalog: the window stays in English until both
//! have come, so no letter of the catalog is ever drawn as a box, and a face that cannot be had leaves it in English and says why.
//!
//! The catalogs of a test are German's, said to be written in Japanese letters ([`Catalogs::from_owned_in`]): German is offered, so a window can fetch
//! its catalog.

use std::sync::Arc;

use diacraft_engine::measure::measure_fonts_now;
use diacraft_fonts::FontDb;
use diacraft_i18n::Catalogs;
use diacraft_ui_egui::{Asset, Bytes, DiacraftApp, Fetch, HanFace};
use egui::FontId;
use serde_json::json;

use super::web_catalogs::{Catalog, says};
use crate::support::{Rest, Window, window};

/// "Home" in Japanese: katakana, which only the carried faces draw.
const HOME: &str = "\u{30DB}\u{30FC}\u{30E0}";
const JAPANESE: &str = "Han-Japanese";

fn catalog() -> Asset {
    Asset::catalog("de").expect("German is offered")
}

fn face() -> Asset {
    Asset::Face(HanFace::Japanese)
}

fn window_in(host: &Arc<Catalog>, code: &str, scripts: &'static [&'static str]) -> Window {
    diacraft_i18n::install(Catalogs::from_owned_in("de", "", scripts));
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let app = DiacraftApp::new(session, None).with_asset_host(host.clone()).with_language_override(code);
    window(app, [1280.0, 800.0])
}

fn japanese_window(host: &Arc<Catalog>) -> Window {
    let mut w = window_in(host, "de", &["Jpan"]);
    w.rest();
    w
}

fn answer(host: &Catalog, asset: Asset, fetch: Fetch) {
    host.answers.lock().unwrap().insert(asset, fetch);
}

fn rows() -> Fetch {
    Fetch::Ready(Bytes::Shared(Arc::from(format!("ribbon\tHome\t{HOME}\n").into_bytes())))
}

fn carried_japanese() -> Fetch {
    Fetch::Ready(Bytes::Static(diacraft_fonts::carried_han_faces()[0]))
}

fn wanted(host: &Catalog, asset: Asset) -> usize {
    host.wanted.lock().unwrap().iter().filter(|held| **held == asset).count()
}

/// Whether the window draws `text` with no box.
fn draws(w: &Window, text: &str) -> bool {
    w.ctx.fonts_mut(|fonts| fonts.has_glyphs(&FontId::proportional(14.0), text))
}

#[test]
fn the_window_stays_english_until_the_catalog_and_the_face_are_here() {
    let host = Arc::new(Catalog::default());
    let mut w = japanese_window(&host);
    assert!(wanted(&host, catalog()) > 0, "the window asks for the catalog");
    assert!(wanted(&host, face()) > 0, "and for the face with it");
    assert!(!draws(&w, HOME), "no face of the window draws the letters yet");
    answer(&host, catalog(), rows());
    w.step();
    w.rest();
    assert!(says(&w, "Home"), "the catalog alone is not shown: its letters would be boxes");
    assert!(!says(&w, HOME));
    answer(&host, face(), carried_japanese());
    for step in 0..6 {
        w.step();
        assert!(!says(&w, HOME) || draws(&w, HOME), "step {step}: the words are shown before the window can draw them");
    }
    assert!(says(&w, HOME), "the words are shown once both are here");
    assert!(draws(&w, HOME));
    assert!(w.ctx.fonts(|f| f.definitions().font_data.contains_key(JAPANESE)));
    let asked = (wanted(&host, catalog()), wanted(&host, face()));
    w.step();
    w.rest();
    assert_eq!((wanted(&host, catalog()), wanted(&host, face())), asked, "neither is asked for again");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_face_that_cannot_be_had_leaves_the_window_in_english_and_says_so() {
    let cases = [
        (
            Fetch::Failed("the translation could not be fetched (the server answered 404)".to_owned()),
            "the translation could not be fetched (the server answered 404)",
        ),
        (Fetch::Ready(Bytes::Static(b"<!DOCTYPE html>")), "the typeface file cannot be read"),
    ];
    for (answered, why) in cases {
        let host = Arc::new(Catalog::default());
        let mut w = japanese_window(&host);
        answer(&host, catalog(), rows());
        answer(&host, face(), answered);
        w.step();
        w.rest();
        assert!(says(&w, "Home"), "{why}");
        assert!(!says(&w, HOME), "{why}");
        assert!(says(&w, &format!("The translation could not be loaded ({why}). DiaCraft shows English.")));
        let asked = wanted(&host, face());
        w.step();
        w.rest();
        assert_eq!(wanted(&host, face()), asked, "{why}: a failed face is not asked for again");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// The revision of the drawing and the number of steps to undo.
fn history(w: &Window) -> (u64, usize) {
    let session = w.state().session();
    (session.revision(), session.history().map_or(0, |history| history.undo_len()))
}

#[test]
fn the_face_fetched_is_also_given_to_the_drawing_and_nothing_is_written_into_it() {
    let host = Arc::new(Catalog::default());
    let mut w = japanese_window(&host);
    assert!(measure_fonts_now().is_none(), "a window with no faces of the machine shares none");
    let before = history(&w);
    answer(&host, catalog(), rows());
    answer(&host, face(), carried_japanese());
    w.step();
    w.rest();
    let shared = measure_fonts_now().expect("the drawing has faces to be measured and drawn in");
    assert_eq!(shared.face_count(), FontDb::bundled().face_count() + 1, "the built-in faces and the fetched one");
    assert!(shared.covering(&['\u{30DB}']).is_some());
    assert_eq!(history(&w), before, "no change to the drawing and no undo step");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn an_english_window_asks_for_no_face() {
    let host = Arc::new(Catalog::default());
    let mut w = window_in(&host, "en", &["Jpan"]);
    w.rest();
    assert_eq!(wanted(&host, face()), 0);
    assert_eq!(wanted(&host, Asset::Face(HanFace::Chinese)), 0);
    assert_eq!(wanted(&host, catalog()), 0);
}

#[test]
fn a_german_window_asks_for_no_face() {
    let host = Arc::new(Catalog::default());
    let mut w = window_in(&host, "de", &["Latn"]);
    w.rest();
    assert!(wanted(&host, catalog()) > 0);
    assert_eq!(wanted(&host, face()), 0);
    assert_eq!(wanted(&host, Asset::Face(HanFace::Chinese)), 0);
}
