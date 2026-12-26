//! Help in the language of the window: a translated topic, the line above a topic that is English and the line under a translated one, the search in both
//! languages and a change of language. The help tree is one of the test's own, and German is taken to have Help by the test. Then tests that give the window a host of
//! assets, as the browser version has one, and at the end the Help that the program is built with, in each language it is translated into.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use diacraft_help::catalog::translate;
use diacraft_help::web_pack::web_pack;
use diacraft_help::{Block, Bundle, Parts, from_parts};
use diacraft_i18n::{Catalogs, install};
use diacraft_ui_egui::{Asset, AssetHost, Bytes, Fetch};
use egui::{Context, Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use super::help_pane::{click_on, drawn, help, open, rect_of};
use crate::edit::text::editing::{edit_window_with, key};
use crate::support::{Window, run_command};

const SIZE: [f32; 2] = [1280.0, 900.0];

/// The languages that the built-in Help is translated into.
const TRANSLATED: [&str; 4] = ["de", "es", "fr", "pt-br"];

/// The words of the line above a topic that is English, as the source has them.
const ENGLISH_LINE: &str = "This topic is in English. There is no translation yet.";

const HOME: &str = "---\nid: home\ntitle: Test help\nsummary: The home.\nkeywords: home\nunlisted: yes\nsite: no\n---\nThe test home.\n";
const WINDOW: &str = "---\nid: the-window\ntitle: The window\nsummary: The window.\nkeywords: window\nsite: no\n---\nThe window.\n";
const ONE: &str = "---\nid: one\ntitle: One\nsummary: About one.\nkeywords: groups\nsite: no\n---\nWrite to [Support](ctl:ContactUs) about groups.\n\n## Part two {#part}\n\nThe second part.\n";
const TWO: &str = "---\nid: two\ntitle: Two\nsummary: About two.\nkeywords: two\nsite: no\n---\nOnly English.\n";

const HOME_DE: &str = "title\tTest help\tTesthilfe\npara\tThe test home.\tDie Testseite.\n";
const WINDOW_DE: &str = "title\tThe window\tDas Fenster\n";
const ONE_DE: &str = "title\tOne\tEins\nkeywords\tgroups\tGruppen\npara\tWrite to [Support](ctl:ContactUs) about groups.\tSchreibe [Kundendienst](ctl:ContactUs) wegen Gruppen.\nheading\tPart two\tTeil zwei\npara\tThe second part.\tDer zweite Teil.\n";

// ------------------------------------------------------------------------------------------------ the browser version: one file for each language with Help

/// A host of the browser version's assets that answers by the name of the file, and keeps the names of the help files the window asked for.
#[derive(Default)]
struct Files {
    answers: Mutex<HashMap<&'static str, Fetch>>,
    wanted: Mutex<Vec<&'static str>>,
}

impl Files {
    fn answer(&self, key: &'static str, fetch: Fetch) {
        self.answers.lock().unwrap().insert(key, fetch);
    }

    fn asked(&self, key: &str) -> bool {
        self.wanted.lock().unwrap().contains(&key)
    }
}

impl AssetHost for Files {
    fn want(&self, _ctx: &Context, asset: Asset) {
        if asset.key().starts_with("help-") {
            self.wanted.lock().unwrap().push(asset.key());
        }
    }

    fn state(&self, asset: Asset) -> Fetch {
        if !asset.key().starts_with("help-") {
            return Fetch::Failed("not served by this test".to_owned());
        }
        self.answers.lock().unwrap().get(asset.key()).cloned().unwrap_or(Fetch::Waiting)
    }
}

pub(super) fn tree() -> Arc<Bundle> {
    Arc::new(from_parts(&Parts {
        topics: &[("home.md", HOME), ("the-window.md", WINDOW), ("one.md", ONE), ("two.md", TWO)],
        tips: "",
        map: "",
        sections: "",
        catalogs: &[("de", "home", HOME_DE), ("de", "the-window", WINDOW_DE), ("de", "one", ONE_DE)],
    }))
}

/// A window on the test's help tree, in English; `with_help` says German has Help.
fn window(with_help: bool) -> Window {
    edit_window_with(SIZE, |app| {
        let app = app.with_help_tree(tree());
        if with_help { app.with_help_languages(&["de"]) } else { app }
    })
}

fn german(w: &mut Window) {
    run_command(w, "window.displayLanguage", json!({"code": "de"}));
}

#[test]
fn f1_in_a_german_window_opens_the_german_topic() {
    let mut w = window(true);
    german(&mut w);
    key(&mut w, Key::F1, Modifiers::NONE);
    let topic = help(&w)["topic"].as_str().unwrap().to_owned();
    let title = match topic.as_str() {
        "home" => "Testhilfe",
        "the-window" => "Das Fenster",
        other => panic!("F1 opened `{other}`"),
    };
    assert_eq!(help(&w)["title"], title);
    assert_eq!(help(&w)["language"], "de");
    assert!(help(&w)["notFound"].is_null());
    assert!(!drawn(&w, "help.english"), "a translated topic has no line above it");
}

#[test]
fn a_topic_without_a_translation_says_so_in_the_windows_language() {
    let line_de = "Dieses Thema ist auf Englisch.";
    install(Catalogs::from_owned("de", &format!("\t{ENGLISH_LINE}\t{line_de}\n")));
    let mut w = window(true);
    german(&mut w);
    open(&mut w, json!({"topic": "two"}));
    assert_eq!(help(&w)["title"], "Two");
    assert_eq!(help(&w)["language"], "en");
    assert!(drawn(&w, "help.english"));
    w.get_by_label(line_de);
    assert!(!drawn(&w, "help.ai"), "an English topic has no line under it");
}

#[test]
fn a_language_without_help_shows_english_and_one_line() {
    let mut w = window(false);
    run_command(&mut w, "window.displayLanguage", json!({"code": "da"}));
    open(&mut w, json!({"topic": "one"}));
    assert_eq!(help(&w)["title"], "One");
    assert_eq!(help(&w)["language"], "en");
    assert!(drawn(&w, "help.english") && !drawn(&w, "help.ai"));
    let line = diacraft_i18n::text(ENGLISH_LINE);
    assert_ne!(line, ENGLISH_LINE, "the line itself is in the window's language");
    w.get_by_label(line);
    // In English there is no line.
    run_command(&mut w, "window.displayLanguage", json!({"code": "en"}));
    assert!(!drawn(&w, "help.english"));
}

#[test]
fn the_ai_line_stands_under_a_translated_topic_and_not_under_an_english_one() {
    let mut w = window(true);
    german(&mut w);
    open(&mut w, json!({"topic": "one"}));
    assert_eq!(help(&w)["title"], "Eins");
    assert!(drawn(&w, "help.ai") && !drawn(&w, "help.english"));
    assert!(rect_of(&w, "help.ai").top() > rect_of(&w, "help.heading.part").bottom(), "the line is at the end of the topic");
    open(&mut w, json!({"topic": "two"}));
    assert!(!drawn(&w, "help.ai") && drawn(&w, "help.english"));
}

#[test]
fn a_label_inside_a_translated_topic_is_the_windows_own_word() {
    let mut w = window(true);
    german(&mut w);
    open(&mut w, json!({"topic": "one"}));
    // The catalog's words for the link are not shown: the control's own label is.
    assert!(w.query_by_label("Kundendienst").is_none());
    w.get_by_label("Support kontaktieren");
}

#[test]
fn search_finds_a_topic_by_a_german_and_by_an_english_word() {
    let mut w = window(true);
    german(&mut w);
    for words in ["Gruppen", "groups", "Eins", "One"] {
        open(&mut w, json!({"search": words}));
        let found = help(&w)["results"].clone();
        assert!(found.as_array().is_some_and(|ids| ids.iter().any(|id| id == "one")), "`{words}` finds `one`: {found}");
    }
}

#[test]
fn a_change_of_language_keeps_the_topic_and_its_place() {
    let mut w = window(true);
    open(&mut w, json!({"topic": "one", "anchor": "part"}));
    let (before, history) = (rect_of(&w, "help.heading.part").top(), help(&w)["history"].clone());
    german(&mut w);
    assert_eq!(help(&w)["topic"], "one");
    assert_eq!(help(&w)["title"], "Eins");
    assert_eq!(help(&w)["history"], history, "the history holds ids and is not touched");
    assert!((rect_of(&w, "help.heading.part").top() - before).abs() < 40.0, "the heading stays where it was, give or take a line");
    click_on(&mut w, "help.back");
    assert_eq!(help(&w)["topic"], "home");
    assert_eq!(help(&w)["title"], "Testhilfe");
    run_command(&mut w, "window.displayLanguage", json!({"code": "en"}));
    assert_eq!(help(&w)["title"], "Test help");
}

/// A window of the browser version, in English; German has Help.
fn browser(files: &Arc<Files>) -> Window {
    let host: Arc<dyn AssetHost> = files.clone();
    edit_window_with(SIZE, |app| app.with_asset_host(host).with_help_languages(&["de"]))
}

/// The German help file of the test's tree, as the site makes it.
fn german_file() -> Fetch {
    Fetch::Ready(Bytes::Shared(Arc::from(web_pack(&tree(), "de").into_bytes())))
}

#[test]
fn help_in_german_asks_for_the_german_file_and_not_for_the_english_one() {
    let files = Arc::new(Files::default());
    let mut w = browser(&files);
    german(&mut w);
    open(&mut w, json!({}));
    assert!(files.asked("help-de") && !files.asked("help-en"));
    assert!(drawn(&w, "help.loading"));
}

#[test]
fn help_in_danish_asks_for_the_english_file() {
    let files = Arc::new(Files::default());
    let mut w = browser(&files);
    run_command(&mut w, "window.displayLanguage", json!({"code": "da"}));
    open(&mut w, json!({}));
    assert!(files.asked("help-en") && !files.asked("help-da"));
}

#[test]
fn a_translation_file_that_cannot_be_had_is_said_with_try_again() {
    let files = Arc::new(Files::default());
    files.answer("help-de", Fetch::Failed("the help could not be fetched (the server answered 404)".to_owned()));
    let mut w = browser(&files);
    german(&mut w);
    open(&mut w, json!({}));
    assert!(drawn(&w, "help.failed") && drawn(&w, "help.retry"));
    w.get_by_label_contains("the server answered 404");
    files.answer("help-de", german_file());
    click_on(&mut w, "help.retry");
    assert!(drawn(&w, "help.title"), "the second try works");
    assert_eq!(help(&w)["title"], "Testhilfe");
    assert!(!files.asked("help-en"), "the English file is not asked for in place of the German one");
}

#[test]
fn an_english_word_finds_a_topic_of_the_fetched_german_help() {
    let files = Arc::new(Files::default());
    files.answer("help-de", german_file());
    let mut w = browser(&files);
    german(&mut w);
    for words in ["groups", "One", "Gruppen", "Eins"] {
        open(&mut w, json!({"search": words}));
        let found = help(&w)["results"].clone();
        assert!(found.as_array().is_some_and(|ids| ids.iter().any(|id| id == "one")), "`{words}` finds `one`: {found}");
    }
    open(&mut w, json!({"topic": "one"}));
    assert_eq!(help(&w)["title"], "Eins");
    assert_eq!(help(&w)["language"], "de");
    assert!(drawn(&w, "help.ai") && !drawn(&w, "help.english"));
    open(&mut w, json!({"topic": "two"}));
    assert_eq!(help(&w)["language"], "en");
    assert!(drawn(&w, "help.english") && !drawn(&w, "help.ai"), "the file says which topics are still English");
}

// ------------------------------------------------------------------------------------------------ the Help the program is built with

#[test]
fn every_topic_of_the_four_languages_is_read_and_has_no_english_piece() {
    let help_tree = diacraft_help::embedded();
    let ids = help_tree.ids();
    assert!(ids.len() > 200, "the tree is there: {}", ids.len());
    for code in TRANSLATED {
        let mut w = edit_window_with(SIZE, |app| app);
        run_command(&mut w, "window.displayLanguage", json!({"code": code}));
        for &id in &ids {
            // The window reads the topic without a frame: its state says what the pane shows.
            w.state_mut().execute("window.help", &json!({"topic": id})).unwrap();
            assert_eq!(help(&w)["language"], code, "`{id}` is shown in English");
            let mut english = help_tree.topic(id).unwrap().clone();
            if id == "whats-new" {
                // The notes of the releases before this one may stay in English.
                let older = |(n, block): (usize, &Block)| matches!(block, Block::Heading { level: 2, .. }).then_some(n);
                let end = english.doc.blocks.iter().enumerate().filter_map(older).nth(1).unwrap();
                english.doc.blocks.truncate(end);
            }
            let read = translate(&english, help_tree.catalog(code, id).unwrap());
            assert_eq!(read.missing, 0, "{code}: pieces of `{id}` with no translation");
            assert!(read.skipped.is_empty(), "{code}: translations of `{id}` that are left out: {:?}", read.skipped);
            assert_eq!(help(&w)["title"], read.topic.header.title, "{code}: `{id}`");
        }
        open(&mut w, json!({"topic": "use-help"}));
        assert!(drawn(&w, "help.ai") && !drawn(&w, "help.english"), "{code}: the pane shows the topic as a translated one");
    }
}

#[test]
fn the_topics_the_program_makes_are_in_the_windows_language_and_no_line_says_otherwise() {
    let mut w = edit_window_with(SIZE, |app| app);
    // Danish has no Help, and the names of its keys and commands are Danish all the same.
    for code in ["de", "da"] {
        run_command(&mut w, "window.displayLanguage", json!({"code": code}));
        for id in diacraft_help::host::GENERATED_TOPICS {
            open(&mut w, json!({"topic": id}));
            assert_eq!(help(&w)["language"], code, "{id}");
            assert!(drawn(&w, "help.title") && !drawn(&w, "help.english"), "{code}: `{id}`");
        }
    }
    open(&mut w, json!({"topic": "use-help"}));
    assert!(drawn(&w, "help.english"), "a topic that is written has its line in Danish");
}
