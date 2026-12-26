//! The AutoCorrect window: its ten boxes, the replacement list of a language, the Exceptions window over it
//! and what OK sends.

use egui::accesskit::{Role, Toggled};
use egui::epaint::Shape;
use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Map, Value, json};

use crate::edit::text::editing::{edit_window, key, type_text};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, move_to, press, run_command};

/// The boxes of the AutoCorrect tab: the key of `autocorrect.options` and the words.
const FIRST_TAB: [(&str, &str); 5] = [
    ("two_initial_capitals", "Correct TWo INitial CApitals"),
    ("sentence_capitals", "Capitalize first letter of sentences"),
    ("day_names", "Capitalize names of days"),
    ("caps_lock", "Correct accidental use of cAPS LOCK key"),
    ("replace_text", "Replace text as you type"),
];

/// The boxes of the AutoFormat As You Type tab.
const SECOND_TAB: [(&str, &str); 5] = [
    ("smart_quotes", "\"Straight quotes\" with \u{201c}smart quotes\u{201d}"),
    ("fractions", "Fractions (1/2) with fraction character"),
    ("ordinals", "Ordinals (1st) with superscript"),
    ("dashes", "Hyphens (--) with dash"),
    ("arrows_and_faces", "Faces :-) and arrows ==> with special symbols"),
];

/// A window with the AutoCorrect window open on its first tab.
fn open() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "window.autoCorrectOptions", json!({}));
    w
}

