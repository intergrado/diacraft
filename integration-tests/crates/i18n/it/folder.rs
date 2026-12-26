//! A person's folder of catalogs, read at start.

use std::path::{Path, PathBuf};

use diacraft_i18n::limits::MAX_CATALOG_BYTES;
use diacraft_i18n::{catalogs, set_language, use_folder};

struct TempDir(PathBuf);

impl TempDir {
    fn new(what: &str) -> TempDir {
        let dir = std::env::temp_dir().join(format!("diacraft-i18n-{what}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }

    fn put(&self, language: &str, text: &str) {
        std::fs::create_dir_all(self.0.join(language)).unwrap();
        std::fs::write(self.0.join(language).join("diacraft.tsv"), text).unwrap();
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A correction in a folder is seen at start: its row wins over the built-in one, a row it does not have stays, and a language the program does not offer is named.
#[test]
fn a_correction_in_a_folder_wins_and_the_other_rows_stay() {
    let dir = TempDir::new("correction");
    dir.put("de", "ribbon\tFile\tDatei (korrigiert)\nribbon\tA new row\tEine neue Zeile\n");
    dir.put("zz", "ribbon\tFile\tZz\n");
    let problems = use_folder(dir.path());
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("zz"), "{problems:?}");
    let german = catalogs().lang("de").unwrap();
    set_language(german);
    assert_eq!(catalogs().tc(german, "ribbon", "File"), "Datei (korrigiert)");
    assert_eq!(catalogs().tc(german, "ribbon", "A new row"), "Eine neue Zeile");
    assert_eq!(catalogs().tc(german, "ribbon", "Home"), "Start");
    let french = catalogs().lang("fr").unwrap();
    assert_eq!(catalogs().tc(french, "ribbon", "File"), "Fichier");
    assert_eq!(catalogs().offered().len(), 10);
}

/// A catalog past the byte limit is refused without being read whole and logged, and the built-in one stays.
#[test]
fn a_catalog_past_the_limit_is_refused_and_the_built_in_rows_stay() {
    let dir = TempDir::new("big");
    dir.put("de", &format!("ribbon\tFile\tDatei (korrigiert)\n# {}\n", "x".repeat(MAX_CATALOG_BYTES)));
    let problems = use_folder(dir.path());
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].starts_with("de:") && problems[0].contains(&MAX_CATALOG_BYTES.to_string()), "{problems:?}");
    let german = catalogs().lang("de").unwrap();
    assert_eq!(catalogs().tc(german, "ribbon", "File"), "Datei");
}

#[test]
fn a_catalog_that_is_no_text_is_refused_in_words() {
    let dir = TempDir::new("binary");
    std::fs::create_dir_all(dir.path().join("de")).unwrap();
    std::fs::write(dir.path().join("de").join("diacraft.tsv"), [0xff_u8, 0xfe, 0x00, 0x80]).unwrap();
    let problems = use_folder(dir.path());
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].starts_with("de:") && problems[0].contains("text"), "{problems:?}");
}

#[test]
fn a_folder_that_is_not_there_is_one_problem_and_changes_nothing() {
    let problems = use_folder(Path::new("/this/folder/does/not/exist/diacraft-i18n"));
    assert_eq!(problems.len(), 1, "{problems:?}");
    let german = catalogs().lang("de").unwrap();
    assert_eq!(catalogs().tc(german, "ribbon", "File"), "Datei");
}

/// A row of the folder that breaks a catalog rule is left out and named; the rest of the file is used.
#[test]
fn a_row_that_breaks_a_rule_is_left_out_and_the_rest_is_used() {
    let dir = TempDir::new("rows");
    dir.put("de", "ribbon\tFile\tDatei (korrigiert)\nthis row has no tabs\nribbon\tHome\t\n");
    let problems = use_folder(dir.path());
    assert!(problems.iter().any(|p| p.contains("columns")) && problems.iter().any(|p| p.contains("empty")), "{problems:?}");
    let german = catalogs().lang("de").unwrap();
    assert_eq!(catalogs().tc(german, "ribbon", "File"), "Datei (korrigiert)");
    assert_eq!(catalogs().tc(german, "ribbon", "Home"), "Start");
}
