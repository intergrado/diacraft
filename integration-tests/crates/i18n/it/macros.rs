//! The macros and the current language, over catalogs a test writes.

use diacraft_i18n::{Catalogs, Lang, catalogs, current, install, n_, nc_, set_language, tc, tl, tn};

const GERMAN: &str = "ribbon\tPaste\tEinfügen\n\
    \tSave\tSpeichern\n\
    @id\tfile.save\tSpeichern unter dem Namen\n\
    @plural\t{n} file|{n} files\t{n} Datei|{n} Dateien\n";

fn german() -> &'static Catalogs {
    let catalogs = install(Catalogs::from_owned("de", GERMAN));
    assert!(catalogs.problems().is_empty(), "{:?}", catalogs.problems());
    set_language(catalogs.lang("de").unwrap());
    catalogs
}

#[test]
fn a_program_that_says_no_language_shows_english() {
    assert_eq!(current(), Lang::EN);
    assert_eq!(tl!("File"), "File");
    assert_eq!(tc!("ribbon", "File"), "File");
}

#[test]
fn a_plain_text_and_a_context_are_looked_up_in_the_current_language() {
    german();
    assert_eq!(tl!("Save"), "Speichern");
    assert_eq!(tc!("ribbon", "Paste"), "Einfügen");
}

#[test]
fn a_context_falls_back_to_the_plain_row_and_a_plain_text_does_not_take_a_context_row() {
    german();
    assert_eq!(tc!("menu", "Save"), "Speichern");
    assert_eq!(tl!("Paste"), "Paste");
}

#[test]
fn a_text_with_no_row_is_the_english_one() {
    german();
    assert_eq!(tl!("Not translated"), "Not translated");
    assert_eq!(tc!("ribbon", "Not translated"), "Not translated");
}

#[test]
fn a_count_takes_the_form_of_its_number() {
    german();
    assert!(tn!(1, "{n} file", "{n} files").contains("Datei") && !tn!(1, "{n} file", "{n} files").contains("Dateien"));
    assert!(tn!(2, "{n} file", "{n} files").contains("Dateien"));
}

#[test]
fn setting_the_language_back_shows_english_at_once() {
    let german = german();
    assert_eq!(tl!("Save"), "Speichern");
    assert_eq!(current(), german.lang("de").unwrap());
    set_language(Lang::EN);
    assert_eq!(tl!("Save"), "Save");
    assert_eq!(catalogs().offered().len(), 2, "English and the one language of the test");
}

#[test]
fn the_marks_are_the_text_they_stand_for() {
    assert_eq!(n_!("Rotate Lane Label"), "Rotate Lane Label");
    assert_eq!(nc_!("ribbon", "Paste"), "Paste");
}