/// What the window state says of the AutoCorrect window: null while it is closed.
fn state(w: &Window) -> Value {
    w.state().window_state()["autoCorrectDialog"].clone()
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// Presses the control `name`, which can be used.
fn pick(w: &mut Window, name: &str) {
    assert!(enabled(w, name), "{name} is greyed");
    press(w, name);
    w.rest();
}

/// Puts `text` in the box `name`, in place of what it holds.
fn fill(w: &mut Window, name: &str, text: &str) {
    pick(w, name);
    key(w, Key::A, ctrl());
    type_text(w, text);
}

/// Whether the row that says `words` is on the screen.
fn shows(w: &Window, words: &str) -> bool {
    w.query_by_label(words).is_some()
}

/// Whether the box whose words are `label` is ticked.
fn ticked(w: &Window, label: &str) -> bool {
    w.get_by_role_and_label(Role::CheckBox, label).accesskit_node().toggled() == Some(Toggled::True)
}

/// What the box `label` of typed text holds.
fn held(w: &Window, label: &str) -> String {
    w.get_by_role_and_label(Role::TextInput, label).value().unwrap_or_default()
}

/// The AutoCorrect commands that changed something: the reads the window makes to show the lists are left out.
fn sent(w: &Window) -> Vec<(String, Value)> {
    w.state().session().journal().iter().filter(|(id, params)| id.starts_with("autocorrect.") && !reads(id, params)).cloned().collect()
}

/// Whether the call only read the settings.
fn reads(id: &str, params: &Value) -> bool {
    match id {
        "autocorrect.options" => params.as_object().is_none_or(Map::is_empty),
        "autocorrect.exceptions" => params.get("add").is_none() && params.get("remove").is_none(),
        _ => false,
    }
}

fn command(id: &str, params: Value) -> (String, Value) {
    (id.to_owned(), params)
}

#[test]
fn the_ten_boxes_carry_their_words_and_are_ticked_at_first() {
    let mut w = open();
    assert_eq!(state(&w)["tab"], "autocorrect");
    for (switch, label) in FIRST_TAB {
        assert!(w.state().element(&format!("autocorrect.box.{switch}")).is_some(), "{switch}");
        assert!(ticked(&w, label), "{label}");
    }
    pick(&mut w, "autocorrect.tab.autoformat");
    assert_eq!(state(&w)["tab"], "autoformat");
    for (switch, label) in SECOND_TAB {
        assert!(w.state().element(&format!("autocorrect.box.{switch}")).is_some(), "{switch}");
        assert!(ticked(&w, label), "{label}");
    }
}

#[test]
fn a_box_cleared_and_ok_sends_one_change_of_that_key() {
    let mut w = open();
    pick(&mut w, "autocorrect.box.day_names");
    assert!(!ticked(&w, "Capitalize names of days"));
    assert!(sent(&w).is_empty(), "nothing is sent before OK");
    pick(&mut w, "autocorrect.ok");
    assert!(state(&w).is_null(), "OK closes the window");
    assert_eq!(sent(&w), [command("autocorrect.options", json!({"day_names": false}))]);
    run_command(&mut w, "window.autoCorrectOptions", json!({}));
    assert!(!ticked(&w, "Capitalize names of days"), "the window opens as the setting stands");
}

#[test]
fn a_box_of_the_second_tab_is_sent_with_the_others_of_the_first() {
    let mut w = open();
    pick(&mut w, "autocorrect.box.caps_lock");
    pick(&mut w, "autocorrect.tab.autoformat");
    pick(&mut w, "autocorrect.box.dashes");
    pick(&mut w, "autocorrect.ok");
    assert_eq!(sent(&w), [command("autocorrect.options", json!({"caps_lock": false, "dashes": false}))]);
}

#[test]
fn cancel_and_escape_send_nothing() {
    let mut w = open();
    pick(&mut w, "autocorrect.box.day_names");
    fill(&mut w, "autocorrect.replace", "zzq");
    fill(&mut w, "autocorrect.with", "zz top");
    pick(&mut w, "autocorrect.add");
    pick(&mut w, "autocorrect.exceptions");
    fill(&mut w, "autocorrect.exceptions.word", "Zq.");
    pick(&mut w, "autocorrect.exceptions.add");
    pick(&mut w, "autocorrect.exceptions.ok");
    pick(&mut w, "autocorrect.cancel");
    assert!(state(&w).is_null());
    assert!(sent(&w).is_empty(), "{:?}", sent(&w));
    run_command(&mut w, "window.autoCorrectOptions", json!({}));
    assert!(ticked(&w, "Capitalize names of days"));
    pick(&mut w, "autocorrect.box.day_names");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(state(&w).is_null(), "Escape is Cancel");
    assert!(sent(&w).is_empty(), "{:?}", sent(&w));
}

#[test]
fn a_pair_added_stands_in_the_list_after_ok_too() {
    let mut w = open();
    fill(&mut w, "autocorrect.replace", "zzq");
    fill(&mut w, "autocorrect.with", "zz top");
    pick(&mut w, "autocorrect.add");
    assert!(shows(&w, "zzq is replaced with zz top"), "the pair is in the list");
    assert!(sent(&w).is_empty(), "nothing is sent before OK");
    pick(&mut w, "autocorrect.ok");
    assert_eq!(sent(&w), [command("autocorrect.set_entry", json!({"language": "en", "typed": "zzq", "replacement": "zz top"}))]);
    run_command(&mut w, "window.autoCorrectOptions", json!({}));
    fill(&mut w, "autocorrect.replace", "zzq");
    assert!(shows(&w, "zzq is replaced with zz top"), "typing an entry of the list shows its row");
}

#[test]
fn a_pair_of_diacrafts_own_list_is_picked_and_deleted() {
    let mut w = open();
    pick(&mut w, "autocorrect.row.0");
    let typed = held(&w, "Replace");
    assert!(!typed.is_empty(), "a click on a pair puts it in the two boxes");
    assert!(!held(&w, "With").is_empty());
    pick(&mut w, "autocorrect.delete");
    pick(&mut w, "autocorrect.ok");
    assert_eq!(sent(&w), [command("autocorrect.remove_entry", json!({"language": "en", "typed": typed}))]);
    let listed = w.state_mut().execute("autocorrect.entries", &json!({"language": "en"})).unwrap();
    assert!(listed["entries"].as_array().unwrap().iter().all(|entry| entry["typed"] != typed.as_str()), "{listed}");
}

#[test]
fn the_button_reads_replace_for_a_typed_text_in_the_list() {
    let mut w = open();
    assert!(w.query_by_role_and_label(Role::Button, "Add").is_some());
    assert!(!enabled(&w, "autocorrect.add"), "there is nothing to add");
    assert!(!enabled(&w, "autocorrect.delete"), "there is nothing to delete");
    fill(&mut w, "autocorrect.replace", "teh");
    assert!(w.query_by_role_and_label(Role::Button, "Replace").is_some(), "teh is in the list");
    assert!(enabled(&w, "autocorrect.delete"));
    fill(&mut w, "autocorrect.with", "then");
    pick(&mut w, "autocorrect.add");
    assert!(shows(&w, "teh is replaced with then"), "the pair is replaced");
    fill(&mut w, "autocorrect.replace", "tehh");
    assert!(w.query_by_role_and_label(Role::Button, "Add").is_some());
}

#[test]
fn enter_in_with_presses_add_and_keeps_the_window() {
    let mut w = open();
    fill(&mut w, "autocorrect.replace", "zzq");
    fill(&mut w, "autocorrect.with", "zz top");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(!state(&w).is_null(), "Enter in With is Add, not OK");
    assert!(shows(&w, "zzq is replaced with zz top"));
}

#[test]
fn delete_on_a_pair_presses_delete() {
    let mut w = open();
    pick(&mut w, "autocorrect.row.0");
    let typed = held(&w, "Replace");
    key(&mut w, Key::Delete, Modifiers::NONE);
    pick(&mut w, "autocorrect.ok");
    assert_eq!(sent(&w), [command("autocorrect.remove_entry", json!({"language": "en", "typed": typed}))]);
}

#[test]
fn the_language_list_picks_the_list_and_ok_sends_the_changes_of_each() {
    let mut w = edit_window([1280.0, 900.0]);
    w.state_mut().execute("autocorrect.set_entry", &json!({"language": "de", "typed": "zzq", "replacement": "zz"})).unwrap();
    run_command(&mut w, "window.autoCorrectOptions", json!({}));
    assert_eq!(state(&w)["language"], "en", "the drawing's language");
    pick(&mut w, "autocorrect.language");
    w.get_by_label("German").click();
    w.rest();
    assert_eq!(state(&w)["language"], "de");
    assert!(shows(&w, "zzq is replaced with zz"));
    fill(&mut w, "autocorrect.replace", "aaq");
    fill(&mut w, "autocorrect.with", "a");
    pick(&mut w, "autocorrect.add");
    pick(&mut w, "autocorrect.language");
    w.get_by_label("English").click();
    w.rest();
    assert_eq!(held(&w, "Replace"), "", "the boxes are of one language");
    fill(&mut w, "autocorrect.replace", "bbq");
    fill(&mut w, "autocorrect.with", "b");
    pick(&mut w, "autocorrect.add");
    pick(&mut w, "autocorrect.ok");
    let added = |language: &str, typed: &str, replacement: &str| {
        command("autocorrect.set_entry", json!({"language": language, "typed": typed, "replacement": replacement}))
    };
    // The first is the call above that made the German list.
    assert_eq!(sent(&w), [added("de", "zzq", "zz"), added("de", "aaq", "a"), added("en", "bbq", "b")]);
}

#[test]
fn a_list_that_cannot_be_read_is_told_and_takes_no_change() {
    use diacraft_engine::AutoCorrectSetup;
    use diacraft_engine::proof::ProofingSetup;
    let mut session = diacraft_testkit::fixtures::landscape_session();
    let autocorrect = AutoCorrectSetup { lists: vec![("en".to_owned(), b"a row with no tab".to_vec())], ..AutoCorrectSetup::default() };
    session.set_proofing(ProofingSetup { autocorrect, ..ProofingSetup::default() });
    let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = crate::support::fast_window(app, [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "window.autoCorrectOptions", json!({}));
    assert!(w.query_by_label_contains("line 1").is_some(), "the window says why");
    fill(&mut w, "autocorrect.replace", "aaq");
    fill(&mut w, "autocorrect.with", "a");
    assert!(!enabled(&w, "autocorrect.add"), "a list that cannot be read is not written over");
}

#[test]
fn the_exceptions_window_stands_over_the_first_and_escape_closes_it_alone() {
    let mut w = open();
    pick(&mut w, "autocorrect.exceptions");
    assert_eq!(state(&w)["exceptions"], "first-letter");
    pick(&mut w, "autocorrect.exceptions.tab.initial-caps");
    assert_eq!(state(&w)["exceptions"], "initial-caps");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(state(&w)["exceptions"], Value::Null);
    assert_eq!(state(&w)["tab"], "autocorrect", "the first window stays");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(state(&w).is_null());
}

#[test]
fn the_exceptions_window_adds_and_removes_words_of_both_lists() {
    let mut w = open();
    pick(&mut w, "autocorrect.exceptions");
    assert!(!enabled(&w, "autocorrect.exceptions.add"), "there is nothing to add");
    fill(&mut w, "autocorrect.exceptions.word", "Zq.");
    pick(&mut w, "autocorrect.exceptions.add");
    pick(&mut w, "autocorrect.exceptions.tab.initial-caps");
    fill(&mut w, "autocorrect.exceptions.word", "XKcd");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(state(&w)["exceptions"], "initial-caps", "Enter in the box is Add, not OK");
    pick(&mut w, "autocorrect.exceptions.ok");
    assert!(sent(&w).is_empty(), "the first window sends what it is told");
    pick(&mut w, "autocorrect.ok");
    let added = |list: &str, word: &str| command("autocorrect.exceptions", json!({"list": list, "add": word}));
    assert_eq!(sent(&w), [added("first_letter", "Zq."), added("initial_caps", "XKcd")]);
    run_command(&mut w, "window.autoCorrectOptions", json!({}));
    pick(&mut w, "autocorrect.exceptions");
    fill(&mut w, "autocorrect.exceptions.word", "e.g.");
    assert!(!enabled(&w, "autocorrect.exceptions.delete"), "DiaCraft's own entries stay");
    assert!(!enabled(&w, "autocorrect.exceptions.add"), "it is on the list already");
    fill(&mut w, "autocorrect.exceptions.word", "Zq.");
    pick(&mut w, "autocorrect.exceptions.delete");
    pick(&mut w, "autocorrect.exceptions.ok");
    pick(&mut w, "autocorrect.ok");
    assert_eq!(sent(&w).last(), Some(&command("autocorrect.exceptions", json!({"list": "first_letter", "remove": "Zq."}))));
    let lists = w.state_mut().execute("autocorrect.exceptions", &json!({"list": "first_letter"})).unwrap();
    assert_eq!(lists["own"], json!({"first_letter": [], "initial_caps": ["XKcd"]}));
}

#[test]
fn cancel_in_the_exceptions_window_drops_its_words() {
    let mut w = open();
    pick(&mut w, "autocorrect.exceptions");
    fill(&mut w, "autocorrect.exceptions.word", "Zq.");
    pick(&mut w, "autocorrect.exceptions.add");
    pick(&mut w, "autocorrect.exceptions.cancel");
    pick(&mut w, "autocorrect.ok");
    assert!(sent(&w).is_empty(), "{:?}", sent(&w));
}

#[test]
fn the_command_opens_a_tab_and_closes_the_window() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "window.autoCorrectOptions", json!({"tab": "autoformat"}));
    assert_eq!(state(&w)["tab"], "autoformat");
    run_command(&mut w, "window.autoCorrectOptions", json!({"tab": "autocorrect"}));
    assert_eq!(state(&w)["tab"], "autocorrect", "an open window goes to the tab asked for");
    run_command(&mut w, "window.autoCorrectOptions", json!({"close": true}));
    assert!(state(&w).is_null());
    let refused = w.state_mut().execute("window.autoCorrectOptions", &json!({"tab": "math"})).unwrap_err().to_string();
    assert!(refused.contains("autocorrect or autoformat"), "{refused}");
    assert!(state(&w).is_null());
}

