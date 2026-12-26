//! A line of the window's allowlist quotes a line of a file of the window: it may hold the names that the file may hold there, and no other.

use xtask::release::brands::{PRODUCT_USES, scan_text};

const LIST: &str = "i18n/app/lint-allow/file.txt";

/// The uses of the names in the files of the types of file.
fn kind_uses() -> Vec<(&'static str, &'static str)> {
    let kinds = |file: &str| file.starts_with("crates/ui-egui/src/files/") && file.ends_with("kinds.rs");
    let uses: Vec<_> = PRODUCT_USES.iter().copied().filter(|(file, _)| kinds(file)).collect();
    assert!(!uses.is_empty(), "the types of file name a program");
    uses
}

#[test]
fn a_quoted_line_that_is_an_allowed_use_of_its_file_is_no_finding() {
    for (file, text) in kind_uses() {
        let line = format!("{file} :: {text}\n");
        assert!(scan_text(LIST, &line).is_empty(), "{line}");
        // Only a line of the window's allowlist quotes a line: the same words in another list of the window's words are a finding.
        assert!(!scan_text("i18n/app/not-yet/file.txt", &line).is_empty(), "{line}");
    }
}

#[test]
fn a_quoted_line_that_is_no_allowed_use_of_its_file_is_a_finding() {
    for (file, text) in kind_uses() {
        // The same words quoted from a file that holds no such use.
        let elsewhere = format!("crates/ui-egui/src/files/save.rs :: {text}\n");
        assert!(!scan_text(LIST, &elsewhere).is_empty(), "{elsewhere}");
        // The program's name in other words of the same file.
        let name = text.split(' ').next().unwrap();
        let other = format!("{file} :: {name} of my own\n");
        assert!(!scan_text(LIST, &other).is_empty(), "{other}");
        // A line that quotes no file.
        let bare = format!("{text}\n");
        assert!(!scan_text(LIST, &bare).is_empty(), "{bare}");
    }
}
