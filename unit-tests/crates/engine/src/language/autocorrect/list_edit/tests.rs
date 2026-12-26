use diacraft_prefs::{Edit, FileEdit, PrefsError};
use diacraft_proof::autocorrect::Replacements;

use super::*;

fn edit(typed: &str, replacement: Option<&str>) -> ListEdit {
    ListEdit { language: "en".to_owned(), typed: typed.to_owned(), replacement: replacement.map(str::to_owned) }
}

fn written(edit: &ListEdit, old: Option<&[u8]>) -> Replacements {
    match edit.edit(old.map(<[u8]>::to_vec)) {
        Ok(Edit::Write(bytes)) => Replacements::parse(&bytes).unwrap(),
        other => panic!("not written: {other:?}"),
    }
}

/// The first row of the list DiaCraft carries for English.
fn standing_row() -> (String, String) {
    let list = Replacements::default_for("en");
    let (typed, replacement) = list.rows().next().unwrap();
    (typed.to_owned(), replacement.to_owned())
}

#[test]
fn with_no_file_the_change_writes_the_whole_list_it_starts_from() {
    let list = written(&edit("zzq", Some("zz top")), None);
    assert_eq!(list.len(), Replacements::default_for("en").len() + 1);
    assert_eq!(list.get("zzq"), Some("zz top"));
}

#[test]
fn a_row_of_the_standing_list_removed_stays_removed() {
    let (typed, _) = standing_row();
    let list = written(&edit(&typed, None), None);
    assert_eq!(list.get(&typed), None);
    assert_eq!(list.len(), Replacements::default_for("en").len() - 1);
}

#[test]
fn a_change_that_changes_nothing_writes_nothing() {
    let (typed, replacement) = standing_row();
    assert_eq!(edit(&typed, Some(&replacement)).edit(None).unwrap(), Edit::Keep);
    assert_eq!(edit("no such row", None).edit(Some(b"a\tb\n".to_vec())).unwrap(), Edit::Keep);
}

#[test]
fn the_change_is_made_to_what_the_file_holds() {
    let list = written(&edit("c", Some("d")), Some(b"a\tb\n"));
    assert_eq!((list.len(), list.get("a"), list.get("c")), (2, Some("b"), Some("d")));
}

#[test]
fn a_file_that_cannot_be_read_is_not_written_over() {
    let refused = edit("c", Some("d")).edit(Some(b"a row with no tab\n".to_vec()));
    assert!(matches!(refused, Err(PrefsError::Refused(_))), "{refused:?}");
}
