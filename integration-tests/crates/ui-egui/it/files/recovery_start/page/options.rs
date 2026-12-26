//! AutoRecover's row on the Save page of File, Options in the browser: a number of its own, two at first, and a question about the
//! copies the browser keeps when the box is cleared. Every profile is in a memory host.

use std::sync::Arc;
use std::time::Duration;

use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_ui_egui::{DiacraftApp, RecoveryStore, start_session};
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use super::storage::Storage;
use super::visit::Visit;
use super::{SIZE, change, leave_a_copy, pass_the_interval, visit};
use crate::edit::text::editing::{key, type_text};
use crate::files::recovery_start::copies;
use crate::support::{Rest, Window, press, run_command, window};

/// The question about the copies that the browser keeps of other visits.
const QUESTION: &str = "Remove the recovery copies this browser keeps too?";

/// The minutes between copies as the window state says them (0: off).
fn interval(w: &Window) -> u64 {
    w.state().window_state()["recovery"]["interval"].as_u64().unwrap()
}

/// A window of `size` points in a page whose settings are in `host`.
fn open(host: &Arc<MemoryHost>, size: [f32; 2]) -> Window {
    let (profile, _) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    let store: Arc<dyn RecoveryStore> = Visit::of(&Storage::new());
    let mut w = window(DiacraftApp::new(start_session(), None).with_prefs(profile).with_recovery_store(store), size);
    w.rest();
    w
}

/// Clears AutoRecover's box in File, Options, and presses OK.
fn clear_the_box(w: &mut Window) {
    run_command(w, "window.options", json!({"tab": "Save"}));
    press(w, "options.recovery");
    press(w, "options.ok");
    w.rest();
    assert_eq!(interval(w), 0);
}

/// The page has AutoRecover's row, ticked with two minutes, and says where the copies are. The box of the last version is the desktop's.
#[test]
fn the_save_page_holds_the_row_alone_with_two_minutes() {
    let mut w = open(&Arc::default(), SIZE);
    assert_eq!(interval(&w), 2);
    run_command(&mut w, "window.options", json!({"tab": "Save"}));
    assert_eq!(w.state().options_dialog_recovery(), Some((true, "2".to_owned())));
    assert!(w.state().element("options.keepLastVersion").is_none());
    assert!(w.query_by_label_contains("The copies are in this browser's own storage on your computer.").is_some());
    assert_eq!(w.state().ui_panics(), 0);
}

/// The number of the browser and the one of the desktop program are two settings: neither changes the other, and each comes into its range.
#[test]
fn the_number_of_the_browser_is_its_own() {
    let host = Arc::new(MemoryHost::default());
    let mut w = open(&host, SIZE);
    run_command(&mut w, "window.recoveryInterval", json!({"minutes": 5}));
    w.state_mut().prefs_mut().unwrap().flush().unwrap();
    let text = host.config_text().unwrap();
    assert!(text.lines().any(|line| line == "browser_recovery_minutes = 5"), "{text}");
    assert!(text.lines().any(|line| line == "recovery_minutes = 10"), "the desktop program's number stays: {text}");
    assert_eq!(interval(&open(&host, SIZE)), 5, "the next visit reads it");
    let (profile, _) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    let mut desktop = window(DiacraftApp::new(start_session(), None).with_prefs(profile), SIZE);
    desktop.rest();
    assert_eq!(interval(&desktop), 10);

    host.set_config("[interface]\nbrowser_recovery_minutes = 500\n");
    let (profile, report) = Profile::<WindowPrefs>::open_host(host, LocaleSource::Fixed(None));
    assert!(report.notes.iter().any(|note| note.contains("AutoRecover") && note.contains("120")), "{:?}", report.notes);
    assert_eq!(profile.get().interface.browser_recovery_minutes, 120);
}

