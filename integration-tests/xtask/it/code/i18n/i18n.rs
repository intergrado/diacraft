//! `cargo xtask i18n`: the literals a source scanner sees, the rows of the list, and the check that the ribbon's words go through the lookup.

use diacraft_i18n::{CATALOG_ASSETS, Catalogs};
use xtask::code::i18n::areas::{Lists, lines};
use xtask::code::i18n::extract::{self, Rows};
use xtask::code::i18n::source::{literals, test_modules};
use xtask::code::i18n::{self, cli, lint};

const RIBBON: &str = "crates/ui-egui/src/ribbon/example.rs";
const NEW_WINDOW: &str = "crates/ui-egui/src/new_window.rs";
const FIND: &str = "crates/ui-egui/src/dialogs/find.rs";

fn source(path: &str, text: &str) -> Vec<(String, String)> {
    vec![(path.to_owned(), text.to_owned())]
}

fn keys(rows: &Rows) -> Vec<(&str, &str)> {
    rows.keys().map(|(c, e)| (c.as_str(), e.as_str())).collect()
}

/// The lists as the two folders hold them: an allowlist of the ribbon and the dialogs' places not done yet.
fn lists(allow: &str, not_yet: &str) -> Lists {
    Lists { allow: lines("i18n/app/lint-allow/ribbon.txt", allow), not_yet: lines("i18n/app/not-yet/dialogs.txt", not_yet) }
}

fn problems(text: &str, allow: &str) -> Vec<String> {
    lint::problems(&source(RIBBON, text), &lists(allow, ""))
}