/// The words the last frame painted.
fn painted(w: &Window) -> String {
    fn open(shape: &Shape, into: &mut String) {
        match shape {
            Shape::Vec(inner) => inner.iter().for_each(|s| open(s, into)),
            Shape::Text(t) => {
                into.push_str(t.galley.text());
                into.push('\n');
            }
            _ => {}
        }
    }
    let mut words = String::new();
    w.output().shapes.iter().for_each(|clipped| open(&clipped.shape, &mut words));
    words
}

#[test]
fn the_options_page_opens_the_window_over_itself() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "window.proofingOptions", json!({}));
    pick(&mut w, "options.proofing.autocorrect");
    assert_eq!(state(&w)["tab"], "autocorrect");
    assert_eq!(w.state().options_dialog_tab(), Some("Proofing"), "the window stands over Options");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(state(&w).is_null());
    assert_eq!(w.state().options_dialog_tab(), Some("Proofing"), "Escape closed the front window only");
}

#[test]
fn no_words_of_the_proofing_page_name_a_release() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "window.proofingOptions", json!({}));
    let grammar = w.state().element("options.proofing.grammar").expect("drawn").rect.center();
    move_to(&mut w, grammar);
    for _ in 0..90 {
        w.step();
    }
    let words = painted(&w);
    assert!(words.contains("DiaCraft has no grammar check yet."), "{words}");
    assert!(!words.contains("0.3.") && !words.contains("later release"), "{words}");
}

