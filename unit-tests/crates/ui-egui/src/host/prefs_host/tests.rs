use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::prefs::Prefs;

use super::*;

#[test]
fn collapse_search_is_off_unless_set_and_is_kept_with_the_settings() {
    assert!(!InterfacePrefs::default().collapse_search);
    let host = Arc::new(MemoryHost::default());
    host.set_config("[interface]\nrecent_count = 3\n");
    let open = || Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None)).0;
    let mut app = DiacraftApp::new(Session::new(), None).with_prefs(open());
    assert!(!app.search_collapsed(), "a file with no key reads off");
    app.set_search_collapsed(true);
    assert!(app.search_collapsed());
    app.flush_prefs();
    assert!(host.config_text().unwrap().contains("collapse_search = true"));
    assert!(DiacraftApp::new(Session::new(), None).with_prefs(open()).search_collapsed(), "the next window reads it");
    // A window with no settings keeps the choice for the run.
    let mut bare = DiacraftApp::new(Session::new(), None);
    assert!(!bare.search_collapsed());
    bare.set_search_collapsed(true);
    assert!(bare.search_collapsed());
}

/// The language of the window's words comes from a file a person edits: a text that is no language tag (a long one, an empty one, one with a blank, a
/// quote or a control character inside) is `auto` again, with a note in words, so that the window never reads more than a short tag each frame. A tag
/// DiaCraft has no labels for stays as written, and its labels show in English. A word the format of dates does not know is the system's.
#[test]
fn a_language_that_is_no_tag_and_a_format_that_is_no_word_are_the_defaults_with_a_note() {
    let bad = [
        "x".repeat(36),
        "de".repeat(500),
        String::new(),
        " ".repeat(1 << 16),
        "de DE".to_owned(),
        "\"de\"".to_owned(),
        "de\u{0}".to_owned(),
        "d\u{e9}".to_owned(),
    ];
    for value in bad {
        let mut prefs = WindowPrefs::default();
        prefs.interface.language.clone_from(&value);
        let notes = prefs.sanitize();
        assert_eq!(prefs.interface.language, "auto", "{value:?}");
        assert!(notes.len() == 1 && notes.iter().all(|n| n.contains("interface.language")), "{value:?}: {notes:?}");
    }
    let good = ["en", "auto", "AUTO", " de ", "de-DE", "pt_BR.UTF-8", "sr_RS@latin", "pt", "zz", &"x".repeat(35)];
    for value in good {
        let mut prefs = WindowPrefs::default();
        prefs.interface.language = value.to_owned();
        assert!(prefs.sanitize().is_empty(), "{value:?}");
        assert_eq!(prefs.interface.language, value);
    }
    for value in ["system", "language"] {
        let mut prefs = WindowPrefs::default();
        prefs.interface.region = value.to_owned();
        assert!(prefs.sanitize().is_empty(), "{value:?}");
    }
    let mut prefs = WindowPrefs::default();
    prefs.interface.region = "Language".to_owned();
    let notes = prefs.sanitize();
    assert!(notes.len() == 1 && notes.iter().all(|n| n.contains("interface.region")), "{notes:?}");
    assert_eq!(prefs.interface.region, "system");
    // From the file: the note reaches the person, and the window shows English when the system says no language.
    let host = Arc::new(MemoryHost::default());
    host.set_config(&format!("schema_version = 1\n[interface]\nlanguage = \"{}\"\n", "de".repeat(500)));
    let (profile, report) = Profile::<WindowPrefs>::open_host(host, LocaleSource::Fixed(None));
    assert!(report.notes.iter().any(|n| n.contains("interface.language")), "{:?}", report.notes);
    let app = DiacraftApp::new(Session::new(), None).with_prefs(profile);
    assert_eq!(app.display_language_code(), "en");
}

/// The symbols used last come from a file a person edits: an entry that is not one character, or is a control, goes when it is read, with one note.
#[test]
fn a_recent_symbol_that_is_not_one_character_is_dropped_with_a_note() {
    let mut prefs = WindowPrefs::default();
    prefs.interface.recent_symbols = ["ab", "", "\n", "\u{a9}", "\u{a9}", "\u{a0}"].map(String::from).to_vec();
    let notes = prefs.sanitize();
    assert_eq!(prefs.interface.recent_symbols, ["\u{a9}", "\u{a0}"]);
    assert!(notes.len() == 1 && notes.iter().all(|n| n.contains("interface.recent_symbols")), "{notes:?}");
    prefs.interface.recent_symbols = ('a'..='z').map(String::from).collect();
    assert_eq!(prefs.sanitize().len(), 1);
    assert_eq!(prefs.interface.recent_symbols.len(), 16, "the last sixteen");
    assert_eq!(prefs.interface.recent_symbols.first().map(String::as_str), Some("a"), "the newest stand first");
    assert!(prefs.sanitize().is_empty(), "a list of its own is silent");
    // From the file, `ab`, an empty entry, a line feed and the copyright sign: the sign alone.
    let host = Arc::new(MemoryHost::default());
    host.set_config("[interface]\nrecent_symbols = [\"ab\", \"\", \"\\n\", \"\u{a9}\"]\n");
    let (profile, report) = Profile::<WindowPrefs>::open_host(host, LocaleSource::Fixed(None));
    assert_eq!(profile.get().interface.recent_symbols, ["\u{a9}"]);
    assert!(report.notes.iter().any(|n| n.contains("interface.recent_symbols")), "{:?}", report.notes);
}

#[test]
fn recent_symbols_are_written_and_read_back_and_an_unknown_key_stays() {
    let host = Arc::new(MemoryHost::default());
    host.set_config("[interface]\nfrom_a_later_build = 3\n");
    let open = || Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None)).0;
    let mut app = DiacraftApp::new(Session::new(), None).with_prefs(open());
    app.prefs_mut().unwrap().update(|p| p.interface.recent_symbols = vec!["\u{2014}".to_owned(), "\u{a9}".to_owned()]);
    app.flush_prefs();
    let text = host.config_text().unwrap();
    assert!(text.contains("recent_symbols") && text.contains("from_a_later_build = 3"), "{text}");
    assert_eq!(open().get().interface.recent_symbols, ["\u{2014}", "\u{a9}"]);
}
