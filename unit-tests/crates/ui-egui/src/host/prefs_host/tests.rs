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

/// The colors used last come from a file a person edits: an entry that is no `#rrggbb` color, stands twice or is past the tenth is dropped when it is read, with one note.
#[test]
fn a_recent_color_that_is_no_color_is_dropped_with_a_note() {
    let host = Arc::new(MemoryHost::default());
    let mut entries = vec!["#ff0000".to_owned(), "red-ish".to_owned(), String::new(), "#ff0000".to_owned()];
    entries.extend((1..=12u8).map(|n| format!("#0000{n:02x}")));
    let quoted: Vec<String> = entries.iter().map(|entry| format!("{entry:?}")).collect();
    host.set_config(&format!("[interface]\nrecent_colors = [{}]\n", quoted.join(", ")));
    let (profile, report) = Profile::<WindowPrefs>::open_host(host, LocaleSource::Fixed(None));
    let value = serde_json::to_value(profile.get()).unwrap();
    let mut kept = vec!["#ff0000".to_owned()];
    kept.extend((1..=9u8).map(|n| format!("#0000{n:02x}")));
    assert_eq!(value["interface"]["recent_colors"], serde_json::json!(kept));
    assert!(report.notes.iter().any(|n| n.contains("interface.recent_colors")), "{:?}", report.notes);

    // A list of a person's own, with a color in capitals and a repeated entry: lowercase once each, then silent.
    let interface = serde_json::from_value(serde_json::json!({"recent_colors": ["#FF0000", "#ff0000", "#00ff00", "bad"]})).unwrap();
    let mut prefs = WindowPrefs { interface, ..WindowPrefs::default() };
    let notes = prefs.sanitize();
    let value = serde_json::to_value(&prefs).unwrap();
    assert_eq!(value["interface"]["recent_colors"], serde_json::json!(["#ff0000", "#00ff00"]));
    assert!(notes.len() == 1 && notes.iter().all(|n| n.contains("interface.recent_colors")), "{notes:?}");
    assert!(prefs.sanitize().is_empty(), "a list of its own is silent");
}

#[test]
fn recent_colors_are_written_and_read_back_and_an_unknown_key_stays() {
    let host = Arc::new(MemoryHost::default());
    host.set_config("[interface]\nfrom_a_later_build = 3\n");
    let open = || Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None)).0;
    let mut app = DiacraftApp::new(Session::new(), None).with_prefs(open());
    let interface: InterfacePrefs = serde_json::from_value(serde_json::json!({"recent_colors": ["#aabbcc", "#001122"]})).unwrap();
    app.prefs_mut().unwrap().update(|p| p.interface = interface);
    app.flush_prefs();
    let text = host.config_text().unwrap();
    assert!(text.contains("recent_colors = [\"#aabbcc\", \"#001122\"]") && text.contains("from_a_later_build = 3"), "{text}");
    let value = serde_json::to_value(open().get()).unwrap();
    assert_eq!(value["interface"]["recent_colors"], serde_json::json!(["#aabbcc", "#001122"]));
}

/// The Developer tab is the person's setting, apart from Run in developer mode: off at first, kept with the settings, read by the next window, and kept for the run
/// by a window with no settings.
#[test]
fn developer_tab_is_off_unless_set_and_is_kept_with_the_settings() {
    let host = Arc::new(MemoryHost::default());
    host.set_config("[interface]\nrecent_count = 3\n");
    let open = || Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None)).0;
    let mut app = DiacraftApp::new(Session::new(), None).with_prefs(open());
    assert_eq!(app.window_state()["developerTab"], serde_json::json!(false), "a file with no key reads off");
    app.execute("window.developer", &serde_json::json!({"on": true})).expect("the command");
    assert_eq!(app.window_state()["developerTab"], serde_json::json!(true));
    assert!(!app.developer_mode(), "Run in developer mode stays off");
    app.flush_prefs();
    let text = host.config_text().unwrap();
    assert!(text.contains("developer_tab = true"), "{text}");
    let next = DiacraftApp::new(Session::new(), None).with_prefs(open());
    assert_eq!(next.window_state()["developerTab"], serde_json::json!(true), "the next window reads it");
    assert!(!next.developer_mode(), "Run in developer mode stays off");
    let mut bare = DiacraftApp::new(Session::new(), None);
    assert_eq!(bare.window_state()["developerTab"], serde_json::json!(false));
    bare.execute("window.developer", &serde_json::json!({"on": true})).expect("the command");
    assert_eq!(bare.window_state()["developerTab"], serde_json::json!(true));
}

/// A settings file with no Developer tab, or a word that is neither true nor false, reads it off with no note.
#[test]
fn a_settings_file_without_developer_tab_or_a_word_reads_it_off_without_a_note() {
    for entry in [None, Some("developer_tab = \"yes\""), Some("developer_tab = \"true\""), Some("developer_tab = 1")] {
        let host = Arc::new(MemoryHost::default());
        let config = match entry {
            Some(line) => format!("[interface]\n{line}\n"),
            None => "[interface]\n".to_owned(),
        };
        host.set_config(&config);
        let (profile, report) = Profile::<WindowPrefs>::open_host(host, LocaleSource::Fixed(None));
        assert!(report.notes.is_empty(), "{entry:?}: {:?}", report.notes);
        assert!(report.sentence().is_none(), "{entry:?}: {report:?}");
        let value = serde_json::to_value(profile.get()).unwrap();
        assert_eq!(value["interface"]["developer_tab"], serde_json::json!(false), "{entry:?}: {value}");
    }
}
