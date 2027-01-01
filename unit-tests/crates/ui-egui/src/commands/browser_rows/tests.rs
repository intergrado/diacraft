use diacraft_engine::{may_be_left_out, param_keys};

use super::*;

/// Whether each parameter may be left out, as the descriptions of `doc` say.
fn left_out_of(doc: &str) -> Vec<bool> {
    doc.split(';').map(|entry| may_be_left_out(entry.split_once(':').map_or("", |(_, description)| description))).collect()
}

#[test]
fn the_browser_versions_rows_are_the_whole_tables_rows_but_for_the_prose() {
    let whole: Vec<&UiCommand> = COMMAND_TABLES.iter().copied().flatten().collect();
    assert_eq!(ROWS.len(), whole.len());
    for (short, whole) in ROWS.iter().zip(whole) {
        assert_eq!((short.id, short.label, short.menu, short.shortcut), (whole.id, whole.label, whole.menu, whole.shortcut));
        let held = param_keys(short.params).unwrap_or_else(|e| panic!("{}: {:?}: {e}", short.id, short.params));
        assert_eq!(held, param_keys(whole.params).unwrap_or_else(|e| panic!("{}: {e}", whole.id)), "{}", whole.id);
        assert_eq!(left_out_of(short.params), left_out_of(whole.params), "{}: what may be left out", whole.id);
    }
}

#[test]
fn a_row_of_the_browser_version_holds_the_names_and_no_prose() {
    for row in ROWS.iter().filter(|row| row.params != "none") {
        for entry in row.params.split(';') {
            assert!(matches!(entry.split_once(':'), Some((_, "x" | "?"))), "{}: {entry:?}", row.id);
        }
    }
}
