//! A change of the page on view is an undo step, Go To Page: every way a person changes the page makes one, a program's command
//! none, a command that makes a step holds the page in it, and Presentation Mode makes one when it ends on another page than it began on.

use std::sync::{Arc, Mutex};

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::accesskit::Role;
use egui::{Key, Modifiers, ViewportCommand, ViewportEvent, ViewportId};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::edit::text::editing::key;
use crate::files::saving::{ctrl, window_with_save};
use crate::support::{Rest, TempDir, Window, call, commands, controlled, fast_window, press, run_command};

/// A drawing of the pages Page-1, with a rectangle whose link goes to Page-2, and Page-2, with a rectangle that holds "zebra", has a comment and no alternative text. → (session, the two
/// pages, the two rectangles, the comment)
struct Drawing {
    session: Session,
    first: u32,
    second: u32,
    linked: u32,
    found: u32,
    comment: u32,
}

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn drawing() -> Drawing {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let first = s.document().unwrap().pages.get(0).unwrap().id;
    let second = id_of(&s.execute("page.add", &json!({})).unwrap());
    let linked = id_of(&s.execute("shape.drop", &json!({"master": "rectangle", "page": first, "x": 3.0, "y": 5.0})).unwrap());
    let found = id_of(&s.execute("shape.drop", &json!({"master": "rectangle", "page": second, "x": 3.0, "y": 5.0})).unwrap());
    s.execute("shape.set_text", &json!({"id": found, "page": second, "text": "zebra"})).unwrap();
    let link = json!([{"sub_address": s.document().unwrap().page(second).unwrap().name.to_string()}]);
    s.execute("hyperlink.add", &json!({"ids": [linked], "page": first, "links": link})).unwrap();
    let answer = s.execute("comment.add", &json!({"text": "look", "id": found, "page": second})).unwrap();
    let comment = id_of(&answer["comment"]);
    Drawing { session: s, first, second, linked, found, comment }
}

fn window_of(s: Session) -> Window {
    let mut w = fast_window(DiacraftApp::new(s, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    w.rest();
    w
}

fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn redo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.redo_len())
}

