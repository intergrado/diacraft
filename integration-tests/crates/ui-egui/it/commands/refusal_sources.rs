//! A person reads a refusal without the name of a command (`commands/refusal.rs`): the window's sources make no error into text with `to_string` on the way to a notice, a
//! dialog or a function's `Err`, but for the places listed here.

use std::path::Path;

/// The names an error goes by in the window's sources.
const ERROR_NAMES: &[&str] = &["e", "err", "error", "why", "refusal", "problem", "failure"];

/// The files that make an error into text, each with how many such lines it has and why none of them is a refusal a person reads with a command's name in it.
const LEFT: &[(&str, usize, &str)] = &[
    ("backstage/print.rs", 1, "the print plan's refusal, which names no command and is looked up where a person reads it"),
    ("backstage/startup_wizard.rs", 1, "the system's error of a thread that could not start"),
    ("files/file_open.rs", 1, "a program is answered"),
    ("files/recovery.rs", 4, "the system's and the file rules' errors of the recovery copies"),
    ("files/recovery/kept_questions.rs", 1, "the system's error of a kept version that could not be taken away"),
    ("files/save/close.rs", 1, "a program is answered"),
    ("host/control.rs", 2, "a program is answered"),
    ("host/stencil_host.rs", 1, "the stencil store's failure, which names no command"),
    ("host/system_bin.rs", 1, "the file rules' refusal, which names no command"),
    ("host/system_clipboard/label_text.rs", 2, "the system clipboard's errors"),
    ("host/system_clipboard/offer.rs", 3, "the system clipboard's and the fragment's errors"),
    ("host/system_clipboard/picture.rs", 1, "why a picture was not made, which names no command"),
    ("host/system_clipboard/special.rs", 1, "the system clipboard's error"),
    ("host/system_clipboard/window.rs", 1, "why the system clipboard did not take a format"),
    ("state/drawings/open_command.rs", 1, "a program is answered"),
    ("window/proof/dictionaries_dialog.rs", 1, "the refusal of the window's command, whose names are taken off where a person reads it"),
    ("window/proof/language_dialog.rs", 1, "the refusal of the window's command, whose names are taken off where a person reads it"),
    ("window/proof/spelling_dialog.rs", 1, "a program is answered, and the dialog takes the names off"),
];

/// Every `.rs` file under `dir`, with its path from `root` and its text.
fn sources(root: &Path, dir: &Path, found: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(root, &path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let name = path.strip_prefix(root).unwrap().display().to_string().replace('\\', "/");
            found.push((name, std::fs::read_to_string(&path).unwrap()));
        }
    }
}

/// Whether `before`, the code in front of a `.to_string()`, ends with an error that goes into a notice, into a `Some` or out of a closure.
fn gives_an_error(before: &str) -> bool {
    let start = before.char_indices().rev().find(|(_, c)| !(c.is_ascii_alphanumeric() || *c == '_')).map_or(0, |(at, c)| at + c.len_utf8());
    let (lead, name) = before.split_at(start);
    ERROR_NAMES.contains(&name) && (lead.ends_with("set_notice(&") || lead.ends_with("Some(") || lead.ends_with("| "))
}

/// The lines of `text` that make an error into text that way, each with its number.
fn made_into_text(text: &str) -> Vec<(usize, String)> {
    let made = |line: &str| {
        let code = line.split("//").next().unwrap_or_default();
        code.contains("map_err(ToString::to_string)") || code.match_indices(".to_string()").any(|(at, _)| gives_an_error(&code[..at]))
    };
    text.lines().enumerate().filter(|(_, line)| made(line)).map(|(n, line)| (n + 1, line.trim().to_owned())).collect()
}

#[test]
fn the_scan_finds_the_ways_an_error_is_made_into_text() {
    let text = "self.set_notice(&e.to_string());\nd.error = Some(error.to_string());\nrun().map_err(|why| why.to_string())?;\nlet name = Some(file.to_string());\n// set_notice(&e.to_string())";
    assert_eq!(made_into_text(text).iter().map(|(n, _)| *n).collect::<Vec<_>>(), [1, 2, 3]);
}

#[test]
fn no_error_is_made_into_text_for_a_person_but_where_listed() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&root, &root, &mut files);
    // The scan must see the interface's files, or a moved folder would make it pass by finding nothing.
    for expected in ["lib.rs", "window/notice.rs", "commands/refusal.rs"] {
        assert!(files.iter().any(|(path, _)| path == expected), "{expected} is not among the {} scanned files", files.len());
    }
    let mut wrong = Vec::new();
    for (path, text) in &files {
        let found = made_into_text(text);
        let left = LEFT.iter().find(|(file, _, _)| file == path).map_or(0, |(_, lines, _)| *lines);
        if found.len() != left {
            wrong.push(format!("{path}: {} lines, {left} listed: {found:#?}", found.len()));
        }
    }
    for (file, _, why) in LEFT {
        assert!(files.iter().any(|(path, _)| path == file), "{file} ({why}) is gone: take its row out");
    }
    assert!(wrong.is_empty(), "say a refusal with `say_failure` or `commands::refusal`, or list the place with its reason: {wrong:#?}");
}
