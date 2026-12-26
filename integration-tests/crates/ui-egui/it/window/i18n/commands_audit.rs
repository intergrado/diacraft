//! The names of commands, tips, undo steps and the frame of Help in the pseudo language, which marks every text it looks up, and search in the window's language and in
//! English. The topics Help shows are written topics and stay English here; the two the window writes are looked up.

use diacraft_i18n::{Catalogs, install};
use egui::Rect;
use serde_json::{Value, json};

use super::audit::{Audit, WIDE, away, escape, frames, judged, new_texts, painted, pseudo_window, words_of};
use crate::edit::text::editing::shape_ids;
use crate::support::{Rest, Window, move_to, run_command, window};

/// The rows of a German catalog that the searches need: a ribbon control, a command no control reaches and the menu it is in.
const GERMAN: &str = "ribbon\tBold\tFett\ncommand\tThird-Party Licenses\tLizenzen Dritter\ncommand\tFile\tDatei\n";

/// An audit that lets no tip and no "Learn more" through: both are looked up now.
fn audit() -> Audit {
    let mut audit = Audit::new();
    audit.descriptions.clear();
    audit.exempt.remove("Learn more");
    audit.exempt.extend(["paste", "Tab", "Delete", "Backspace", "PageUp", "PageDown", "Page Up", "Page Down"].map(str::to_owned));
    audit
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

/// Rests the pointer on the element `name` long enough for a tip, and judges what that draws.
fn judge_tip(w: &mut Window, audit: &mut Audit, name: &str) {
    away(w);
    let before = painted(w);
    let at = rect_of(w, name).center();
    move_to(w, at);
    frames(w, 10);
    let shown = new_texts(w, &before);
    assert!(!shown.is_empty(), "{name} drew no tip");
    audit.judge(&shown, &format!("tip of {name}"));
    away(w);
}

/// The texts of the Help pane: those right of and below its Back button.
fn pane_texts(w: &Window) -> Vec<String> {
    let back = rect_of(w, "help.back");
    words_of(painted(w).into_iter().filter(|(_, at)| at.x >= back.left() - 16.0 && at.y >= back.top() - 4.0).collect())
}

fn help(w: &mut Window, params: Value) {
    run_command(w, "window.help", params);
    frames(w, 4);
}

/// The titles and summaries of the written topics, which are translated with the topics, not with the window.
fn topic_words() -> Vec<String> {
    let topics = diacraft_help::embedded_topics().iter().filter_map(|(_, text)| diacraft_help::parse(text).ok());
    topics.flat_map(|parsed| [parsed.topic.header.title, parsed.topic.header.summary]).collect()
}

#[test]
fn the_search_the_command_list_the_rail_the_tips_and_the_frame_of_help_draw_no_word_outside_the_lookup() {
    let mut audit = audit();
    audit.exempt.extend(topic_words());
    let mut w = pseudo_window(WIDE);

    let before = painted(&w);
    w.state_mut().execute("window.search", &json!({"query": "paste"})).expect("window.search");
    frames(&mut w, 3);
    let found = new_texts(&w, &before);
    assert!(found.len() > 3, "the list of results: {found:?}");
    audit.judge(&found, "the results of a search");
    w.state_mut().execute("window.search", &json!({"close": true})).expect("window.search");
    escape(&mut w);

    help(&mut w, json!({"topic": "all-commands"}));
    audit.judge(&pane_texts(&w), "the list of all commands");
    help(&mut w, json!({"search": "zzqqzzqq"}));
    let nothing = pane_texts(&w);
    assert!(nothing.len() > 1, "the pane says that nothing matched: {nothing:?}");
    audit.judge(&nothing.into_iter().filter(|text| text != "zzqqzzqq").collect::<Vec<_>>(), "the frame of Help");
    help(&mut w, json!({"close": true}));

    judge_tip(&mut w, &mut audit, "ribbon.Home.Bold");
    let first = shape_ids(&w)[0];
    run_command(&mut w, "shape.move", json!({"ids": [first], "dx": 1.0, "dy": 0.0}));
    frames(&mut w, 2);
    judge_tip(&mut w, &mut audit, "qat.Undo");

    run_command(&mut w, "window.backstage", json!({"page": "Info"}));
    frames(&mut w, 4);
    let top = rect_of(&w, "backstage.back").top();
    let rail = words_of(painted(&w).into_iter().filter(|(_, at)| at.x < 92.0 && at.y >= top).collect());
    assert!(rail.len() > 8, "the rail of the File view: {rail:?}");
    audit.judge(&rail, "the rail of the File view");
    judged(audit);
}

/// The id and label of each row of the search box's list for `query`.
fn found(w: &mut Window, query: &str) -> Vec<(String, String, String)> {
    let answer = w.state_mut().execute("window.search", &json!({"query": query})).expect("window.search");
    let rows = answer["rows"].as_array().expect("rows").clone();
    let text = |row: &Value, key: &str| row[key].as_str().unwrap_or_default().to_owned();
    rows.iter().map(|row| (text(row, "id"), text(row, "label"), text(row, "place"))).collect()
}

fn row_of<'a>(rows: &'a [(String, String, String)], id: &str) -> Option<&'a (String, String, String)> {
    rows.iter().find(|(row, ..)| row == id)
}

fn german_window() -> Window {
    install(Catalogs::from_owned("de", GERMAN));
    let session = diacraft_testkit::fixtures::landscape_session();
    let mut w = window(diacraft_ui_egui::DiacraftApp::new(session, None), [1600.0, 900.0]);
    w.rest();
    w
}

#[test]
fn search_finds_a_command_by_its_german_and_by_its_english_name() {
    let mut w = german_window();
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    for query in ["Fett", "Bold"] {
        let rows = found(&mut w, query);
        assert_eq!(row_of(&rows, "Bold").map(|row| row.1.as_str()), Some("Fett"), "{query}: {rows:?}");
    }
    for query in ["Lizenzen", "Licences"] {
        let rows = found(&mut w, query);
        let licences = row_of(&rows, "app.licenses").unwrap_or_else(|| panic!("{query}: {rows:?}"));
        assert_eq!((licences.1.as_str(), licences.2.as_str()), ("Lizenzen Dritter", "Datei"), "{query}");
    }
}

/// The same words typed before and after a change of language give the results of the language shown.
#[test]
fn a_new_language_changes_the_search_at_once() {
    let mut w = german_window();
    assert!(row_of(&found(&mut w, "Fett"), "Bold").is_none(), "English has no Fett");
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    assert_eq!(row_of(&found(&mut w, "Fett"), "Bold").map(|row| row.1.clone()), Some("Fett".to_owned()));
    run_command(&mut w, "window.displayLanguage", json!({"code": "en"}));
    assert!(row_of(&found(&mut w, "Fett"), "Bold").is_none(), "English has no Fett again");
    assert_eq!(row_of(&found(&mut w, "Bold"), "Bold").map(|row| row.1.clone()), Some("Bold".to_owned()));
}