fn label(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

fn on_view(w: &mut Window) -> u32 {
    w.state_mut().current_page().unwrap()
}

/// Clicks the tab of page `page`.
fn click_tab(w: &mut Window, page: u32) {
    press(w, &format!("page-tab.{page}"));
    w.rest();
}

/// Each way a person goes to another page is one Go To Page step: one Undo goes back with nothing selected and takes nothing else back, and one Redo goes there again.
#[test]
fn every_way_of_going_to_another_page_is_one_step_that_goes_there_and_back() {
    type Way = fn(&mut Window, &Drawing);
    let ways: [(&str, Way); 7] = [
        ("a page tab clicked", |w, d| click_tab(w, d.second)),
        ("the All Pages list", |w, d| {
            press(w, "page-tabs.all");
            w.rest();
            press(w, &format!("all-pages.{}", d.second));
            w.rest();
        }),
        ("the command of the window's page tabs", |w, d| run_command(w, "page.select", json!({"id": d.second}))),
        ("a link followed", |w, d| run_command(w, "window.followLink", json!({"id": d.linked}))),
        ("a comment shown", |w, d| run_command(w, "window.showComment", json!({"comment": d.comment}))),
        ("an accessibility finding shown", |w, d| {
            run_command(w, "window.showFinding", json!({"rule": "alt_text_missing_on_shape", "page": d.second, "shape": d.found}));
        }),
        ("Find on another page", |w, _| run_command(w, "window.find", json!({"what": "zebra", "scope": "all", "action": "next"}))),
    ];
    for (way, go) in ways {
        let mut d = drawing();
        let session = std::mem::replace(&mut d.session, Session::new());
        let mut w = window_of(session);
        run_command(&mut w, "page.select", json!({"id": d.first}));
        let was = steps(&w);
        go(&mut w, &d);
        w.rest();
        assert_eq!((on_view(&mut w), steps(&w), label(&w).as_deref()), (d.second, was + 1, Some("Go To Page")), "{way}: one step");
        run_command(&mut w, "edit.undo", json!({}));
        assert_eq!((on_view(&mut w), steps(&w)), (d.first, was), "{way}: the Undo goes back");
        assert!(w.state().selection().is_empty(), "{way}: nothing is selected");
        run_command(&mut w, "edit.redo", json!({}));
        assert_eq!((on_view(&mut w), steps(&w)), (d.second, was + 1), "{way}: the Redo goes there again");
        assert!(w.state().selection().is_empty(), "{way}: nothing is selected");
        assert_eq!(w.state().ui_panics(), 0, "{way}");
    }
}

/// The Quick Access Toolbar says what it takes back, and the answer of the step is the page and nothing selected.
#[test]
fn the_toolbar_says_undo_go_to_page_and_the_undo_answers_the_page_with_nothing_selected() {
    let d = drawing();
    let mut w = window_of(d.session);
    click_tab(&mut w, d.second);
    w.get_by_role_and_label(Role::Button, "Undo Go To Page");
    let answer = w.state_mut().execute("edit.undo", &json!({})).unwrap();
    assert_eq!(answer, json!({"label": "Go To Page", "selected": [], "page": d.first}));
    w.rest();
    w.get_by_role_and_label(Role::Button, "Redo Go To Page");
}

#[test]
fn a_click_on_the_tab_of_the_page_on_view_is_no_step() {
    let d = drawing();
    let mut w = window_of(d.session);
    let was = steps(&w);
    let page = on_view(&mut w);
    click_tab(&mut w, page);
    run_command(&mut w, "page.select", json!({"id": page}));
    assert_eq!(steps(&w), was);
}

/// A shape moved and taken back leaves a step to redo; a change of page is a new step, so it ends the redo steps.
#[test]
fn a_change_of_page_ends_the_redo_steps() {
    let d = drawing();
    let mut w = window_of(d.session);
    run_command(&mut w, "shape.move", json!({"ids": [d.linked], "dx": 1.0, "dy": 0.0}));
    key(&mut w, Key::Z, ctrl());
    assert_eq!(redo_steps(&w), 1, "the fixture: a step to redo");
    click_tab(&mut w, d.second);
    assert_eq!((redo_steps(&w), label(&w).as_deref()), (0, Some("Go To Page")));
}

/// A drawing that was saved is not unsaved by a change of page, and closing it asks nothing.
#[test]
fn a_change_of_page_leaves_a_saved_drawing_saved() {
    let dir = TempDir::new("page-step-saved");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let mut w = window_with_save(&dir.file("two.diacraft"), &asked);
    let second = id_of(&w.state_mut().execute("page.add", &json!({})).unwrap());
    w.rest();
    key(&mut w, Key::S, ctrl());
    assert!(!w.state().is_dirty(), "the fixture: saved");
    let first = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    let was = steps(&w);
    click_tab(&mut w, second);
    click_tab(&mut w, first);
    assert_eq!((steps(&w), label(&w).as_deref()), (was + 2, Some("Go To Page")), "two steps");
    assert!(!w.state().is_dirty(), "a change of page is no change of the drawing");
    assert!(!w.state().window_title().starts_with('*'));
    w.input_mut().viewports.entry(ViewportId::ROOT).or_default().events.push(ViewportEvent::Close);
    w.step();
    assert!(!w.state().prompt_open(), "closing asks nothing");
    assert!(!commands(&w).iter().any(|c| matches!(c, ViewportCommand::CancelClose)));
}

/// A program's command is no step; a click a program sends through the window's test channel is a click.
#[test]
fn a_programs_page_select_is_no_step_and_a_click_after_it_is_one() {
    let (mut w, tx) = controlled();
    let send = |w: &mut Window, command: &str, params: Value| call(w, &tx, "engine.execute", json!({"command": command, "params": params})).unwrap();
    send(&mut w, "file.new", json!({}));
    let first = on_view(&mut w);
    let second = id_of(&send(&mut w, "page.add", json!({})));
    let third = id_of(&send(&mut w, "page.add", json!({})));
    let was = steps(&w);
    send(&mut w, "page.select", json!({"id": second}));
    send(&mut w, "page.select", json!({"id": first}));
    send(&mut w, "page.select", json!({"id": second}));
    assert_eq!(steps(&w), was, "a program's change of page is no step");
    w.rest();
    call(&mut w, &tx, "ui.click", json!({"element": format!("page-tab.{third}")})).unwrap();
    w.rest();
    assert_eq!((on_view(&mut w), steps(&w), label(&w).as_deref()), (third, was + 1, Some("Go To Page")));
}

/// Insert, Duplicate and Delete of a page are one step each: the page on view is part of that step, whatever the route.
#[test]
fn insert_duplicate_and_delete_of_a_page_are_one_step_each() {
    let d = drawing();
    let mut w = window_of(d.session);
    let was = steps(&w);
    press(&mut w, "page-tabs.add");
    w.rest();
    assert_eq!(steps(&w), was + 1, "the plus of the page tabs: {:?}", label(&w));
    run_command(&mut w, "window.insertPage", json!({}));
    assert_eq!(steps(&w), was + 2, "Shift+F11: {:?}", label(&w));
    let page = on_view(&mut w);
    run_command(&mut w, "page.duplicate", json!({"id": page}));
    assert_eq!(steps(&w), was + 3, "Duplicate Page: {:?}", label(&w));
    let page = on_view(&mut w);
    run_command(&mut w, "page.delete", json!({"id": page}));
    assert_eq!(steps(&w), was + 4, "Delete Page: {:?}", label(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A drawing opened beside and a change from one drawing to another are no steps of either.
#[test]
fn a_change_to_another_drawing_is_no_step() {
    let d = drawing();
    let mut w = window_of(d.session);
    let was = steps(&w);
    w.state_mut().open_beside(diacraft_testkit::fixtures::landscape_session()).unwrap();
    w.rest();
    assert_eq!(steps(&w), 0, "the drawing opened beside");
    run_command(&mut w, "window.nextView", json!({}));
    assert_eq!(steps(&w), was, "back on the first");
    run_command(&mut w, "window.nextView", json!({}));
    assert_eq!(steps(&w), 0);
}

fn three_pages() -> (Window, u32, u32) {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    let second = id_of(&s.execute("page.add", &json!({})).unwrap());
    let third = id_of(&s.execute("page.add", &json!({})).unwrap());
    let mut w = window_of(s);
    let first = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    run_command(&mut w, "page.select", json!({"id": first}));
    assert_ne!(second, third);
    (w, first, third)
}

/// Presentation Mode makes no step while it runs; ended on another page than it began on, one, ours.
#[test]
fn a_presentation_is_one_step_when_it_ends_on_another_page() {
    for leave in [false, true] {
        let (mut w, first, third) = three_pages();
        let was = steps(&w);
        key(&mut w, Key::F5, Modifiers::NONE);
        key(&mut w, Key::PageDown, Modifiers::NONE);
        key(&mut w, Key::PageDown, Modifiers::NONE);
        assert_eq!(steps(&w), was, "no step while the mode runs");
        if leave {
            run_command(&mut w, "window.presentation", json!({"on": false}));
        } else {
            key(&mut w, Key::Escape, Modifiers::NONE);
        }
        assert_eq!((on_view(&mut w), steps(&w), label(&w).as_deref()), (third, was + 1, Some("Go To Page")), "leave {leave}");
        key(&mut w, Key::Z, ctrl());
        assert_eq!((on_view(&mut w), steps(&w)), (first, was), "one Undo goes to the page it began on");
    }
}

#[test]
fn a_presentation_that_ends_on_its_first_page_or_is_ended_by_a_program_makes_no_step() {
    let (mut w, _, _) = three_pages();
    let was = steps(&w);
    key(&mut w, Key::F5, Modifiers::NONE);
    key(&mut w, Key::PageDown, Modifiers::NONE);
    key(&mut w, Key::PageUp, Modifiers::NONE);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(steps(&w), was, "ended where it began");

    let (mut w, tx) = controlled();
    let send = |w: &mut Window, command: &str, params: Value| call(w, &tx, "engine.execute", json!({"command": command, "params": params})).unwrap();
    send(&mut w, "file.new", json!({}));
    send(&mut w, "page.add", json!({}));
    let second = id_of(&send(&mut w, "page.add", json!({})));
    let was = steps(&w);
    send(&mut w, "window.presentation", json!({"on": true}));
    send(&mut w, "page.select", json!({"id": second}));
    send(&mut w, "window.presentation", json!({"on": false}));
    w.rest();
    assert_eq!((on_view(&mut w), steps(&w)), (second, was), "a program's presentation");
}