#[test]
fn a_literal_is_seen_with_its_call_argument_and_field() {
    let found = literals(r#"fn f() { c("Paste", 1).g(n_!("Paste all")); Tab { label: "Home", key: "H" }; }"#);
    let at = |text: &str| found.iter().find(|l| l.text == text).map(|l| (l.callee().to_owned(), l.call().map(|c| c.arg), l.field.clone()));
    assert_eq!(at("Paste"), Some(("c".to_owned(), Some(0), None)));
    assert_eq!(at("Paste all"), Some(("n_!".to_owned(), Some(0), None)));
    assert_eq!(at("Home"), Some(("Tab".to_owned(), Some(0), Some("label".to_owned()))));
    assert_eq!(at("H"), Some(("Tab".to_owned(), Some(1), Some("key".to_owned()))));
}

#[test]
fn comments_characters_raw_strings_and_test_code_are_read_as_rust_reads_them() {
    let text = r##"
        // "a comment" 'c'
        /* "a block" /* nested */ "still a comment" */
        const A: char = '"';
        const B: &str = r#"{"op":"x"}"#;
        const C: &str = "a \"quoted\" word\n\u{2026}";
        #[cfg(test)]
        const D: &str = "a test constant";
        #[cfg(test)]
        mod tests {
            fn t() { assert_eq!("inside a test", "x"); }
        }
        const E: &str = "after the tests";
    "##;
    let found: Vec<String> = literals(text).into_iter().map(|l| l.text).collect();
    assert_eq!(found, [r#"{"op":"x"}"#, "a \"quoted\" word\n\u{2026}", "after the tests"]);
}

/// The files the test modules of `source`, the file at `crates/a/src/lib.rs`, may load, each with whether a `#[path]` names it.
fn test_files(source: &str) -> Vec<(String, bool)> {
    test_modules("crates/a/src/lib.rs", source).into_iter().map(|module| (module.file, module.by_path)).collect()
}

fn files(list: &[(&str, bool)]) -> Vec<(String, bool)> {
    list.iter().map(|(file, by_path)| ((*file).to_owned(), *by_path)).collect()
}

/// A `#[path]` line between `#[cfg(test)]` and `mod`, before it, or with another attribute between, names the file that is test code.
#[test]
fn a_module_behind_cfg_test_with_a_path_names_that_file() {
    let tests = files(&[("unit-tests/crates/a/src/lib/tests.rs", true)]);
    let path = "#[path = \"../../../unit-tests/crates/a/src/lib/tests.rs\"]";
    assert_eq!(test_files(&format!("#[cfg(test)]\n{path}\nmod tests;\n")), tests);
    assert_eq!(test_files(&format!("{path}\n#[cfg(test)]\nmod tests;\n")), tests);
    assert_eq!(test_files(&format!("#[cfg(test)]\n#[allow(dead_code)]\n{path}\npub(crate) mod tests;\n")), tests);
    assert_eq!(test_files("#[cfg(kani)]\n#[path = \"lib_checks.rs\"]\nmod checks;\n"), files(&[("crates/a/src/lib_checks.rs", true)]));
    assert_eq!(test_files("#[path = \"other.rs\"]\nmod plain;\n"), files(&[]), "a module with no cfg is not test code");
}

#[test]
fn a_module_behind_cfg_test_or_kani_is_test_code() {
    let text = "mod a; #[cfg(test)] mod spec_rows; #[cfg(kani)] pub(crate) mod proofs; #[cfg(test)] mod inline { fn f() {} } #[cfg(unix)] mod b;";
    let found = files(&[
        ("crates/a/src/spec_rows.rs", false),
        ("crates/a/src/spec_rows/mod.rs", false),
        ("crates/a/src/proofs.rs", false),
        ("crates/a/src/proofs/mod.rs", false),
    ]);
    assert_eq!(test_files(text), found);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask sits in the workspace");
    let read = i18n::read_sources(root).unwrap();
    let held = |name: &str| read.iter().any(|(path, _)| path.ends_with(name));
    assert!(held("ribbon/keytips.rs") && !held("keytips/spec_rows.rs") && !held("keytips/kani_k23.rs"), "test modules are not read");
}

#[test]
fn the_list_takes_the_context_from_the_macro_or_the_file_and_the_note_from_the_comment() {
    let text = r#"
        fn f() {
            n_!("Paste");
            // i18n: the verb
            tc!("ribbon", "Paste");
            tc!("page", "Paste");
            tl!("Cut");
            nc_!("menu", "Copy\tnow");
            log("not listed");
        }
    "#;
    let rows = extract::rows(&source(RIBBON, text)).unwrap();
    assert_eq!(keys(&rows), [("menu", "Copy\tnow"), ("page", "Paste"), ("ribbon", "Cut"), ("ribbon", "Paste")]);
    let paste = &rows[&("ribbon".to_owned(), "Paste".to_owned())];
    assert_eq!(paste.places.iter().collect::<Vec<_>>(), [RIBBON]);
    assert_eq!(paste.notes.iter().collect::<Vec<_>>(), ["the verb"]);
    assert_eq!(keys(&extract::rows(&source("crates/ui-egui/src/find_dialog.rs", r#"fn f() { tl!("Find"); }"#)).unwrap()), [("", "Find")]);
    let table = extract::table(&rows);
    assert!(table.lines().any(|l| l == format!("menu\tCopy\\tnow\t{RIBBON}\t")), "{table}");
}

#[test]
fn a_word_of_the_ribbon_outside_a_macro_is_a_problem_and_an_id_a_key_or_an_allowed_line_is_not() {
    let fine = r#"
        fn f() {
            c("Paste", 1).k("P").g(n_!("Paste")).cmd("window.pasteSpecial");
            g("Clipboard", n_!("Clipboard"));
            app.note("ribbon.Home.fold", "PageSize", format!("palette.{key}.more"), r"{}", "Ctrl+V", "0%", "25");
        }
    "#;
    assert_eq!(problems(fine, ""), Vec::<String>::new());
    for words in [
        "fn f() { c(\"Paste\", 1).g(\"Paste\"); }",
        "fn f() { g(\"Font\", \"Font\"); }",
        "fn f() { label(\"No font here\"); }",
        "fn f() { x(1).l(\"DiaCraft\"); }",
    ] {
        let found = problems(words, "");
        assert_eq!(found.len(), 1, "{words}: {found:?}");
        assert!(found[0].contains(RIBBON) && found[0].contains("is not looked up"), "{found:?}");
    }
    let allowed = format!("# why\n{RIBBON} :: fn f() {{ label(\"No font here\"); }}\n");
    assert_eq!(problems("fn f() { label(\"No font here\"); }", &allowed), Vec::<String>::new());
    let unused = problems(fine, &allowed);
    assert_eq!(unused.len(), 1);
    assert!(unused[0].contains("covers no line"), "{unused:?}");
}

/// The list has the words of the ribbon's files in the context `ribbon`, and `tl!` looks a text up with no context: such a word would stay English in every language.
#[test]
fn a_word_of_the_ribbon_looked_up_with_no_context_is_a_problem() {
    let found = problems("fn f() { label(tl!(\"Attach\")); }", "");
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("`Attach` is not looked up: write it in `tc!(\"ribbon\", …)`"), "{found:?}");
    assert_eq!(problems("fn f() { label(tc!(\"ribbon\", \"Attach\")); }", ""), Vec::<String>::new());
}

#[test]
fn a_file_of_the_window_under_no_prefix_is_judged() {
    let text = r#"fn f() { label("Find what"); }"#;
    let files = vec![(FIND.to_owned(), text.to_owned()), (NEW_WINDOW.to_owned(), text.to_owned())];
    let found = lint::problems(&files, &lists("", "dialogs/\n"));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with(&format!("{NEW_WINDOW}:1: `Find what` is not looked up")), "{found:?}");
}

#[test]
fn a_file_built_for_tests_only_is_judged_by_no_list() {
    let text = r#"fn f() { label("Find what"); }"#;
    let files: Vec<(String, String)> = ["test_support.rs", "test_support/seams.rs", "test_supporting.rs"]
        .iter()
        .map(|file| (format!("crates/ui-egui/src/{file}"), text.to_owned()))
        .collect();
    let found = lint::problems(&files, &lists("", ""));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with("crates/ui-egui/src/test_supporting.rs:1:"), "{found:?}");
}

#[test]
fn a_prefix_with_nothing_left_to_do_is_an_error() {
    let files = source(FIND, r#"fn f() { tl!("Find"); }"#);
    let found = lint::problems(&files, &lists("", "# why\ndialogs/\n"));
    assert_eq!(found, ["i18n/app/not-yet/dialogs.txt:2: no file under `dialogs/` has a word left outside a lookup: take the line out"]);
}

#[test]
fn a_prefix_that_covers_no_file_is_an_error() {
    let files = source(FIND, r#"fn f() { label("Find what"); }"#);
    let found = lint::problems(&files, &lists("", "dialogs/\npanes/\n"));
    assert_eq!(found, ["i18n/app/not-yet/dialogs.txt:2: `panes/` covers no file: take the line out"]);
}

#[test]
fn an_allow_file_of_an_unknown_name_is_an_error() {
    for misnamed in ["i18n/app/lint-allow/rbbon.txt", "i18n/app/not-yet/dialog.txt", "i18n/app/not-yet/ribbon.txt"] {
        let dir = crate::TempDir::new("i18n-lists-misnamed");
        dir.write(misnamed, "");
        let error = Lists::read(dir.path()).unwrap_err();
        assert!(error.starts_with(misnamed), "{misnamed}: {error}");
    }
    let dir = crate::TempDir::new("i18n-lists");
    dir.write("i18n/app/lint-allow/ribbon.txt", "# why\n");
    dir.write("i18n/app/not-yet/dialogs.txt", "dialogs/\n");
    let read = Lists::read(dir.path()).unwrap();
    assert_eq!(read.not_yet.iter().map(|line| line.text.as_str()).collect::<Vec<_>>(), ["dialogs/"]);
}

/// An error, a panic, a log line, an id, a JSON value and a file's name are no words of the window: a literal anywhere inside one passes.
#[test]
fn the_words_of_an_error_and_of_a_panic_are_not_judged_yet() {
    let text = r#"
        #[expect(clippy::too_many_lines, reason = "a table of calls")]
        fn f() {
            Err("an error".to_owned());
            x.ok_or("an option");
            x.ok_or_else(|| "a lazy option".to_owned());
            x.map_err(|e| format!("a mapped error {e}"));
            x.expect("a broken promise");
            panic!("a panic");
            assert!(ok, "an assertion");
            assert_eq!(a, b, "an equality");
            assert_ne!(a, b, "a difference");
            debug_assert!(ok, "a debug assertion");
            debug_assert_eq!(a, b, "a debug equality");
            debug_assert_ne!(a, b, "a debug difference");
            unreachable!("a place never reached");
            log::warn!("a warning line");
            log::error!("an error line");
            info!("an info line");
            tracing::debug!("a debug line");
            trace!("a trace line");
            egui::Id::new("an id source");
            ui.id_salt("a salt");
            ComboBox::from_id_salt("another salt");
            ui.data_id("a data id");
            json!({"label": "a JSON value"});
            serde_json::json!("another JSON value");
            include_str!("a file name");
            include_bytes!("another file name");
            RichText::new("A word of the window");
            Window::new("Another word of the window");
        }
    "#;
    let found = lint::problems(&source(NEW_WINDOW, text), &lists("", ""));
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(found[0].contains("`A word of the window`") && found[1].contains("`Another word of the window`"), "{found:#?}");
    let in_the_ribbon = problems(r#"fn f() { Err("an error".to_owned()); }"#, "");
    assert_eq!(in_the_ribbon.len(), 1, "the ribbon keeps its own rules: {in_the_ribbon:?}");
}

#[test]
fn a_count_is_one_row_with_its_two_forms() {
    let text = r#"
        fn f() {
            // i18n: the pages of a drawing
            tn!(n, "{n} page", "{n} pages");
        }
    "#;
    for path in [FIND, RIBBON] {
        let rows = extract::rows(&source(path, text)).unwrap();
        assert_eq!(keys(&rows), [("@plural", "{n} page|{n} pages")], "{path}");
        assert_eq!(rows[&("@plural".to_owned(), "{n} page|{n} pages".to_owned())].notes.iter().collect::<Vec<_>>(), ["the pages of a drawing"]);
        assert!(extract::table(&rows).lines().any(|line| line.starts_with('#') && line.contains("@plural")), "the head says what such a row is");
    }
    let catalogs = Catalogs::from_owned("de", "@plural\t{n} page|{n} pages\t{n} Seite|{n} Seiten\n");
    assert_eq!(catalogs.problems(), Vec::<String>::new(), "the row is one a catalog can hold");
    assert_eq!(catalogs.count(catalogs.lang("de").unwrap(), 2, "{n} page", "{n} pages"), "2 Seiten");
    for parted in [r#"fn f() { tn!(n, "{n} a|b", "{n} pages"); }"#, r#"fn f() { tn!(n, "{n} page", "{n} a|b"); }"#] {
        let error = extract::rows(&source(FIND, parted)).unwrap_err();
        assert!(error.starts_with(&format!("{FIND}:1:")) && error.contains("`|`"), "{error}");
    }
    let error = extract::rows(&source(FIND, r#"fn f() { tn!(n, "one page", "{n} pages"); }"#)).unwrap_err();
    assert!(error.starts_with(&format!("{FIND}:1:")) && error.contains("same placeholders"), "{error}");
}

/// A merge of the list keeps the lines of both sides, so it can hold a line twice and lines out of order.
#[test]
fn a_list_merged_line_by_line_is_put_right_by_extract() {
    let dir = crate::TempDir::new("i18n-merged-list");
    dir.write("crates/ui-egui/src/lib.rs", "fn f() { tl!(\"Cut\"); tl!(\"Find\"); tl!(\"Copy\"); }\n");
    dir.write(i18n::LIST, "not a list\n");
    i18n::run(dir.path(), &["extract"]).unwrap();
    let list = || std::fs::read_to_string(dir.path().join(i18n::LIST)).unwrap();
    let right = list();
    let (head, rows): (Vec<&str>, Vec<&str>) = right.lines().partition(|line| line.starts_with('#'));
    let mut merged = head;
    merged.extend(rows.iter().rev().chain(rows.first()));
    dir.write(i18n::LIST, &(merged.join("\n") + "\n"));
    let error = i18n::check(dir.path()).unwrap_err();
    assert!(error.contains("run `cargo xtask i18n extract`"), "{error}");
    i18n::run(dir.path(), &["extract"]).unwrap();
    assert_eq!(list(), right);
    i18n::check(dir.path()).unwrap();
}

#[test]
fn the_release_check_names_what_a_catalog_lacks_and_what_it_holds_too_much() {
    let dir = crate::TempDir::new("i18n-release");
    dir.write("crates/ui-egui/src/lib.rs", "fn f() { tl!(\"Cut\"); tl!(\"Find\"); }\n");
    let whole = "\tCut\tx\n\tFind\ty\n";
    for (code, _) in CATALOG_ASSETS {
        dir.write(&format!("i18n/app/locales/{code}/diacraft.tsv"), whole);
    }
    i18n::run(dir.path(), &["release"]).unwrap();
    dir.write("i18n/app/locales/de/diacraft.tsv", "\tCut\tx\n\tGone\tz\n");
    let error = i18n::run(dir.path(), &["release"]).unwrap_err();
    for words in ["de: 1 of 2 rows; lacks 1; holds 1 the list has not", "lacks\t(none)\tFind", "not in the list\t(none)\tGone"] {
        assert!(error.contains(words), "{words}: {error}");
    }
    assert!(!error.contains("da: "), "a whole catalog is not named: {error}");
    dir.write("i18n/app/locales/de/diacraft.tsv", whole);
    dir.write("i18n/app/not-yet/dialogs.txt", "# one left\ndialogs/\n");
    let error = i18n::run(dir.path(), &["release"]).unwrap_err();
    assert!(error.contains("i18n/app/not-yet/dialogs.txt:2: dialogs/"), "{error}");
    dir.write("i18n/app/not-yet/dialogs.txt", "# nothing left\n");
    i18n::run(dir.path(), &["release"]).unwrap();
}

/// The committed list is what the source makes, and no word of the ribbon or of Options, Language is written outside a macro.
#[test]
fn the_tree_passes() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask sits in the workspace");
    i18n::check(root).unwrap();
    let list = std::fs::read_to_string(root.join(i18n::LIST)).unwrap();
    for row in ["ribbon\tHome\t", "ribbon\tPaste\t", "ribbon\tClipboard\t", "ribbon\tDisplay language\t", "ribbon\tBPMN 2.0 Rule Set\t"] {
        assert!(list.lines().any(|line| line.starts_with(row)), "the list holds `{row}`");
    }
}

/// The ribbon's files are named by their paths: a file that moves or is renamed fails here, and is not silently read as a file outside the ribbon.
#[test]
fn every_named_ribbon_file_is_in_the_tree_and_its_neighbours_in_the_ribbon_folder_are_no_part_of_it() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask sits in the workspace");
    for named in extract::RIBBON_FILES {
        assert!(root.join(named).exists(), "{named}");
    }
    for outside in ["gallery_preview.rs", "mini_toolbar.rs", "mini_toolbar/finger.rs"] {
        let path = format!("crates/ui-egui/src/ribbon/{outside}");
        assert!(root.join(&path).is_file(), "{path}");
        assert!(!extract::is_ribbon_file(&path), "{path}");
    }
    assert!(extract::is_ribbon_file("crates/ui-egui/src/ribbon/spec.rs"));
}

/// The window's sources as the list reads them: a file that `#[cfg(test)]` loads by `#[path]` is left out, and only that one.
#[test]
fn a_file_loaded_by_a_path_behind_cfg_test_is_not_read() {
    let dir = crate::TempDir::new("i18n-path-module");
    dir.write("crates/ui-egui/src/lib.rs", "mod real;\n#[cfg(test)]\n#[path = \"checks.rs\"]\nmod spec_rows;\n");
    dir.write("crates/ui-egui/src/real.rs", "fn f() {}\n");
    dir.write("crates/ui-egui/src/spec_rows.rs", "fn not_declared_under_that_name() {}\n");
    dir.write("crates/ui-egui/src/checks.rs", "fn t() {}\n");
    let read: Vec<String> = i18n::read_sources(dir.path()).unwrap().into_iter().map(|(path, _)| path).collect();
    assert_eq!(read, ["crates/ui-egui/src/lib.rs", "crates/ui-egui/src/real.rs", "crates/ui-egui/src/spec_rows.rs"]);
}

/// A tree of one window file and one table of a help page at `table`.
fn help_tree(name: &str, table: &str, page: &str) -> crate::TempDir {
    let dir = crate::TempDir::new(name);
    dir.write("crates/ui-egui/src/lib.rs", "fn f() {}\n");
    dir.write(table, page);
    // The list's folder: the extractor writes the list and makes no folder.
    dir.write(i18n::LIST, "");
    dir
}

#[test]
fn an_entry_of_a_help_table_with_line_breaks_is_one_row_of_the_context_cli_with_the_note_of_the_file() {
    let page = r#"//! The page.
// i18n: keep the names
const PAGE: &[Entry] = &[
    usage("usage", n_!("Usage:"), "diacraft-cli <command>"),
    para("a.about", 0, n_!("one line\n\
        and another")),
    row("a.out", 8, "--out PATH", 24, n_!("one line and another")),
];
"#;
    let dir = help_tree("i18n-help-rows", cli::FILES[0], page);
    i18n::run(dir.path(), &["extract"]).unwrap();
    let list = std::fs::read_to_string(dir.path().join(i18n::LIST)).unwrap();
    let rows: Vec<&str> = list.lines().filter(|line| !line.starts_with('#')).collect();
    let at = cli::FILES[0];
    assert_eq!(rows, [format!("cli\tUsage:\t{at}\tkeep the names"), format!("cli\tone line and another\t{at}\tkeep the names")]);
    i18n::check(dir.path()).unwrap();
}

#[test]
fn a_word_of_a_help_table_in_no_marker_is_a_problem_and_a_key_a_label_and_a_usage_line_are_not() {
    let page = r#"const PAGE: &[Entry] = &[
    usage("usage", "Usage:", "diacraft [FILE]"),
    heading("options", n_!("Options:")),
    row("o.x", 2, "--x <n>", 21, "words in no marker"),
    synopsis("diacraft --x <n>"),
    variable("e.x", 2, "DIACRAFT_X", 26, n_!("a variable")),
];
"#;
    let dir = help_tree("i18n-help-lint", cli::FILES[1], page);
    i18n::run(dir.path(), &["extract"]).unwrap();
    let error = i18n::check(dir.path()).unwrap_err();
    let at = cli::FILES[1];
    assert_eq!(error.lines().filter(|line| line.contains(at)).count(), 2, "{error}");
    for words in [format!("{at}:2: \"Usage:\""), format!("{at}:4: \"words in no marker\"")] {
        assert!(error.contains(&words), "{words}: {error}");
    }
}

/// Both tables are where the list looks for them, and their words are in the committed list.
#[test]
fn both_help_tables_are_in_the_tree_and_the_list_holds_their_words() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask sits in the workspace");
    for file in cli::FILES {
        assert!(root.join(file).is_file(), "{file}");
    }
    let list = std::fs::read_to_string(root.join(i18n::LIST)).unwrap();
    let shared = format!("cli\tUsage:\t{} {}\t", cli::FILES[0], cli::FILES[1]);
    assert!(list.lines().any(|line| line.starts_with(&shared)), "the list holds `{shared}`");
}

/// The list holds the words of the help of the command line, so the names that help may hold are no hit in the list either, and no other text is let through.
#[test]
fn the_list_of_words_may_hold_the_names_the_help_of_the_command_line_may_hold_and_no_others() {
    let help = xtask::release::brands::allowed_in(cli::FILES[0]);
    assert!(!help.is_empty());
    assert_eq!(xtask::release::brands::allowed_in(i18n::LIST), help);
}

/// The texts of the templates are rows of their own contexts, and the lint stays on the window's sources alone.
#[test]
fn the_texts_of_the_templates_are_rows_of_their_contexts() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask sits in the workspace");
    // A place that moves is not silently left out of the list.
    assert!(extract::CONTENT_SOURCES.iter().all(|place| root.join(place).exists()));
    let rows = extract::rows(&i18n::read_listed(root).unwrap()).unwrap();
    let of = |context: &str| rows.keys().filter(|(c, _)| c == context).count();
    // The 91 texts of what the five processes hold, and for each its paragraph, name and New page text.
    let held = [
        ("bpmn_purchase_request", 18),
        ("bpmn_employee_onboarding", 14),
        ("bpmn_help_desk_ticket", 20),
        ("bpmn_leave_request", 21),
        ("bpmn_customer_complaint", 18),
    ];
    assert_eq!(held.iter().map(|(_, n)| n).sum::<usize>(), 91);
    for (id, content) in held {
        assert_eq!(of(&format!("template.{id}")), content + 3, "{id}");
    }
    // The lane and phase titles of the cross-functional variants.
    assert_eq!(of("template.cross_functional_flowchart"), 13);
    let listed = |text: &str| rows.contains_key(&("template".to_owned(), text.to_owned()));
    for text in ["Blank Drawing", "C4 Model Diagram", "Basic Flowchart", "Flowchart", "Maps and Floor Plans", "Horizontal Cross-Functional Flowchart"]
    {
        assert!(listed(text), "{text} is no row of the context template");
    }
    assert!(i18n::read_sources(root).unwrap().iter().all(|(path, _)| path.starts_with("crates/ui-egui/src/")));
}

/// The names of currencies are rows of the context `currency`, one for each different name, and 190 codes share 186 names.
#[test]
fn the_names_of_currencies_are_186_rows_of_the_context_currency() {
    let path = "crates/ui-egui/src/panes/external_data/currency_names.rs";
    let text = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../crates/ui-egui/src/panes/external_data/currency_names.rs"));
    let rows = extract::rows(&source(path, text)).unwrap();
    assert_eq!(rows.keys().filter(|(context, _)| context == "currency").count(), 186);
}
