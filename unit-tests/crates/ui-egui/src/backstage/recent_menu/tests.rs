use diacraft_engine::prefs::recent::MAX_RECENT;

use super::*;

/// A store in memory. Drawings added in one second are listed with the one added last first, as later ones are.
fn store() -> RecentStore {
    RecentStore::in_memory()
}

fn root(name: &str) -> String {
    if cfg!(windows) { format!("C:\\d\\{name}") } else { format!("/d/{name}") }
}

fn with(names: &[&str]) -> RecentStore {
    let mut s = store();
    for name in names {
        s.add(Path::new(&root(name))).unwrap();
    }
    s
}

fn recent_names(s: &RecentStore) -> Vec<String> {
    s.recent().map(|e| name_text(&e.path)).collect()
}

fn favorite_names(s: &RecentStore) -> Vec<String> {
    s.favorites().map(|e| name_text(&e.path)).collect()
}

#[test]
fn the_cap_is_the_stores() {
    assert_eq!(usize::try_from(MOST_RECENT_COUNT).unwrap(), MAX_RECENT);
}

/// The rows in order, with the dividers, and Remove from Favorites in the place of Add on a favourite.
#[test]
fn the_menu_has_the_rulings_rows_in_order() {
    let labels = |favorite| {
        menu_of(favorite)
            .iter()
            .map(|row| match row {
                MenuRow::Action(a) => a.label(),
                MenuRow::Divider => "-",
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        labels(false),
        [
            "Open",
            "Open a copy",
            "-",
            "Copy path to clipboard",
            "-",
            "Add to Favorites",
            "Remove from list",
            "Clear non-favorite items",
            "-",
            "Delete file"
        ]
    );
    let on = labels(true);
    assert_eq!(on[5], "Remove from Favorites");
    assert!(!on.contains(&"Add to Favorites") && !on.iter().any(|l| l.contains("Share")));
}

/// Add to Favorites puts the drawing under Favorites and keeps it under Recent; Remove from list takes it off both.
#[test]
fn a_favourite_stays_recent_and_remove_from_list_takes_it_off_both() {
    let mut s = with(&["a.vsdx", "b.vsdx"]);
    let a = root("a.vsdx");
    let said = change_list(&mut s, &a, RowAction::AddFavorite).unwrap();
    assert_eq!(said, Said::Done("a.vsdx was added to Favorites.".to_owned()));
    assert_eq!(favorite_names(&s), ["a.vsdx"]);
    assert!(recent_names(&s).contains(&"a.vsdx".to_owned()));
    assert!(s.list().find(&a).unwrap().favorite, "the menu then offers Remove from Favorites");
    let said = change_list(&mut s, &a, RowAction::Remove).unwrap();
    assert!(matches!(said, Said::Done(ref w) if w.starts_with("a.vsdx was removed from the list.")), "{said:?}");
    assert!(favorite_names(&s).is_empty());
    assert_eq!(recent_names(&s), ["b.vsdx"]);
    let back = change_list(&mut s, &root("b.vsdx"), RowAction::AddFavorite).unwrap();
    assert!(matches!(back, Said::Done(_)));
    change_list(&mut s, &root("b.vsdx"), RowAction::RemoveFavorite).unwrap();
    assert!(favorite_names(&s).is_empty() && recent_names(&s) == ["b.vsdx"], "Remove from Favorites leaves it recent");
}

/// Clear keeps the favourite under Recent and Favorites, and takes the others.
#[test]
fn clear_takes_every_row_that_is_not_a_favourite() {
    let mut s = with(&["a.vsdx", "b.vsdx", "c.vsdx"]);
    change_list(&mut s, &root("b.vsdx"), RowAction::AddFavorite).unwrap();
    assert!(has_clearable(&s));
    let said = change_list(&mut s, "", RowAction::Clear).unwrap();
    assert_eq!(said.words(), "2 recent drawings were cleared from the list. The files were not deleted, and the favorites stay.");
    assert_eq!(recent_names(&s), ["b.vsdx"]);
    assert_eq!(favorite_names(&s), ["b.vsdx"]);
    assert!(!has_clearable(&s));
    assert_eq!(
        change_list(&mut s, "", RowAction::Clear).unwrap().words(),
        "There were no recent drawings to clear: every drawing on the list is a favorite."
    );
}

/// The 101st favourite is refused in words and adds nothing.
#[test]
fn the_hundred_and_first_favourite_is_refused() {
    let mut s = store();
    for n in 0..100 {
        let path = root(&format!("f{n}.vsdx"));
        assert!(matches!(change_list(&mut s, &path, RowAction::AddFavorite), Some(Said::Done(_))), "{n}");
    }
    let said = change_list(&mut s, &root("one-more.vsdx"), RowAction::AddFavorite).unwrap();
    assert!(matches!(said, Said::Refused(ref w) if w.starts_with("one-more.vsdx was not added to Favorites: ") && w.contains("100")), "{said:?}");
    assert_eq!(s.favorites().count(), 100);
}

/// A store that keeps no list refuses in words, and the actions that are the window's leave the list alone.
#[test]
fn a_store_with_no_list_refuses_and_window_actions_leave_the_list() {
    let mut off = RecentStore::off();
    assert!(matches!(change_list(&mut off, &root("a.vsdx"), RowAction::AddFavorite), Some(Said::Refused(_))));
    let mut s = with(&["a.vsdx"]);
    for action in [RowAction::Open, RowAction::OpenCopy, RowAction::CopyPath, RowAction::Delete] {
        assert_eq!(change_list(&mut s, &root("a.vsdx"), action), None, "{action:?}");
    }
    assert_eq!(recent_names(&s), ["a.vsdx"]);
}

/// Five at most, newest first, and with words typed only the names that hold every word, in any case.
#[test]
fn the_search_lists_five_recent_drawings_whose_names_hold_every_word() {
    let mut s = with(&["Plan one.vsdx", "plan two.odg", "notes.diacraft", "Office PLAN.vsdx", "budget.vsdx", "site plan.vsdx", "plan b.vsdx"]);
    let names = |typed: &str, s: &RecentStore| search_rows(s, typed).iter().map(|e| name_text(&e.path)).collect::<Vec<_>>();
    assert_eq!(names("", &s), ["plan b.vsdx", "site plan.vsdx", "budget.vsdx", "Office PLAN.vsdx", "notes.diacraft"]);
    assert_eq!(names("  plan  ", &s), ["plan b.vsdx", "site plan.vsdx", "Office PLAN.vsdx", "plan two.odg", "Plan one.vsdx"]);
    assert_eq!(names("PLAN vsdx", &s), ["plan b.vsdx", "site plan.vsdx", "Office PLAN.vsdx", "Plan one.vsdx"]);
    assert_eq!(names("plan site", &s), ["site plan.vsdx"]);
    assert!(names("nothing", &s).is_empty());
    // Removed from the list, a drawing is no recent drawing.
    change_list(&mut s, &root("plan b.vsdx"), RowAction::Remove).unwrap();
    assert_eq!(names("plan b", &s), Vec::<String>::new());
}
