use super::*;

/// The page of a new window's toolbar.
fn draft() -> QuickAccessDraft {
    QuickAccessDraft::of(&QuickAccessPrefs::default(), Casing::for_language("en-US"), false)
}

fn sent(list: &[&str], below: bool, hidden: bool) -> Vec<(&'static str, Value)> {
    vec![("window.quickAccess", json!({"set": list, "below": below, "hidden": hidden}))]
}

/// The command after `id` in the left list.
fn after(draft: &QuickAccessDraft, id: &str) -> &'static str {
    let at = draft.commands.iter().position(|row| row.entry.id == id);
    at.and_then(|at| draft.commands.get(at.saturating_add(1))).map_or("", |row| row.entry.id)
}

#[test]
fn a_page_left_as_it_opened_sends_nothing() {
    let mut page = draft();
    assert!(page.changes().is_empty());
    page.reset();
    assert!(page.changes().is_empty(), "Reset of a new window's toolbar changes nothing");
}

#[test]
fn ids_the_window_does_not_know_are_not_a_change() {
    let prefs = QuickAccessPrefs { buttons: vec!["file.save".to_owned(), "nothing.known".to_owned()], below: true, hidden: true };
    let page = QuickAccessDraft::of(&prefs, Casing::for_language("en-US"), false);
    assert_eq!(page.list, ["file.save"]);
    assert!(page.changes().is_empty());
}

#[test]
fn the_place_alone_is_a_change() {
    let mut page = draft();
    page.below = true;
    assert_eq!(page.changes(), sent(&["file.save", "edit.undo", "edit.redo"], true, false));
}

#[test]
fn a_command_goes_after_the_button_chosen_and_the_left_goes_on() {
    let mut page = draft();
    let next = after(&page, "Bold");
    page.left = Some("Bold");
    page.right = Some(0);
    assert_eq!(page.add_refusal(), None);
    page.add();
    assert_eq!(page.changes(), sent(&["file.save", "Bold", "edit.undo", "edit.redo"], false, false));
    assert_eq!(page.right, Some(1));
    assert_eq!(page.left, Some(next));
}

#[test]
fn a_command_goes_to_the_end_while_no_button_is_chosen() {
    let mut page = draft();
    page.left = Some("Bold");
    page.add();
    assert_eq!(page.list.last().map(String::as_str), Some("Bold"));
    assert_eq!(page.right, Some(3));
}

#[test]
fn add_is_refused_with_no_command_and_for_one_already_there() {
    let mut page = draft();
    assert!(page.add_refusal().is_some(), "no command is chosen");
    page.left = Some("edit.undo");
    assert!(page.add_refusal().is_some(), "Undo is on the toolbar");
    page.add();
    assert!(page.changes().is_empty());
}

#[test]
fn a_full_toolbar_refuses_one_more() {
    let mut page = draft();
    page.choose_source(Source::All);
    let full: Vec<String> = page.commands.iter().map(|row| row.entry.id.to_owned()).filter(|id| id != "Italic").take(MOST_BUTTONS).collect();
    assert_eq!(full.len(), MOST_BUTTONS);
    let prefs = QuickAccessPrefs { buttons: full, ..QuickAccessPrefs::default() };
    let mut page = QuickAccessDraft::of(&prefs, Casing::for_language("en-US"), false);
    page.left = Some("Italic");
    assert!(page.add_refusal().is_some_and(|why| why.contains("64")));
    page.add();
    assert_eq!(page.list.len(), MOST_BUTTONS);
}

#[test]
fn move_stops_at_the_ends_and_remove_keeps_a_button_chosen() {
    let mut page = draft();
    page.right = Some(0);
    assert_eq!(page.step_to(false), None);
    page.step(false);
    assert!(page.changes().is_empty());
    page.step(true);
    assert_eq!(page.list, ["edit.undo", "file.save", "edit.redo"]);
    assert_eq!(page.right, Some(1));
    page.remove();
    assert_eq!(page.list, ["edit.undo", "edit.redo"]);
    assert_eq!(page.right, Some(1));
    page.remove();
    assert_eq!(page.right, Some(0), "the last one was taken: the one before it is chosen");
    page.remove();
    assert_eq!(page.right, None);
    page.remove();
    assert_eq!(page.changes(), sent(&[], false, false));
}

#[test]
fn the_words_narrow_the_list_and_clearing_them_brings_it_back() {
    let mut page = draft();
    page.choose_source(Source::All);
    let all = page.commands.len();
    page.words = "ITAL".to_owned();
    page.narrow();
    assert!(page.commands.len() < all);
    assert!(page.listed().any(|(id, _)| id == "Italic"));
    page.words.clear();
    page.narrow();
    assert_eq!(page.commands.len(), all);
}

#[test]
fn the_words_of_a_turkish_window_narrow_the_list_by_its_letters_i_and_by_the_english_ones() {
    let rows = "ribbon\tBold\tKalın\nribbon\tItalic\tİtalik\n";
    let turkish = diacraft_i18n::install(diacraft_i18n::Catalogs::from_owned("tr", rows)).lang("tr").expect("the catalog's language");
    diacraft_i18n::set_language(turkish);
    let mut page = QuickAccessDraft::of(&QuickAccessPrefs::default(), Casing::for_language("tr"), false);
    page.choose_source(Source::All);
    for (words, id) in [("KALIN", "Bold"), ("kalın", "Bold"), ("bold", "Bold"), ("İTALİK", "Italic"), ("italic", "Italic"), ("ITALIC", "Italic")] {
        page.words = words.to_owned();
        page.narrow();
        assert!(page.listed().any(|(listed, _)| listed == id), "{words}");
    }
}
