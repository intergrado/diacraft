use super::{MOST_BUTTONS, QuickAccessPrefs};

fn prefs(ids: &[&str]) -> QuickAccessPrefs {
    QuickAccessPrefs { buttons: ids.iter().map(|id| (*id).to_owned()).collect(), ..QuickAccessPrefs::default() }
}

#[test]
fn a_new_window_holds_save_undo_and_redo() {
    assert_eq!(QuickAccessPrefs::default(), prefs(&["file.save", "edit.undo", "edit.redo"]));
}

#[test]
fn an_empty_list_stays_empty_and_says_nothing() {
    let mut p = prefs(&[]);
    assert!(p.bring_into_range().is_empty());
    assert!(p.buttons.is_empty());
}

#[test]
fn unknown_ids_and_a_second_of_a_kind_are_left_out_and_said_once() {
    let mut p = prefs(&["file.save", "Bold", "NoSuchControl", "Bold", "PositionMenu"]);
    assert_eq!(p.bring_into_range().len(), 1);
    assert_eq!(p.buttons, ["file.save", "Bold"]);
    assert!(p.bring_into_range().is_empty(), "a second start says nothing more");
}

/// The note of what was left out is the window's words: in the pseudo language it carries the marks, and the count is put in after the lookup.
#[test]
fn the_note_of_what_was_left_out_is_looked_up() {
    diacraft_i18n::set_language(diacraft_i18n::catalogs().lang("pseudo").expect("a debug build has the pseudo language"));
    let notes = prefs(&["file.save", "NoSuchControl"]).bring_into_range();
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].starts_with('\u{27e6}') && notes[0].contains("left out 1 button "), "{notes:?}");
}

#[test]
fn no_more_than_sixty_four_buttons_are_kept() {
    let known = crate::help::candidates::all().iter().filter(|c| crate::window::title_bar::entry_of(c.id).is_some());
    let ids: Vec<String> = known.map(|c| c.id.to_owned()).take(80).collect();
    assert_eq!(ids.len(), 80);
    let mut p = QuickAccessPrefs { buttons: ids.clone(), ..QuickAccessPrefs::default() };
    assert_eq!(p.bring_into_range().len(), 1);
    assert_eq!(p.buttons, ids[..MOST_BUTTONS]);
}

#[test]
fn a_key_the_window_does_not_know_is_passed_over_and_a_wrong_type_is_refused() {
    let p: QuickAccessPrefs = serde_json::from_str(r#"{"buttons": ["Bold"], "later": 1}"#).unwrap();
    assert_eq!(p.buttons, ["Bold"]);
    assert!(!p.below && !p.hidden);
    assert!(serde_json::from_str::<QuickAccessPrefs>(r#"{"buttons": 3}"#).is_err());
}