#[test]
fn search_finds_the_window_by_its_words() {
    let mut w = edit_window([1280.0, 900.0]);
    for words in ["autocorrect", "auto correct", "replace text", "smart quotes"] {
        let answer = w.state_mut().execute("window.search", &json!({ "query": words })).unwrap();
        w.rest();
        let rows = answer["rows"].as_array().unwrap();
        assert!(rows.iter().any(|row| row["id"] == "window.autoCorrectOptions"), "{words}: {rows:?}");
    }
}

/// Pictures of both tabs and of the Exceptions window, light and dark, at 100 % and 150 %, written to the folder `AUTOCORRECT_DUMP` names, for a person to look at.
/// Not a test of anything.
#[test]
#[ignore = "writes pictures of the AutoCorrect window to AUTOCORRECT_DUMP, for a person to look at"]
fn a_look_at_the_auto_correct_window() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("AUTOCORRECT_DUMP").expect("AUTOCORRECT_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        for scale in [1.0_f32, 1.5] {
            let textures = Textures::default();
            let session = diacraft_testkit::fixtures::landscape_session();
            let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
            let mut w: Window = egui_kittest::Harness::builder()
                .with_size(egui::Vec2::new(1000.0, 720.0))
                .with_pixels_per_point(scale)
                .with_step_dt(1.0 / 60.0)
                .renderer(textures.clone())
                .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
            w.rest();
            run_command(&mut w, "window.theme", json!({ "theme": theme }));
            run_command(&mut w, "window.autoCorrectOptions", json!({}));
            let name = |view: &str| dir.join(format!("{theme}-{}-{view}.png", (scale * 100.0) as u32));
            save_png(&name("autocorrect"), paint(&w, &textures));
            run_command(&mut w, "window.autoCorrectOptions", json!({"tab": "autoformat"}));
            save_png(&name("autoformat"), paint(&w, &textures));
            run_command(&mut w, "window.autoCorrectOptions", json!({"tab": "autocorrect"}));
            press(&mut w, "autocorrect.exceptions");
            w.rest();
            save_png(&name("exceptions"), paint(&w, &textures));
        }
    }
}
