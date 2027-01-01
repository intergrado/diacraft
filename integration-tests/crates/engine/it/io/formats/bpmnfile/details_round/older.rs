//! A build that knows the settings of other programs and not the technical details opens a drawing that has both, changes it and saves it: every entry is there as it was.

use diacraft_container::xml::write_element;
use diacraft_doc::{Document, RawNode};
use diacraft_sheetxml::passthrough::to_tree;
use serde_json::json;

use super::whole;
use crate::draw::shapes::edit::doc;
use crate::io::formats::bpmnfile::details::{V1, shape_of};
use crate::io::formats::bpmnfile::settings::{NAMES, element, text};
use crate::io::formats::bpmnfile::settings_round::{drawing_of, exported, hold};
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The words of the details in an entry, each with one that no build knows: what is left to such a build is what it knows. It follows a `names` as every build does, for a save writes the
/// entries that one leads to, so that word stays.
const WORDS: [(&str, &str); 5] = [
    ("<details", "<unknown"),
    ("</details>", "</unknown>"),
    (r#" was=""#, r#" unknown-was=""#),
    (r#" beside=""#, r#" unknown-beside=""#),
    (r#" of="root""#, r#" of="unknown""#),
];

/// The entries of `doc`, one after the other.
fn entries(doc: &Document) -> String {
    let mut out = Vec::new();
    for node in &element(doc).unwrap().children {
        if let RawNode::Element(entry) = node {
            write_element(&mut out, &to_tree(entry)).unwrap();
        }
    }
    String::from_utf8(out).unwrap()
}

/// `entries` as such a build knows them.
fn as_unknown(entries: &str) -> String {
    WORDS.iter().fold(entries.to_owned(), |entries, (word, unknown)| {
        assert!(entries.contains(word), "{word}: {entries}");
        entries.replace(word, unknown)
    })
}

/// `entries` as this build knows them.
fn as_known(entries: &str) -> String {
    WORDS.iter().fold(entries.to_owned(), |entries, (word, unknown)| entries.replace(unknown, word))
}

/// Moves the task of V1.
fn move_the_task(s: &mut diacraft_engine::Session) {
    let task = shape_of(doc(s), 1, "T");
    run(s, "shape.move", json!({"page": 1, "ids": [task], "dx": 1, "dy": 0}));
}

#[test]
fn bpmndet_v21_a_build_that_knows_no_details_keeps_every_entry_byte_for_byte() {
    let known = entries(doc(&drawing_of(V1)));
    for name in NAMES {
        let dir = Dir::new();
        // What this build alone makes of the same steps. A line that is routed again may take another way in a drawing that was in another format.
        run(&mut drawing_of(V1), "file.save_as", json!({"path": dir.path(name), "force": true}));
        let mut direct = opened(&dir.path(name));
        move_the_task(&mut direct);
        run(&mut direct, "file.save", json!({}));
        let direct = whole(&mut opened(&dir.path(name)));
        assert!(direct.contains(">2027-03-01T08:00:00Z<"), "{name}: {direct}");

        let mut s = drawing_of(V1);
        hold(&mut s, &as_unknown(&known));
        run(&mut s, "file.save_as", json!({"path": dir.path(name), "force": true}));

        let mut older = opened(&dir.path(name));
        let held = text(doc(&older));
        assert_eq!(as_known(&entries(doc(&older))), known, "{name}");
        move_the_task(&mut older);
        let (file, _) = exported(&mut older);
        for detail in ["2027-03-01", "ty:Order", "Order paid", "example.com/ship"] {
            assert!(!file.contains(detail), "{name}: such a build knows nothing of {detail}: {file}");
        }
        run(&mut older, "file.save", json!({}));

        let mut again = opened(&dir.path(name));
        assert_eq!(text(doc(&again)), held, "{name}");
        let kept = as_known(&entries(doc(&again)));
        hold(&mut again, &kept);
        assert_eq!(whole(&mut again), direct, "{name}");
    }
}
