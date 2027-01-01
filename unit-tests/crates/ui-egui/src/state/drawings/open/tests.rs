use std::sync::Arc;

use diacraft_engine::startup_wizard::Progress;
use diacraft_engine::stencil::Units;
use diacraft_testkit::fixtures::blank_session;
use serde_json::json;

use super::*;
use crate::window::launch::start_session;

/// A window on a drawing with a change that is not saved.
fn changed() -> DiacraftApp {
    let mut app = DiacraftApp::new(blank_session(), None);
    app.execute("page.add", &json!({})).unwrap();
    app
}

fn titles(app: &DiacraftApp) -> Vec<String> {
    let list = app.drawings_state()["list"].clone();
    list.as_array().unwrap().iter().map(|drawing| drawing["title"].as_str().unwrap().to_owned()).collect()
}

/// `file.new` runs in the new session with the settings of the person as they are then, and not with those of a fresh one.
#[test]
fn a_new_drawing_is_made_with_the_persons_settings() {
    let mut app = changed();
    app.session.set_apply_theme_to_new_shapes(false);
    assert!(!app.session_beside().apply_theme_to_new_shapes());
    app.new_in_a_tab(&json!({})).unwrap();
    assert_eq!(titles(&app), ["Drawing1", "Drawing2"]);
    assert!(!app.session.apply_theme_to_new_shapes());
}

#[test]
fn a_template_that_is_refused_leaves_no_tab_and_the_words_are_shown() {
    let mut app = changed();
    app.ask_then(&Context::default(), Then::Template("no_such_template".to_owned(), Units::Metric, None));
    assert_eq!(titles(&app), ["Drawing1"]);
    assert!(app.open_error().is_some_and(|words| words.contains("no_such_template")), "{:?}", app.open_error());
}

/// A dialog is about the drawing in front, so no other comes to the front while one is up, and nothing is made or read for one that could not be shown.
#[test]
fn a_dialog_holds_a_new_and_an_open_back() {
    let mut app = changed();
    app.saving.asking = Some(Then::Close);
    for then in [Then::New, Then::Open("plan.diacraft".into())] {
        app.notice = None;
        app.ask_then(&Context::default(), then.clone());
        assert_eq!(app.notice(), Some("Finish or close what is open first."), "{then:?}");
        assert!(app.opening_now().is_none() && titles(&app) == ["Drawing1"], "{then:?}");
    }
}

#[test]
fn the_drawing_of_a_setup_comes_in_a_tab_and_over_the_untouched_start_in_its_place() {
    let made = || {
        let params = json!({"template": "organization_chart_wizard", "wizard": {"empty": true}});
        Prepared::create(params, Arc::new(Progress::default()), true).unwrap()
    };
    let mut app = changed();
    app.show_prepared(made()).unwrap();
    assert_eq!(titles(&app), ["Drawing1", "Drawing2"]);
    let mut app = DiacraftApp::new(start_session(), None);
    app.show_prepared(made()).unwrap();
    assert_eq!(titles(&app), ["Drawing2"]);
    assert_eq!(app.session.stencils().open_builtins(), ["orgchart"]);
}

/// The refusal of a setup stands in the setup, which covers the message over the drawing.
#[test]
fn a_setup_says_itself_why_its_drawing_is_not_made() {
    let mut app = changed();
    let setup = crate::backstage::startup_wizard::Setup::new(&app, "organization_chart_wizard", Units::Metric, None);
    app.ui.new_page.wizard = setup;
    app.say_not_made("There is no room.".to_owned());
    assert_eq!(app.ui.new_page.wizard.as_ref().and_then(|setup| setup.error.as_deref()), Some("There is no room."));
    assert_eq!(app.open_error(), None);
}