/// Clearing the box takes the copies of this page's drawings away at once, and asks about those of other visits: Remove takes them, Keep leaves them.
#[test]
fn clearing_the_box_removes_and_asks() {
    for (answer, left) in [("recovery.ask.remove", 0), ("recovery.ask.keep", 1)] {
        let storage = Storage::new();
        leave_a_copy(&storage);
        let (mut w, _page) = visit(&storage);
        press(&mut w, "recovery.later");
        change(&mut w, 2.0);
        pass_the_interval(&mut w);
        assert_eq!(storage.len(), 2, "one of the last visit and one of this");
        clear_the_box(&mut w);
        assert_eq!(storage.len(), 1, "the one of this page is gone before the answer");
        assert!(w.query_by_label(QUESTION).is_some());
        press(&mut w, answer);
        w.rest();
        assert!(w.query_by_label(QUESTION).is_none(), "{answer}");
        assert_eq!((storage.len(), copies(&w)), (left, left as u64), "{answer}");
        change(&mut w, 4.0);
        pass_the_interval(&mut w);
        assert_eq!(storage.len(), left, "{answer}: no copy is written while the box is clear");
    }
}

/// With no copy of another visit there is nothing to ask.
#[test]
fn clearing_the_box_asks_nothing_where_the_list_is_empty() {
    let storage = Storage::new();
    let (mut w, _page) = visit(&storage);
    clear_the_box(&mut w);
    assert!(w.query_by_label(QUESTION).is_none());
}

/// Copies that are turned on again start with the drawing as it is: the version that had a copy before gets one again, though nothing changed since.
#[test]
fn turning_the_copies_on_again_writes_the_drawing_again() {
    let storage = Storage::new();
    let (mut w, _page) = visit(&storage);
    change(&mut w, 2.0);
    pass_the_interval(&mut w);
    assert_eq!(storage.len(), 1);
    run_command(&mut w, "window.recoveryInterval", json!({"minutes": 0}));
    assert_eq!(storage.len(), 0);
    run_command(&mut w, "window.recoveryInterval", json!({"minutes": 1}));
    w.advance(Duration::from_secs(60));
    w.rest();
    assert_eq!(storage.len(), 1);
}

/// Presses Tab until the control named `name` has the keyboard.
fn tab_to(w: &mut Window, name: &str) {
    for _ in 0..80 {
        let wanted = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect;
        let focused = w.ctx.memory(|memory| memory.focused()).and_then(|id| w.ctx.read_response(id)).map(|response| response.rect);
        if focused.is_some_and(|rect| wanted.contains(rect.center())) {
            return;
        }
        key(w, Key::Tab, Modifiers::NONE);
    }
    panic!("Tab does not reach {name}");
}

/// In a window as narrow as a phone the page is reached, its box is cleared and ticked, and its number is typed, with the keyboard alone.
#[test]
fn the_row_is_worked_by_keys_alone_in_a_narrow_window() {
    let mut w = open(&Arc::default(), [360.0, 640.0]);
    run_command(&mut w, "window.options", json!({}));
    tab_to(&mut w, "options.page.Save");
    key(&mut w, Key::Space, Modifiers::NONE);
    tab_to(&mut w, "options.recovery");
    key(&mut w, Key::Space, Modifiers::NONE);
    assert_eq!(w.state().options_dialog_recovery(), Some((false, "2".to_owned())));
    key(&mut w, Key::Space, Modifiers::NONE);
    assert_eq!(w.state().options_dialog_recovery(), Some((true, "2".to_owned())));
    tab_to(&mut w, "options.recoveryMinutes");
    key(&mut w, Key::A, Modifiers::COMMAND);
    type_text(&mut w, "7");
    let row = w.state().element("options.recoveryMinutes").unwrap().rect;
    assert!(row.left() >= 0.0 && row.right() <= 360.0, "{row:?}");
    tab_to(&mut w, "options.ok");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(w.state().options_dialog_tab().is_none());
    assert_eq!(interval(&w), 7);
    assert_eq!(w.state().ui_panics(), 0);
}
