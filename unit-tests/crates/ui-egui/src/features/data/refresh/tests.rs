use super::*;

#[test]
fn a_short_path_shows_whole() {
    assert_eq!(path_shown("/home/ann/costs.csv"), "/home/ann/costs.csv");
}

#[test]
fn a_long_path_keeps_its_beginning_and_the_files_name() {
    let path = format!("/home/{}/costs.csv", "a".repeat(2_000));
    let said = path_shown(&path);
    assert!(said.starts_with("/home/aaa"), "{said}");
    assert!(said.ends_with("aaa/costs.csv"), "{said}");
    assert!(said.contains(" ... "), "{said}");
    assert!(said.chars().count() <= PATH_SHOWN + 8, "{}", said.chars().count());
}

#[test]
fn a_mark_that_reorders_text_and_a_control_show_as_escapes() {
    let said = path_shown("/home/ann/\u{202e}vsc.exe\u{1b}[2J");
    assert!(!said.contains('\u{202e}') && !said.contains('\u{1b}'), "{said}");
    assert!(said.contains("\\u{202e}"), "{said}");
}

#[test]
fn a_time_is_shown_to_the_minute_in_utc() {
    assert_eq!(when_shown(Some("2026-12-11T20:15:42")), "2026-12-11 20:15 UTC");
    assert_eq!(when_shown(None), "Never");
}

#[test]
fn the_sentences_of_a_refresh_stay_as_they_were() {
    let table = [(0, "Refreshed 0 data sets."), (1, "Refreshed 1 data set."), (2, "Refreshed 2 data sets.")];
    for (done, said) in table {
        assert_eq!(refreshed_words(done), said, "{done}");
    }
}
