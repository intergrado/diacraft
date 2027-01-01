//! American spelling in the list of the window's words: what `cargo xtask i18n` refuses, and what it lets through.

use xtask::code::i18n;

use crate::TempDir;

const LIB: &str = "crates/ui-egui/src/lib.rs";

/// What the check says of a tree whose window holds this source and whose list was just written.
fn said(dir: &TempDir, source: &str) -> String {
    dir.write(LIB, source);
    dir.write(i18n::LIST, "");
    i18n::run(dir.path(), &["extract"]).unwrap();
    i18n::check(dir.path()).err().unwrap_or_default()
}

#[test]
fn a_row_in_british_spelling_is_refused_with_its_line_its_file_and_the_word_to_write() {
    let dir = TempDir::new("i18n-spelling");
    let refused = said(&dir, "fn f() { tl!(\"Choose a colour.\"); }\n");
    assert_eq!(refused, "i18n:\n  i18n/app/source.tsv:5: \"colour\" is British spelling: write \"color\", in crates/ui-egui/src/lib.rs");
    let refused = said(&dir, "fn f() { tn!(n, \"{n} grey shape\", \"{n} grey shapes\"); }\n");
    assert_eq!(refused.matches("\"grey\" is British spelling: write \"gray\"").count(), 2, "each form of a count: {refused}");
}

#[test]
fn search_words_names_of_parameters_and_names_of_values_pass() {
    let dir = TempDir::new("i18n-spelling-passes");
    dir.write("help/tips.tsv", "view.fit\tGives a color.\tcolor colour grey\n");
    let passed =
        said(&dir, "fn f() { tl!(\"`glow_colour` takes a color\"); tl!(\"at most {MAX_LOCALISED} shapes\"); tl!(\"Otherwise, exercise care\"); }\n");
    assert_eq!(passed, "");
    let list = std::fs::read_to_string(dir.path().join(i18n::LIST)).unwrap();
    assert!(list.contains("tip.words\tcolor colour grey\t") && list.contains("`glow_colour`") && list.contains("{MAX_LOCALISED}"), "{list}");
}

/// The item of a shape's menu stands in the list as the shape has it, and a line of the list of the items is a row.
#[test]
fn an_item_of_a_shapes_menu_is_a_row_and_keeps_the_spelling_of_the_shape() {
    let dir = TempDir::new("i18n-spelling-menu");
    dir.write("i18n/app/shape-menu.txt", "# The items.\nLabelled/Unlabelled\n\nHide Text\n");
    assert_eq!(said(&dir, "fn f() { tl!(\"A color\"); }\n"), "");
    let list = std::fs::read_to_string(dir.path().join(i18n::LIST)).unwrap();
    let place = "i18n/app/shape-menu.txt";
    assert!(
        list.contains(&format!("shape.menu\tLabelled/Unlabelled\t{place}\t")) && list.contains(&format!("shape.menu\tHide Text\t{place}\t")),
        "{list}"
    );
}
