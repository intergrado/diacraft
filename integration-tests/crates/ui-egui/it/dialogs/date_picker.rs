//! The integration tests of `dialogs::date_picker`: the day Today writes, by the zone of the window. The browser has no zone database, so its zone is the engine's; a zone a test pins
//! in the window's store wins.

use std::sync::Arc;

use diacraft_engine::prefs::recent::TimeZone;
use diacraft_engine::prefs::{LocaleSource, RecentStore};
use diacraft_engine::test_support::zone::set_computer_zone;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{Browser, DiacraftApp, PageHost};

use crate::dialogs::shape_data::shape_data::{a_date_field, click_on, open_picker, value_of};
use crate::edit::text::editing::{drag_tile_to, shape_ids};
use crate::host::page_host::Page;
use crate::support::{Rest, Window, fast_window, run_command};

/// 2030-04-05 05:00 UTC: the fourth of April eleven hours west, and the fifth from there eastwards.
const NOW: i64 = 1_901_595_600;

fn zone(hours: i8) -> TimeZone {
    TimeZone::fixed(jiff::tz::offset(hours))
}

/// A window of the browser version, whose date fields' Today is read, with one date field `When` on one selected shape.
fn browser_window(store: RecentStore) -> (Window, u32) {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session.pin_clock(Some(NOW));
    let host: Arc<dyn PageHost> = Page::new(Browser::Chromium);
    let app = DiacraftApp::new(session, None)
        .with_inline_pictures(bundled_drawer())
        .with_date_locale(LocaleSource::Fixed(Some("en_US.UTF-8".to_owned())))
        .with_recent(store)
        .with_page_host(host);
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "view.zoom", serde_json::json!({"percent": 100}));
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    a_date_field(&mut w, id, "");
    (w, id)
}

/// Today's date as the calendar writes it.
fn today_of(w: &mut Window, id: u32) -> String {
    open_picker(w);
    click_on(w, "datepicker.today");
    value_of(w, id, "When")
}

#[test]
fn in_the_browser_version_today_is_the_day_of_the_engines_zone() {
    set_computer_zone(Some(zone(-11)));
    let (mut w, id) = browser_window(RecentStore::in_memory());
    assert_eq!(today_of(&mut w, id), "2030-04-04T00:00:00");
    set_computer_zone(None);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_zone_the_store_is_given_wins_in_the_browser_version_too() {
    set_computer_zone(Some(zone(-11)));
    let (mut w, id) = browser_window(RecentStore::in_memory().with_zone(zone(14)));
    assert_eq!(today_of(&mut w, id), "2030-04-05T00:00:00");
    set_computer_zone(None);
}
