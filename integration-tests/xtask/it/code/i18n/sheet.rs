//! `cargo xtask i18n sheet` and `fill`: the work sheet of the rows a catalog lacks, and the catalog written from numbered translations.

use xtask::code::i18n;

/// The window of the little tree: a word, a sentence, a label with three dots, two names to fill in, a ribbon word with a note and a count.
const WINDOW: &str = r#"
fn f(n: u64) {
    tl!("Cut");
    tl!("Done.");
    tl!("Find...");
    tl!("{n} of {m}");
    // i18n: the verb
    tc!("ribbon", "Paste");
    tn!(n, "{n} shape", "{n} shapes");
}
"#;

const LANGUAGES: &str = "[de]\nname = \"Deutsch\"\napp = \"offered\"\n[ja]\nname = \"nihongo\"\napp = \"none\"\n";

const HEAD: &str = "# DiaCraft's own rows for German.\n# A row is: context, the English text, the translation, separated by tabs.\n";

const PLACE: &str = "crates/ui-egui/src/a.rs";

/// The rows of the list are numbered as the list writes them: 1 Cut, 2 Done., 3 Find..., 4 {n} of {m}, 5 the count, 6 Paste of the ribbon.
fn tree(tag: &str, catalog: &str) -> crate::TempDir {
    let dir = crate::TempDir::new(tag);
    dir.write(PLACE, WINDOW);
    dir.write("i18n/languages.toml", LANGUAGES);
    dir.write("i18n/app/locales/de/diacraft.tsv", catalog);
    dir
}

fn catalog(dir: &crate::TempDir) -> String {
    std::fs::read_to_string(dir.path().join("i18n/app/locales/de/diacraft.tsv")).unwrap()
}

fn run(dir: &crate::TempDir, args: &[&str]) -> Result<(), String> {
    i18n::run(dir.path(), args)
}

/// The error of `fill` of German with the file `text`, after which the catalog still is `catalog`.
fn refusal(text: &str) -> String {
    let before = format!("{HEAD}\tCut\tAusschneiden\n");
    let dir = tree("i18n-fill-refuses", &before);
    dir.write("work.tsv", text);
    let error = run(&dir, &["fill", "de", &dir.path().join("work.tsv").to_string_lossy()]).unwrap_err();
    assert_eq!(catalog(&dir), before, "nothing is written on a refusal");
    error
}

fn assert_refused(text: &str, words: &[&str]) {
    let error = refusal(text);
    for wanted in words {
        assert!(error.contains(wanted), "{text:?}: {wanted:?} in {error}");
    }
}

#[test]
fn a_sheet_holds_each_row_the_catalog_lacks_with_its_number_context_english_note_and_places() {
    let dir = tree("i18n-sheet", &format!("{HEAD}\tCut\tAusschneiden\n"));
    let out = dir.path().join("sheet.tsv");
    run(&dir, &["sheet", "de", &out.to_string_lossy()]).unwrap();
    let sheet = std::fs::read_to_string(out).unwrap();
    let rows: Vec<&str> = sheet.lines().filter(|line| !line.starts_with('#')).collect();
    assert_eq!(
        rows,
        [
            format!("2\t\tDone.\t\t{PLACE}"),
            format!("3\t\tFind...\t\t{PLACE}"),
            format!("4\t\t{{n}} of {{m}}\t\t{PLACE}"),
            format!("5\t@plural\t{{n}} shape|{{n}} shapes\t\t{PLACE}"),
            format!("6\tribbon\tPaste\tthe verb\t{PLACE}"),
        ]
    );
    assert!(sheet.contains("number<TAB>translation") && sheet.contains("2 forms"), "the head says how to answer: {sheet}");
}

#[test]
fn a_language_with_no_catalog_yet_gets_every_row_and_fill_writes_its_first_catalog() {
    let dir = tree("i18n-fill-new", "");
    let out = dir.path().join("sheet.tsv");
    run(&dir, &["sheet", "ja", &out.to_string_lossy()]).unwrap();
    let sheet = std::fs::read_to_string(&out).unwrap();
    assert_eq!(sheet.lines().filter(|line| !line.starts_with('#')).count(), 6);
    assert!(sheet.contains("1 form"), "Japanese has one plural form: {sheet}");
    dir.write("work.tsv", "1\tx\n5\t{n} y\n");
    run(&dir, &["fill", "ja", &dir.path().join("work.tsv").to_string_lossy()]).unwrap();
    let made = std::fs::read_to_string(dir.path().join("i18n/app/locales/ja/diacraft.tsv")).unwrap();
    assert_eq!(made, "\tCut\tx\n@plural\t{n} shape|{n} shapes\t{n} y\n");
}

#[test]
fn fill_writes_the_catalog_in_the_lists_order_with_its_head_comment_and_takes_out_rows_the_list_has_not() {
    let dir = tree("i18n-fill", &format!("{HEAD}\tCut\tAusschneiden\nribbon\tGone\tWeg\n"));
    // A byte order mark, a comment, a blank line, carriage returns and any order of the numbers are read.
    dir.write("work.tsv", "\u{feff}# the second block\r\n6\tEinfügen\r\n\r\n5\t{n} Form|{n} Formen\n4\t{n} von {m}\n3\tSuchen...\n2\tFertig.\n");
    run(&dir, &["fill", "de", &dir.path().join("work.tsv").to_string_lossy()]).unwrap();
    let wanted = format!(
        "{HEAD}\tCut\tAusschneiden\n\tDone.\tFertig.\n\tFind...\tSuchen...\n\t{{n}} of {{m}}\t{{n}} von {{m}}\n\
         @plural\t{{n}} shape|{{n}} shapes\t{{n}} Form|{{n}} Formen\nribbon\tPaste\tEinfügen\n"
    );
    assert_eq!(catalog(&dir), wanted);
}

