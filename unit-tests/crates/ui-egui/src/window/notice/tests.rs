use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::stencil::store::{Provider, Want, with_provider};
use serde_json::json;

use super::*;
use crate::commands::refusal::refusal_reason;
use crate::host::stencil_host::{StencilFetch, StencilHost};

/// A page whose files never come.
struct Silent;

impl StencilHost for Silent {
    fn want(&self, _: &egui::Context, _: &Want) {}

    fn state(&self, _: &str) -> StencilFetch {
        StencilFetch::Waiting
    }

    fn release(&self, _: &str) {}
}

#[test]
fn a_notice_ends_its_lifetime_after_it_is_shown_and_never_wraps() {
    assert_eq!(ends_at(Duration::ZERO), LIFETIME);
    assert_eq!(ends_at(Duration::from_secs(3)), Duration::from_secs(3) + LIFETIME);
    assert_eq!(ends_at(Duration::MAX), Duration::MAX, "held at the end of time");
}

#[test]
fn a_change_or_a_window_command_ends_a_notice_and_a_query_or_an_unknown_id_does_not() {
    for id in ["file.new", "shape.drop", "edit.undo", "snap.set", "view.zoomIn", "window.pane", "page.select"] {
        assert!(ends_a_notice(id), "{id}");
    }
    for id in ["document.inspect", "file.status", "app.version", "template.list", "no.such.command"] {
        assert!(!ends_a_notice(id), "{id}");
    }
}

#[test]
fn a_command_that_waits_for_a_stencil_is_loading_in_any_language() {
    let catalogs =
        diacraft_i18n::install(diacraft_i18n::Catalogs::from_owned("de", "@msg\t{title} is not loaded yet.\t{title} ist noch nicht geladen.\n"));
    assert!(catalogs.problems().is_empty(), "{:?}", catalogs.problems());
    diacraft_i18n::set_language(catalogs.lang("de").unwrap());
    with_provider(&Provider::fetched(), || {
        let mut session = Session::new();
        session.execute("file.new", &json!({})).unwrap();
        let mut app = DiacraftApp::new(session, None).with_stencil_host(Arc::new(Silent));
        let refused = app.execute("shape.drop", &json!({"page": 1, "master": "arrows.simple", "x": 4.0, "y": 4.0})).unwrap_err();
        assert_eq!(refusal_words(&refused), "Arrow Shapes ist noch nicht geladen.");
        for said in [refusal_words(&refused), refused.to_string(), format!("Nothing was added: {}", refusal_reason(&refused))] {
            app.set_notice(&said);
            assert_eq!(app.notice(), Some("Loading Arrow Shapes…"), "{said}");
        }
        app.set_notice("Arrow Shapes");
        assert_eq!(app.notice(), Some("Arrow Shapes"), "a notice of something else stays");
    });
}

/// The words after an update give way to any other notice; time does not take them.
#[test]
fn the_words_after_an_update_give_way_to_another_notice() {
    let mut app = DiacraftApp::new(Session::new(), None);
    app.set_update_notice("DiaCraft was updated to 9.9.9. What's new");
    app.expire_notice();
    assert_eq!(app.notice(), Some("DiaCraft was updated to 9.9.9. What's new"), "nothing expires it");
    app.set_notice("The address was copied.");
    assert_eq!(app.notice(), Some("The address was copied."));
}
