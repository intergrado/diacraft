//! What the window has selected after one Undo and after one Redo: what was selected before the step, and just after it, on the
//! page that was on view then, in place of any selection made since. The Undo of a drop leaves nothing selected.

use diacraft_engine::Session;
use diacraft_engine::test_support::add_side_master;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Event, Key, Modifiers};
use serde_json::{Value, json};

use crate::edit::clipboard::clipboard_shapes::{Shared, select, send, settle, window as system_window};
use crate::edit::draw::protect::lock_delete;
use crate::edit::guides::guides::add_guide;
use crate::edit::text::editing::{at, click_at, drag_tile_to, drag_with, key, type_text};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, button, call, click, controlled, fast_window, move_to, press, run_command};

/// An empty point of the landscape page, away from every shape of these tests.
const EMPTY: (f64, f64) = (9.5, 1.0);

/// One reading: a step made as a person makes it, on the Rectangles A, B and C with the `ID`s 1, 2 and 3.
struct Reading {
    step: &'static str,
    /// What is selected before the step.
    before: &'static [u32],
    make: Make,
    /// What is selected just after the step, and after one Redo.
    after: &'static [u32],
    /// What is selected instead before the Undo, and again before the Redo.
    between: &'static [u32],
    /// What is selected after one Undo.
    undone: &'static [u32],
}