#[test]
fn a_second_fill_keeps_the_rows_of_the_first_and_replaces_one_given_again() {
    let dir = tree("i18n-fill-twice", HEAD);
    let work = dir.path().join("work.tsv");
    dir.write("work.tsv", "1\tSchnitt\n6\tEinfügen\n");
    run(&dir, &["fill", "de", &work.to_string_lossy()]).unwrap();
    dir.write("work.tsv", "1\tAusschneiden\n");
    run(&dir, &["fill", "de", &work.to_string_lossy()]).unwrap();
    assert_eq!(catalog(&dir), format!("{HEAD}\tCut\tAusschneiden\nribbon\tPaste\tEinfügen\n"));
}

#[test]
fn fill_refuses_a_number_that_the_list_has_not() {
    assert_refused("2\tFertig.\n7\tx\n", &["line 2:", "no row of the list has the number 7"]);
    assert_refused("0\tx\n", &["line 1:", "number 0"]);
}

#[test]
fn fill_refuses_a_number_given_twice() {
    assert_refused("2\tFertig.\n\n2\tFertig.\n", &["line 3:", "2 is given twice", "line 1"]);
}

#[test]
fn fill_refuses_a_line_that_is_no_number_and_translation() {
    assert_refused("Fertig.\n", &["line 1:", "number<TAB>translation"]);
    assert_refused("2\tFertig.\textra\n", &["line 1:", "number<TAB>translation"]);
    assert_refused("two\tFertig.\n", &["line 1:", "is not a number"]);
    assert_refused("2\t\n", &["line 1:", "no translation"]);
    assert_refused("2\tFertig\\q.\n", &["line 1:", "escape"]);
}

#[test]
fn fill_refuses_another_set_of_names_than_the_english_text() {
    assert_refused("4\t{n} von {x}\n", &["line 1:", "placeholders differ"]);
    assert_refused("4\t{n} von\n", &["line 1:", "placeholders differ"]);
    assert_refused("5\t{n} Form|{m} Formen\n", &["line 1:", "placeholders differ"]);
}

#[test]
fn fill_refuses_three_dots_that_differ() {
    assert_refused("3\tSuchen\n", &["line 1:", "three dots"]);
    assert_refused("1\tAusschneiden...\n", &["line 1:", "three dots"]);
}

#[test]
fn fill_refuses_a_full_stop_that_differs() {
    assert_refused("2\tFertig\n", &["line 1:", "full stop"]);
    assert_refused("1\tAusschneiden.\n", &["line 1:", "full stop"]);
}

/// Japanese and Chinese end a sentence with their own full stop, and keep the three points of a command that opens a window.
#[test]
fn a_japanese_sentence_ends_with_its_own_full_stop() {
    let dir = tree("i18n-fill-ja", "");
    let work = dir.path().join("work.tsv");
    dir.write("work.tsv", "2\t完了。\n3\t検索...\n");
    run(&dir, &["fill", "ja", &work.to_string_lossy()]).unwrap();
    for wrong in ["2\t完了.\n", "2\t完了\n", "1\t切り取り。\n"] {
        dir.write("work.tsv", wrong);
        let error = run(&dir, &["fill", "ja", &work.to_string_lossy()]).unwrap_err();
        assert!(error.contains("full stop"), "{wrong:?}: {error}");
    }
}

#[test]
fn fill_refuses_blanks_at_the_ends_and_two_blanks_together() {
    assert_refused("1\t Ausschneiden\n", &["line 1:", "blank"]);
    assert_refused("1\tAusschneiden \n", &["line 1:", "blank"]);
    assert_refused("1\tAus  schneiden\n", &["line 1:", "blank"]);
    assert_refused("5\t{n} Form| {n} Formen\n", &["line 1:", "blank"]);
}

#[test]
fn a_translation_keeps_the_blanks_together_that_the_english_text_holds() {
    let dir = tree("i18n-fill-runs", HEAD);
    dir.write(PLACE, "fn f() {\n    tl!(\"Pin X: {x}   Y: {y}\");\n}\n");
    let work = dir.path().join("work.tsv");
    dir.write("work.tsv", "1\tStift X: {x}   Y: {y}\n");
    run(&dir, &["fill", "de", &work.to_string_lossy()]).unwrap();
    dir.write("work.tsv", "1\tStift X: {x}  Y: {y}\n");
    assert!(run(&dir, &["fill", "de", &work.to_string_lossy()]).unwrap_err().contains("blank"));
}

#[test]
fn fill_refuses_a_plural_row_with_the_wrong_count_of_forms() {
    assert_refused("5\t{n} Formen\n", &["line 1:", "2 nonempty plural forms"]);
    assert_refused("5\t{n} a|{n} b|{n} c\n", &["line 1:", "2 nonempty plural forms"]);
}

#[test]
fn every_refused_line_is_named_at_once() {
    assert_refused("9\tx\n1\tAusschneiden.\n", &["line 1:", "line 2:"]);
}

#[test]
fn a_code_that_is_not_a_language_of_the_table_is_refused() {
    let dir = tree("i18n-fill-code", HEAD);
    let work = dir.path().join("work.tsv");
    dir.write("work.tsv", "1\tx\n");
    for code in ["xx", "en", "../de", "de/.."] {
        for args in [["sheet", code], ["fill", code]] {
            let error = run(&dir, &[args[0], args[1], &work.to_string_lossy()]).unwrap_err();
            assert!(error.contains("is not a language of i18n/languages.toml"), "{args:?}: {error}");
        }
    }
}
