//! The ribbon's declaration files that the help scans read: the head file and every file of its folder.

use xtask::pages::help::keys::Keys;
use xtask::pages::help::ribbon_files::ribbon_files;

use crate::TempDir;

/// A tree with these files of the ribbon, each empty, under a folder made for the test.
fn tree(tag: &str, files: &[&str]) -> TempDir {
    let dir = TempDir::new(tag);
    for file in files {
        dir.write(&format!("crates/ui-egui/src/ribbon/{file}"), "");
    }
    dir
}

#[test]
fn the_reader_finds_the_head_file_and_every_file_of_the_folder() {
    let dir = tree("ribbon-files", &["spec.rs", "spec/ctl.rs", "spec/a_new_tab.rs", "spec/notes.txt"]);
    let found = ribbon_files(dir.path()).unwrap();
    let expected = ["spec.rs", "spec/a_new_tab.rs", "spec/ctl.rs"].map(|file| format!("crates/ui-egui/src/ribbon/{file}"));
    assert_eq!(found, expected);
}

#[test]
fn an_empty_or_missing_folder_is_refused_in_words() {
    let dir = tree("ribbon-empty", &["spec.rs"]);
    let missing = ribbon_files(dir.path()).unwrap_err();
    assert!(missing.contains("cannot read the folder crates/ui-egui/src/ribbon/spec"), "{missing}");
    std::fs::create_dir_all(dir.path().join("crates/ui-egui/src/ribbon/spec")).unwrap();
    let empty = ribbon_files(dir.path()).unwrap_err();
    assert!(empty.contains("crates/ui-egui/src/ribbon/spec has no `.rs` file"), "{empty}");
}

/// The keys of the window's source read the same as when the tables were one file: a Home control, and a control of the Developer tab.
#[test]
fn the_keys_of_the_real_tables_are_read_from_every_tab_file() {
    let keys = Keys::scan(&xtask::root()).unwrap();
    assert_eq!(keys.control("Copy").pc.as_deref(), Some("Ctrl+C"));
    assert_eq!(keys.control("DeveloperDrawingTools").pc.as_deref(), Some("Ctrl+8"));
}