/// Makes a step in the window as a person does.
type Make = fn(&mut Window);

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn rectangle(s: &mut Session, page: u32, x: f64, y: f64) -> u32 {
    id_of(&s.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": x, "y": y})).unwrap())
}

/// A landscape drawing with two rectangles on page 1. → (session, the rectangles)
fn two_rectangles() -> (Session, u32, u32) {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let (a, b) = (rectangle(&mut s, 1, 3.0, 5.0), rectangle(&mut s, 1, 6.0, 5.0));
    (s, a, b)
}

fn window_of(s: Session) -> Window {
    let mut w = fast_window(DiacraftApp::new(s, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    w.rest();
    w
}

/// The selection, in order of `ID`.
fn selected(w: &Window) -> Vec<u32> {
    let mut ids = w.state().selection().to_vec();
    ids.sort_unstable();
    ids
}

fn on_page(w: &Window, page: u32, id: u32) -> bool {
    w.state().session().document().unwrap().find_shape(diacraft_doc::Owner::Page(page), id).is_some()
}

fn delete_key(w: &mut Window) {
    key(w, Key::Delete, Modifiers::NONE);
}

fn undo_key(w: &mut Window) {
    key(w, Key::Z, ctrl());
}

fn redo_key(w: &mut Window) {
    key(w, Key::Y, ctrl());
}

/// Selects `ids`, or nothing, by a click on the empty page.
fn select_only(w: &mut Window, ids: &[u32]) {
    if ids.is_empty() {
        click_at(w, EMPTY.0, EMPTY.1);
    } else {
        select(w, ids);
    }
    assert_eq!(selected(w), ids, "the fixture: what is selected");
}

/// The page on view and what is selected on it.
fn on_view(w: &mut Window) -> (u32, Vec<u32>) {
    (w.state_mut().current_page().unwrap(), selected(w))
}

/// The six readings: whatever is selected by then, one Undo selects what was selected before the step, or nothing for a drop, and one Redo what was selected just after it.
#[test]
fn one_undo_selects_what_was_selected_before_the_step_and_one_redo_what_was_just_after_it() {
    let readings = [
        Reading {
            step: "A dragged",
            before: &[1],
            make: |w| drag_with(w, (3.0, 5.0), (3.5, 6.0), Modifiers::NONE),
            after: &[1],
            between: &[],
            undone: &[1],
        },
        Reading {
            step: "A and B nudged",
            before: &[1, 2],
            make: |w| key(w, Key::ArrowRight, Modifiers::NONE),
            after: &[1, 2],
            between: &[3],
            undone: &[1, 2],
        },
        Reading {
            step: "B filled",
            before: &[2],
            make: |w| run_command(w, "format.shape", json!({"fill": "#00FF00"})),
            after: &[2],
            between: &[1],
            undone: &[2],
        },
        Reading { step: "D dropped", before: &[1], make: |w| drag_tile_to(w, "Rectangle", 6.0, 2.0), after: &[4], between: &[2], undone: &[] },
        Reading {
            step: "A and B grouped",
            before: &[1, 2],
            make: |w| run_command(w, "arrange.group", json!({})),
            after: &[4],
            between: &[],
            undone: &[1, 2],
        },
        Reading { step: "A and C deleted", before: &[1, 3], make: delete_key, after: &[], between: &[2], undone: &[1, 3] },
    ];
    for Reading { step, before, make, after, between, undone } in readings {
        let (mut s, a, b) = two_rectangles();
        let c = rectangle(&mut s, 1, 3.0, 2.0);
        assert_eq!((a, b, c), (1, 2, 3), "the fixture");
        let mut w = window_of(s);
        let steps = |w: &Window| w.state().session().history().unwrap().undo_len();
        let was = steps(&w);
        select_only(&mut w, before);
        make(&mut w);
        assert_eq!((steps(&w), selected(&w)), (was + 1, after.to_vec()), "{step}: one step, and what it leaves selected");
        select_only(&mut w, between);
        undo_key(&mut w);
        assert_eq!((steps(&w), selected(&w)), (was, undone.to_vec()), "{step}: one Undo");
        select_only(&mut w, between);
        redo_key(&mut w);
        assert_eq!((steps(&w), selected(&w)), (was + 1, after.to_vec()), "{step}: one Redo");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// Two steps back and two forward: each Undo and each Redo selects what its own step had. A Redo makes no step, so what is selected after one, the last of them too, is no part of any step.
#[test]
fn two_steps_back_and_two_forward_select_what_each_step_had() {
    let (mut s, a, b) = two_rectangles();
    let c = rectangle(&mut s, 1, 3.0, 2.0);
    let mut w = window_of(s);
    select(&mut w, &[a]);
    run_command(&mut w, "clipboard.duplicate", json!({}));
    let copy = selected(&w);
    assert_eq!(copy.len(), 1, "the fixture: the copy is selected");
    select(&mut w, &[b]);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    for _ in 0..2 {
        select(&mut w, &[c]);
        undo_key(&mut w);
        assert_eq!(selected(&w), [b]);
        select(&mut w, &[c]);
        undo_key(&mut w);
        assert_eq!(selected(&w), [a]);
        select(&mut w, &[c]);
        redo_key(&mut w);
        assert_eq!(selected(&w), copy);
        select(&mut w, &[c]);
        redo_key(&mut w);
        assert_eq!(selected(&w), [b]);
    }
    // The next step after the last Redo has what was selected before it, and the one before keeps its own.
    select(&mut w, &[c]);
    delete_key(&mut w);
    undo_key(&mut w);
    assert_eq!(selected(&w), [c]);
    undo_key(&mut w);
    assert_eq!(selected(&w), [b]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A page inserted, duplicated and deleted: the page on view is part of what a step had. The Undo of an insert shows the page that was on view, and its Redo the new page. The plus of the page
/// tabs shows the page it added by a command of its own, and so do some other routes.
#[test]
fn an_undo_and_a_redo_of_a_page_show_the_page_that_was_on_view() {
    let routes: [(&str, Make); 4] = [
        ("Shift+F11", |w| run_command(w, "window.insertPage", json!({}))),
        ("the plus of the page tabs", |w| press(w, "page-tabs.add")),
        ("Duplicate This Page", |w| run_command(w, "page.duplicate", json!({"id": 1}))),
        ("Page Setup's new page", |w| {
            run_command(w, "window.pageSetup", json!({"tab": "Page Properties", "new": "foreground"}));
            press(w, "pagesetup.ok");
            w.rest();
        }),
    ];
    for (route, make) in routes {
        let (mut s, a, _) = two_rectangles();
        let third = id_of(&s.execute("page.add", &json!({"name": "Third"})).unwrap());
        let mut w = window_of(s);
        run_command(&mut w, "page.select", json!({"id": 1}));
        select(&mut w, &[a]);
        make(&mut w);
        let (made, nothing) = on_view(&mut w);
        assert!(made != 1 && made != third && nothing.is_empty(), "{route}: the new page is on view with nothing selected");
        // The other page is a step of its own: the first Undo only goes back to the new page.
        run_command(&mut w, "page.select", json!({"id": third}));
        undo_key(&mut w);
        assert_eq!(on_view(&mut w), (made, vec![]), "{route}: back to the new page");
        undo_key(&mut w);
        assert_eq!(on_view(&mut w), (1, vec![a]), "{route}: one Undo of the page's step");
        redo_key(&mut w);
        assert_eq!(on_view(&mut w), (made, vec![]), "{route}: one Redo");
        redo_key(&mut w);
        assert_eq!(on_view(&mut w), (third, vec![]), "{route}: and the change of page again");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// The page on view is deleted: one Undo shows it again with what was selected on it, and one Redo shows the page that took its place.
#[test]
fn an_undo_of_a_deleted_page_shows_the_page_that_is_there_again() {
    let (mut s, a, _) = two_rectangles();
    let second = id_of(&s.execute("page.add", &json!({"name": "Second"})).unwrap());
    let there = rectangle(&mut s, second, 3.0, 5.0);
    let mut w = window_of(s);
    run_command(&mut w, "page.select", json!({"id": second}));
    select(&mut w, &[there]);
    run_command(&mut w, "page.delete", json!({"id": second}));
    assert_eq!(on_view(&mut w), (1, vec![]), "the fixture: the other page is on view");
    select(&mut w, &[a]);
    undo_key(&mut w);
    assert_eq!(on_view(&mut w), (second, vec![there]));
    redo_key(&mut w);
    assert_eq!(on_view(&mut w), (1, vec![]));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A shape dragged to another page's tab: one Undo shows the page it came from and selects it there, and one Redo the page it went to, though the window shows that page by a command of its own.
#[test]
fn an_undo_and_a_redo_of_a_shape_dragged_to_another_page_go_from_page_to_page() {
    let (mut s, a, _) = two_rectangles();
    let second = id_of(&s.execute("page.add", &json!({"name": "Second"})).unwrap());
    let mut w = window_of(s);
    run_command(&mut w, "page.select", json!({"id": 1}));
    select(&mut w, &[a]);
    let from = at(&w, 3.0, 5.0);
    let tab = w.state().element(&format!("page-tab.{second}")).unwrap().rect.center();
    move_to(&mut w, from);
    button(&mut w, from, true);
    move_to(&mut w, from + egui::vec2(0.0, 20.0));
    move_to(&mut w, tab);
    button(&mut w, tab, false);
    w.rest();
    let gone = on_view(&mut w);
    assert!(gone.0 == second && gone.1.len() == 1, "the fixture: the shape is selected on the page it went to: {gone:?}");
    click_at(&mut w, EMPTY.0, EMPTY.1);
    undo_key(&mut w);
    assert_eq!(on_view(&mut w), (1, vec![a]));
    run_command(&mut w, "page.select", json!({"id": 1}));
    click_at(&mut w, EMPTY.0, EMPTY.1);
    redo_key(&mut w);
    assert_eq!(on_view(&mut w), gone);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A text box typed and ended by a command that makes a step too: two steps, each with its own selection. The box is what was selected after the first and before the second.
#[test]
fn a_text_that_a_command_ends_is_a_step_with_a_selection_of_its_own() {
    let (s, a, _) = two_rectangles();
    let mut w = window_of(s);
    select(&mut w, &[a]);
    run_command(&mut w, "tool.text", json!({}));
    click_at(&mut w, 6.0, 2.0);
    type_text(&mut w, "Words");
    run_command(&mut w, "page.duplicate", json!({"id": 1}));
    let (copy, _) = on_view(&mut w);
    assert_ne!(copy, 1, "the fixture: the copy of the page is on view");
    undo_key(&mut w);
    let (page, words) = on_view(&mut w);
    assert!(page == 1 && words.len() == 1 && words != [a], "the text box is selected on its page: {page} {words:?}");
    select(&mut w, &[a]);
    undo_key(&mut w);
    assert_eq!(on_view(&mut w), (1, vec![]), "nothing was selected while the box was typed");
    select(&mut w, &[a]);
    redo_key(&mut w);
    assert_eq!(on_view(&mut w), (1, words));
    redo_key(&mut w);
    assert_eq!(on_view(&mut w), (copy, vec![]));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A batch is one step, with the selection round the whole of it, though a Delete and a drop are among its commands.
#[test]
fn a_batch_has_the_selection_round_the_whole_of_it() {
    let (s, a, b) = two_rectangles();
    let mut w = window_of(s);
    select(&mut w, &[a]);
    let steps = json!([
        {"command": "shape.delete", "params": {"ids": [b], "page": 1}},
        {"command": "shape.drop", "params": {"master": "rectangle", "page": 1, "x": 6.0, "y": 2.0}},
    ]);
    run_command(&mut w, "command.batch", json!({"label": "Tidy", "commands": steps}));
    assert_eq!(selected(&w), [a], "the fixture: a program's batch selects nothing");
    click_at(&mut w, EMPTY.0, EMPTY.1);
    undo_key(&mut w);
    assert_eq!(selected(&w), [a]);
    select(&mut w, &[b]);
    redo_key(&mut w);
    assert_eq!(selected(&w), [a]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A step of a program on the control channel has the window's selection as a person's has, and the program is answered it.
#[test]
fn a_step_of_a_program_has_the_selection_of_the_window() {
    let (mut w, tx) = controlled();
    let send = |w: &mut Window, command: &str, params: Value| call(w, &tx, "engine.execute", json!({"command": command, "params": params})).unwrap();
    send(&mut w, "file.new", json!({}));
    let page = w.state_mut().current_page().unwrap();
    let [a, b] = [3.0, 6.0].map(|x| id_of(&send(&mut w, "shape.drop", json!({"master": "rectangle", "page": page, "x": x, "y": 5.0}))));
    send(&mut w, "edit.select", json!({"ids": [a]}));
    send(&mut w, "shape.move", json!({"ids": [b], "dx": 0.5, "dy": 0.0}));
    send(&mut w, "edit.select", json!({"ids": [b]}));
    let undone = send(&mut w, "edit.undo", json!({}));
    assert_eq!((&undone["selected"], &undone["page"]), (&json!([a]), &json!(page)), "{undone}");
    assert_eq!(selected(&w), [a]);
    send(&mut w, "edit.select", json!({"ids": [b]}));
    let redone = send(&mut w, "edit.redo", json!({}));
    assert_eq!((&redone["selected"], &redone["page"]), (&json!([a]), &json!(page)), "{redone}");
    assert_eq!(selected(&w), [a]);
}

/// A guide is selected again as a shape is: it is dragged, another shape is selected, and one Undo and one Redo select the guide.
#[test]
fn a_guide_that_was_selected_is_selected_again() {
    let (s, a, _) = two_rectangles();
    let mut w = window_of(s);
    let guide = add_guide(&mut w, "vertical", 4.5);
    drag_with(&mut w, (4.5, 6.5), (8.0, 6.5), Modifiers::NONE);
    assert_eq!((w.state().selected_guide_ids(), selected(&w)), (&[guide][..], vec![]), "the fixture: the drag selects the guide");
    for forth in [false, true] {
        select(&mut w, &[a]);
        assert!(w.state().selected_guide_ids().is_empty());
        if forth {
            redo_key(&mut w)
        } else {
            undo_key(&mut w)
        }
        assert_eq!((w.state().selected_guide_ids(), selected(&w)), (&[guide][..], vec![]), "redo {forth}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// An Undo while a shape is dragged, by a program: the drag goes on, the shape it holds stays selected, and letting go moves it.
#[test]
fn an_undo_while_a_shape_is_dragged_leaves_the_drag_and_its_selection() {
    let (s, a, b) = two_rectangles();
    let mut w = window_of(s);
    select(&mut w, &[b]);
    key(&mut w, Key::ArrowUp, Modifiers::NONE);
    let place = |w: &Window| diacraft_engine::draw::shape_frame(w.state().session().document().unwrap(), 1, a).unwrap().y;
    let (was, from, to) = (place(&w), at(&w, 3.0, 5.0), at(&w, 3.0, 6.0));
    move_to(&mut w, from);
    button(&mut w, from, true);
    move_to(&mut w, from + (to - from) * 0.5);
    move_to(&mut w, to);
    w.state_mut().execute("edit.undo", &json!({})).unwrap();
    w.step();
    assert_eq!(selected(&w), [a], "the shape held, and not the one of the step taken back");
    assert!(w.state().drag_preview().is_some(), "the drag is still on");
    button(&mut w, to, false);
    w.rest();
    assert!(place(&w) > was + 0.5, "it is let go where the pointer is: {} from {was}", place(&w));
    assert_eq!(selected(&w), [a]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A master window has a history of its own, whose steps have the same numbers as the drawing's: a step made and taken back in it touches neither the selection in the window nor what the
/// drawing's steps had.
#[test]
fn a_step_taken_back_in_a_master_window_leaves_the_selection_of_the_drawing() {
    let (mut s, a, b) = two_rectangles();
    let window = add_side_master(&mut s, "drawing", 1, "Rectangle", diacraft_testkit::fixtures::blank_document()).unwrap();
    let mut w = window_of(s);
    let inside = |w: &mut Window, command: &str, params: Value| {
        run_command(w, "document.run", json!({"document": window, "command": command, "params": params}));
    };
    // Two steps of the master window, numbered as the drops of the drawing are.
    for _ in 0..2 {
        inside(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2.0, 2.0], [4.0, 3.0]]}));
    }
    select(&mut w, &[a]);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    select(&mut w, &[b]);
    inside(&mut w, "edit.undo", json!({}));
    assert_eq!(on_view(&mut w), (1, vec![b]), "an Undo in the master window");
    inside(&mut w, "edit.redo", json!({}));
    assert_eq!(on_view(&mut w), (1, vec![b]), "a Redo in the master window");
    undo_key(&mut w);
    assert_eq!(on_view(&mut w), (1, vec![a]), "the drawing's own step");
    assert_eq!(w.state().ui_panics(), 0);
}

/// One shape selected, the Delete key, a click on the empty page, Ctrl+Z: that shape alone is selected.
#[test]
fn one_undo_after_the_delete_key_and_a_click_selects_the_shape_again() {
    let (s, a, b) = two_rectangles();
    let mut w = window_of(s);
    select(&mut w, &[a]);
    delete_key(&mut w);
    assert!(!on_page(&w, 1, a));
    click_at(&mut w, EMPTY.0, EMPTY.1);
    assert_eq!(selected(&w), Vec::<u32>::new(), "the fixture: nothing is selected after the click");
    undo_key(&mut w);
    assert!(on_page(&w, 1, a) && on_page(&w, 1, b));
    assert_eq!(selected(&w), [a]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// The selection made since the step is replaced, not added to, and several shapes come back selected.
#[test]
fn one_undo_replaces_a_selection_made_since_the_step() {
    let (mut s, a, b) = two_rectangles();
    let c = rectangle(&mut s, 1, 3.0, 2.0);
    let mut w = window_of(s);
    select(&mut w, &[a, b]);
    delete_key(&mut w);
    select(&mut w, &[c]);
    undo_key(&mut w);
    assert_eq!(selected(&w), [a, b]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// Ctrl+X with no system clipboard, Home > Cut, and the Quick Access Toolbar's Undo.
#[test]
fn one_undo_after_a_cut_by_key_or_ribbon_selects_the_shapes_again() {
    for ribbon in [false, true] {
        let (s, a, b) = two_rectangles();
        let mut w = window_of(s);
        select(&mut w, &[a, b]);
        if ribbon {
            run_command(&mut w, "clipboard.cut", json!({}));
        } else {
            send(&mut w, Event::Cut);
            settle(&mut w);
        }
        assert!(!on_page(&w, 1, a) && !on_page(&w, 1, b), "ribbon {ribbon}");
        click_at(&mut w, EMPTY.0, EMPTY.1);
        let undo = w.state().element("qat.Undo").expect("the toolbar's Undo is drawn").rect.center();
        click(&mut w, undo);
        w.rest();
        assert!(on_page(&w, 1, a) && on_page(&w, 1, b), "ribbon {ribbon}");
        assert_eq!(selected(&w), [a, b], "ribbon {ribbon}");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// The system clipboard's cut: the shapes go once the clipboard has them, and one Undo selects them again.
#[test]
fn one_undo_after_a_cut_through_the_system_clipboard_selects_the_shapes_again() {
    let desk = Shared::default();
    let (s, a, b) = two_rectangles();
    let mut w = system_window(s, 1, &desk, false);
    select(&mut w, &[a]);
    send(&mut w, Event::Cut);
    settle(&mut w);
    assert!(!on_page(&w, 1, a));
    select(&mut w, &[b]);
    undo_key(&mut w);
    assert!(on_page(&w, 1, a));
    assert_eq!(selected(&w), [a]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// First case in the window (F751, F1008): a Classic container round a free rectangle and a locked one, selected alone, the Delete key, one Undo: the container alone.
#[test]
fn one_undo_of_a_delete_of_a_container_with_a_locked_member_selects_the_container_alone() {
    let (mut s, a, b) = two_rectangles();
    let container = id_of(&s.execute("container.add", &json!({"ids": [a, b], "heading": "Stage"})).unwrap());
    lock_delete(&mut s, b);
    let mut w = window_of(s);
    select(&mut w, &[container]);
    delete_key(&mut w);
    assert!(!on_page(&w, 1, container) && on_page(&w, 1, b));
    undo_key(&mut w);
    assert!(on_page(&w, 1, a) && on_page(&w, 1, container));
    assert_eq!(selected(&w), [container]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A Delete on one page, another page shown, then Ctrl+Z: **the change of page is a step of its own**, so the first Undo only goes back to the page, with nothing selected and the shape still
/// gone; the second brings it back, selected. Two Redos go forth again.
#[test]
fn one_undo_after_a_change_of_page_shows_the_page_of_the_step_and_selects_there() {
    let (mut s, a, _) = two_rectangles();
    let second = id_of(&s.execute("page.add", &json!({"name": "Second"})).unwrap());
    let there = rectangle(&mut s, second, 3.0, 5.0);
    let mut w = window_of(s);
    run_command(&mut w, "page.select", json!({"id": 1}));
    select(&mut w, &[a]);
    delete_key(&mut w);
    run_command(&mut w, "page.select", json!({"id": second}));
    select(&mut w, &[there]);
    undo_key(&mut w);
    assert_eq!(on_view(&mut w), (1, vec![]), "the first Undo goes back to the page");
    assert!(!on_page(&w, 1, a), "and takes back nothing else");
    undo_key(&mut w);
    assert!(on_page(&w, 1, a));
    assert_eq!(on_view(&mut w), (1, vec![a]));
    redo_key(&mut w);
    assert!(!on_page(&w, 1, a));
    assert_eq!(on_view(&mut w), (1, vec![]));
    redo_key(&mut w);
    assert_eq!(on_view(&mut w), (second, vec![]));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A command that names its shapes is a step with the window's selection, and not with the shapes it named: a move of a shape while nothing is selected is undone with nothing selected. A Redo
/// of a Delete selects what the Delete left: nothing.
#[test]
fn an_undo_of_another_step_and_a_redo_do_not_leave_the_selection_as_it_was() {
    let (s, a, b) = two_rectangles();
    let mut w = window_of(s);
    run_command(&mut w, "shape.move", json!({"ids": [a], "dx": 1.0, "dy": 0.0}));
    select(&mut w, &[b]);
    undo_key(&mut w);
    assert_eq!(selected(&w), Vec::<u32>::new(), "the move: nothing was selected before it");

    select(&mut w, &[a]);
    delete_key(&mut w);
    undo_key(&mut w);
    select(&mut w, &[b]);
    run_command(&mut w, "edit.redo", json!({}));
    assert!(!on_page(&w, 1, a));
    assert_eq!(selected(&w), Vec::<u32>::new(), "the redo: nothing was selected after the Delete");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of the window before the Delete key, after a click on the empty page and after Ctrl+Z, written to the folder `UNDO_SELECTION_DUMP` names, for a person to look at
/// the selection. Not a test of anything.
#[test]
#[ignore = "writes pictures of the window to UNDO_SELECTION_DUMP, for a person to look at"]
fn a_look_at_the_selection_after_an_undo() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("UNDO_SELECTION_DUMP").expect("UNDO_SELECTION_DUMP names the folder to write to"));
    let textures = Textures::default();
    let (mut s, a, b) = two_rectangles();
    s.execute("connector.add", &json!({"from": {"id": a}, "to": {"id": b}})).unwrap();
    let app = DiacraftApp::new(s, None).with_inline_pictures(bundled_drawer());
    let mut w = egui_kittest::Harness::builder()
        .with_size([1280.0, 900.0])
        .with_pixels_per_point(1.0)
        .with_step_dt(1.0 / 60.0)
        .renderer(textures.clone())
        .build_eframe(|_| {
            app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
        });
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    select(&mut w, &[a]);
    save_png(&dir.join("1-one-shape-selected.png"), paint(&w, &textures));
    delete_key(&mut w);
    click_at(&mut w, EMPTY.0, EMPTY.1);
    save_png(&dir.join("2-after-delete-and-a-click-on-the-empty-page.png"), paint(&w, &textures));
    undo_key(&mut w);
    assert_eq!(selected(&w), [a]);
    save_png(&dir.join("3-after-ctrl-z.png"), paint(&w, &textures));
}
