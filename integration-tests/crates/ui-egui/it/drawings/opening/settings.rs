//! The start's untouched drawing and the person's settings: the window makes its drawing before the settings are read, and what they do to it is no work of the person's.

use diacraft_engine::doc::lang;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};

use super::*;

/// Settings that move something in the session: what they set, and their text.
const SETTINGS: [(&str, &str); 6] = [
    ("nothing", ""),
    ("an author's name", "[interface]\nuser_name = \"Ana Prado\"\nuser_initials = \"AP\"\n"),
    ("snap strengths", "[snap]\nruler = 3\ngrid = 9\n"),
    ("editing languages", "[language]\nediting = [\"de-DE\", \"en-US\"]\n"),
    ("a dock", "[interface.docks.panes.size_position]\nopen = true\nside = \"left\"\n"),
    (
        "all of them",
        "[interface]\nuser_name = \"Ana Prado\"\n[snap]\ngrid = 9\n[language]\nediting = [\"ja-JP\"]\n[interface.docks.panes.comments]\nopen = true\nside = \"right\"\n",
    ),
];

/// The settings of a person whose system is in `locale` and whose `config.toml` holds `text`.
fn settings(locale: &str, text: &str) -> Profile<WindowPrefs> {
    let host = Arc::new(MemoryHost::default());
    if !text.is_empty() {
        host.set_config(text);
    }
    let (profile, report) = Profile::<WindowPrefs>::open_host(host, LocaleSource::Fixed(Some(locale.to_owned())));
    assert!(report.notes.is_empty(), "{text}: {:?}", report.notes);
    profile
}

/// [`window_near`] with settings, which the window is given last, as a start gives them.
fn window_with_settings(session: Session, plan: &Path, opens: &DocumentOpens, profile: Profile<WindowPrefs>) -> Window {
    let mut recent = RecentStore::in_memory();
    recent.add(plan).unwrap();
    let answer = plan.to_path_buf();
    let picker: FilePicker = Arc::new(move || Some(answer.clone()));
    let app = DiacraftApp::new(session, None).with_file_picker(picker).with_document_opens(opens.clone(), &egui::Context::default());
    window(app.with_prefs(profile).with_recent(recent))
}

/// The language that the drawing in front states, which New takes from the person's settings.
fn language(w: &Window) -> String {
    lang::document_language(w.state().session().document().unwrap(), None).as_str().to_owned()
}

/// In a language other than the one a drawing is made in without settings, every way to a drawing finds the start's place free.
#[test]
fn the_untouched_start_drawing_gives_way_in_another_language() {
    let dir = TempDir::new("open-over-start-language");
    let plan = saved(&dir, "plan.diacraft", 2);
    for (_, control, act, title) in ROWS {
        let opens = DocumentOpens::default();
        let mut w = window_with_settings(start_session(), &plan, &opens, settings("pt_BR.UTF-8", ""));
        assert_eq!(language(&w), "pt-BR", "{control}: the start's drawing was made again in the person's language");
        act(&mut w, &plan, &opens);
        w.rest();
        assert_eq!(drawings(&w), [((*title).to_owned(), false)], "{control}");
        assert_eq!(front(&w), 1, "{control}: it is the start's tab");
    }
}

#[test]
fn the_untouched_start_drawing_gives_way_whatever_the_settings_hold() {
    let dir = TempDir::new("open-over-start-settings");
    let plan = saved(&dir, "plan.diacraft", 2);
    for locale in ["en_US.UTF-8", "en_GB.UTF-8", "de_DE.UTF-8", "ja_JP.UTF-8", "pt_BR.UTF-8"] {
        for (what, text) in SETTINGS {
            let opens = DocumentOpens::default();
            let mut w = window_with_settings(start_session(), &plan, &opens, settings(locale, text));
            if text.contains("user_name") {
                assert_eq!(w.state().session().comment_author(), ("Ana Prado".to_owned(), "AP".to_owned()), "{locale}, {what}: the name was read");
            }
            open_by_the_dialog(&mut w);
            assert_eq!(drawings(&w), [("plan.diacraft".to_owned(), false)], "{locale}, {what}");
        }
    }
}

/// Cancel in the setup of a template leaves the start with the template's empty page, as it does without settings.
#[test]
fn cancel_in_a_setup_leaves_the_templates_page_in_another_language() {
    let dir = TempDir::new("open-cancel-language");
    let plan = saved(&dir, "plan.diacraft", 2);
    let mut w = window_with_settings(start_session(), &plan, &DocumentOpens::default(), settings("pt_BR.UTF-8", ""));
    create_from(&mut w, "organization_chart_wizard");
    press(&mut w, "wizard.cancel");
    w.rest();
    assert_eq!(titles(&w).len(), 1);
    assert_eq!(w.state().session().stencils().open_builtins(), ["orgchart"]);
}

/// A start drawing that somebody changed keeps its tab and its change: changed in the window, and changed before the window had its settings.
#[test]
fn a_changed_start_drawing_keeps_its_tab_in_another_language() {
    let dir = TempDir::new("open-changed-start-language");
    let plan = saved(&dir, "plan.diacraft", 2);
    let opens = DocumentOpens::default();

    let mut w = window_with_settings(start_session(), &plan, &opens, settings("pt_BR.UTF-8", ""));
    change(&mut w);
    open_by_the_dialog(&mut w);
    assert_eq!(drawings(&w), [("Drawing1".to_owned(), true), ("plan.diacraft".to_owned(), false)], "changed in the window");
    assert_eq!(shapes(&w, 1), 1);

    let mut session = start_session();
    session.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap();
    for (what, app) in [
        ("changed before the window", DiacraftApp::new(session, None)),
        ("changed before the settings", {
            let mut app = DiacraftApp::new(start_session(), None);
            app.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap();
            app
        }),
    ] {
        let answer = plan.clone();
        let picker: FilePicker = Arc::new(move || Some(answer.clone()));
        let mut w = window(app.with_file_picker(picker).with_prefs(settings("pt_BR.UTF-8", "[snap]\ngrid = 9\n")));
        open_by_the_dialog(&mut w);
        assert_eq!(drawings(&w), [("Drawing1".to_owned(), true), ("plan.diacraft".to_owned(), false)], "{what}");
        assert_eq!(shapes(&w, 1), 1, "{what}: with its change");
    }
}
