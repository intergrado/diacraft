//! A dictionary added on the desktop is read beside the window's thread: the frames go on, the status bar says it, a second one is refused in words, and a
//! file that is no dictionary is refused in the words of the command. The read is held back by the test, which lets it go; no test looks at a time.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::proof::ProofingSetup;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use serde_json::json;

use crate::features::data::file_reads::{Held, until};
use crate::support::{Rest, TempDir, Window, fast_window, press, run_command};

const ADDING: &str = "Adding the dictionary...";

/// A session that keeps the person's dictionaries in `person`.
fn session(person: &Path) -> Session {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session.set_proofing(ProofingSetup { person_dictionaries: Some(person.to_path_buf()), ..Default::default() });
    session
}

/// A window with Options, Language open on a language that has no dictionary, whose chooser gives `chosen` and whose files `held` reads.
fn window(held: &Held, person: &Path, chosen: PathBuf) -> Window {
    let reader = held.clone();
    let app = DiacraftApp::new(session(person), None)
        .with_dictionary_picker(Arc::new(move || Some(chosen.clone())))
        .with_inline_pictures(bundled_drawer())
        .with_data_reader(move |work| reader.read(work));
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "language.editing", json!({"languages": ["cy-GB"]}));
    run_command(&mut w, "window.languagePreferences", json!({}));
    w
}

/// A Hunspell pair `cy_GB` in `dir`. → the `.dic`.
fn pair(dir: &TempDir) -> PathBuf {
    std::fs::write(dir.file("cy_GB.aff"), "SET UTF-8\n").unwrap();
    let words = dir.file("cy_GB.dic");
    std::fs::write(&words, "1\ncath\n").unwrap();
    words
}

fn held_files(person: &TempDir) -> usize {
    std::fs::read_dir(person.path()).unwrap().count()
}

fn notice(w: &Window) -> String {
    w.state().notice().unwrap_or_default().to_owned()
}

#[test]
fn a_dictionary_being_read_leaves_the_window_drawing_and_the_status_bar_says_so_until_it_is_in() {
    let (from, person) = (TempDir::new("pair-held"), TempDir::new("person-held"));
    let held = Held::default();
    let mut w = window(&held, person.path(), pair(&from));
    press(&mut w, "options.editing.dictionary");
    held.until_begun(&mut w, 1);
    assert_eq!(held.begun(), ["language.add_dictionary"]);
    assert_eq!(notice(&w), ADDING);
    assert_eq!(held_files(&person), 0, "nothing is installed while the files are read");

    press(&mut w, "options.editing.dictionary");
    assert!(notice(&w).starts_with(ADDING), "{}", notice(&w));
    assert!(notice(&w).contains("Another one cannot be added until it is in."), "{}", notice(&w));
    assert_eq!(held.begun().len(), 1, "a second one is not read");

    held.allow_all();
    let kept = person.file("cy_GB.dic");
    until(&mut w, "the dictionary is in", |_| kept.is_file());
    w.rest();
    assert!(person.file("cy_GB.aff").is_file());
    assert_eq!(w.state().notice(), None, "nothing is said once it is in");
    assert!(w.state().element("options.editing.dictionary").is_none(), "the language has one now");
}

#[test]
fn a_file_that_is_no_archive_is_refused_in_the_words_of_the_command() {
    let (from, person) = (TempDir::new("broken"), TempDir::new("person-broken"));
    let broken = from.file("broken.zip");
    std::fs::write(&broken, b"not a zip").unwrap();
    let said = session(person.path()).execute("language.add_dictionary", &json!({"file": broken.to_str().unwrap()})).unwrap_err().to_string();
    let held = Held::free();
    let mut w = window(&held, person.path(), broken);
    press(&mut w, "options.editing.dictionary");
    until(&mut w, "the refusal", |w| !notice(w).is_empty() && !notice(w).starts_with(ADDING));
    let reason = said.split_once(" failed: ").map_or(said.as_str(), |(_, reason)| reason);
    assert!(notice(&w).eq_ignore_ascii_case(&format!("{reason}.")), "the reason of the command, as a sentence: {:?} and {said:?}", notice(&w));
    assert_eq!(held_files(&person), 0);
}
