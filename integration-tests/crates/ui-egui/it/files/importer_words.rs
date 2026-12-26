//! A file that an importer of a text does not take shows the importer's words in the language of the window, and never that the file is damaged: the window reads the kind
//! of refusal that the engine gives, and not the English words.

use std::sync::Arc;

use diacraft_i18n::{Catalogs, install};
use egui::Key;
use serde_json::json;

use crate::edit::text::editing::{edit_window_with, key};
use crate::files::fixture;
use crate::files::saving::ctrl;
use crate::support::{Rest, TempDir, run_command};

const GERMAN: &str = "@msg\t{name} is a Mermaid {word} diagram. DiaCraft opens Mermaid flowcharts, sequence diagrams and class diagrams.\t\
    {name} ist ein Mermaid-Diagramm der Art {word}. DiaCraft öffnet Flussdiagramme, Sequenz- und Klassendiagramme.\n";

#[test]
fn a_refused_mermaid_file_is_told_in_german_and_is_not_called_damaged() {
    let catalogs = install(Catalogs::from_owned("de", GERMAN));
    assert!(catalogs.problems().is_empty(), "{:?}", catalogs.problems());
    let dir = TempDir::new("importer-words");
    let path = fixture::write(dir.path(), "plan.mmd", b"pie\n\"a\": 1\n");
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_file_picker(Arc::new(move || Some(path.clone()))));
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    w.rest();
    key(&mut w, Key::F12, ctrl());
    w.rest();
    let said = w.state().open_error().expect("the window says why").to_owned();
    assert!(said.starts_with("plan.mmd ist ein Mermaid-Diagramm der Art pie. DiaCraft öffnet"), "{said}");
    assert!(!said.contains("damaged"), "{said}");
}
