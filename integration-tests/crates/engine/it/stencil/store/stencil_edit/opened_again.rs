//! **A `.vssx` that holds more of a master than the stencil does is saved after it is opened again.** The file gives the list of a class member rows, sizes and marks for other programs, which the opening takes
//! out: a save compares the file with what the file says, and not with the stencil as it was opened. Catches a stencil that can be opened and edited and never saved.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::prefs::MemoryStore;
use serde_json::{Value, json};

use crate::stencil::store::stencil_open::{Dir, open};
use crate::{blank_session, run};

/// A stencil file with a copy of the master Class, whose list is written for other programs too.
fn with_a_class(dir: &Dir) -> String {
    let path = dir.path("Teile.vssx");
    let mut s = blank_session();
    let id = run(&mut s, "stencil.new", json!({ "units": "metric" }))["id"].clone();
    run(&mut s, "master.copy_to", json!({ "from": "uml-class", "masters": ["Class"], "stencil": id }));
    run(&mut s, "stencil.save_as", json!({ "stencil": id, "path": path }));
    path
}

/// The names of the masters of the stencil `id` of `s`.
fn masters(s: &mut Session, id: &Value) -> Vec<String> {
    let listed = run(s, "stencil.list", json!({}));
    let stencil = listed["stencils"].as_array().unwrap().iter().find(|stencil| stencil["id"] == *id).unwrap();
    stencil["masters"].as_array().unwrap().iter().map(|master| master["name"].as_str().unwrap().to_owned()).collect()
}

#[test]
fn a_stencil_with_a_list_is_edited_and_saved_after_each_opening() {
    let dir = Dir::new();
    let path = with_a_class(&dir);
    let bytes = || std::fs::read(&path).unwrap();
    let edits: [(&str, Value, &[&str]); 3] = [
        ("master.rename", json!({ "master": "Class", "name": "Klasse" }), &["Klasse"]),
        ("master.copy_to", json!({ "from": "uml-class", "masters": ["Interface"] }), &["Klasse", "Interface"]),
        ("master.properties", json!({ "master": "Klasse", "prompt": "Ein Tipp" }), &["Klasse", "Interface"]),
    ];
    let edited = || {
        let mut s = blank_session();
        let id = open(&mut s, &path)["id"].clone();
        run(&mut s, "stencil.edit", json!({ "stencil": id }));
        (s, id)
    };
    for (command, mut params, names) in edits {
        // A session of its own: a save reads the file anew, and would hide what the next one finds.
        let (before, (mut other, unedited)) = (bytes(), edited());
        run(&mut other, "stencil.save", json!({ "stencil": unedited }));
        assert!(bytes() == before, "{command}: a save with no edit");
        let (mut s, id) = edited();
        params["stencil"] = id.clone();
        run(&mut s, command, params);
        let said = run(&mut s, "stencil.save", json!({ "stencil": id }));
        assert_eq!(said["checked"]["classes"], json!([]), "{command}: {said}");
        let mut again = blank_session();
        let opened = open(&mut again, &path)["id"].clone();
        assert_eq!(masters(&mut again, &opened), names, "{command}");
    }
}

#[test]
fn a_stencil_with_a_list_is_saved_as_another_after_an_opening() {
    let dir = Dir::new();
    let path = with_a_class(&dir);
    let mut s = blank_session();
    let id = open(&mut s, &path)["id"].clone();
    run(&mut s, "stencil.edit", json!({ "stencil": id }));
    run(&mut s, "master.rename", json!({ "stencil": id, "master": "Class", "name": "Klasse" }));
    run(&mut s, "stencil.save_as", json!({ "stencil": id, "path": dir.path("Andere.vssx") }));
    let mut again = blank_session();
    let opened = open(&mut again, &dir.path("Andere.vssx"))["id"].clone();
    assert_eq!(masters(&mut again, &opened), ["Klasse"]);
}

/// My Shapes reads its file anew for every master that is added.
#[test]
fn masters_are_added_to_a_vssx_of_my_shapes_that_holds_a_list() {
    let mut s = blank_session();
    s.set_my_shapes_store(Arc::new(MemoryStore::new()));
    for (master, to) in [("Class", json!({ "new": "Meine.vssx" })), ("Note", json!("Meine.vssx")), ("Interface", json!("Meine.vssx"))] {
        run(&mut s, "master.add_to_my_shapes", json!({ "stencil": "uml-class", "masters": [master], "to": to }));
    }
    let id = run(&mut s, "stencil.open", json!({ "my_shapes": "Meine.vssx" }))["id"].clone();
    assert_eq!(masters(&mut s, &id), ["Class", "Note", "Interface"]);
}
