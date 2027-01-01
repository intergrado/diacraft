//! Text pasted in the window while shapes are selected goes into each of them: Ctrl+V, Paste Special and the right-click menu of a shape. On empty paper the menu makes a text box.

use diacraft_engine::Session;
use diacraft_engine::draw::text_view;
use egui::{Modifiers, PointerButton};
use serde_json::{Value, json};

use crate::edit::clipboard::clipboard_shapes::{Shared, blank, paste, select, settle, shapes, window};
use crate::edit::text::editing::at;
use crate::support::{Rest, Window, click, move_to, run_command};

/// A drawing with two rectangles of Basic Shapes, 1 saying `Alpha` and 2 saying `Beta`. → the window and the desk that another program writes on, holding `Bravo crew`.
fn drawing() -> (Window, Shared) {
    let desk = Shared::default();
    let mut session = blank();
    for (x, words) in [(3.0, "Alpha"), (7.0, "Beta")] {
        let id = session.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 5.0})).unwrap()["id"].clone();
        session.execute("shape.set_text", &json!({"id": id, "text": words})).unwrap();
    }
    let w = window(session, 1, &desk, false);
    desk.lock().unwrap().other_program_puts_text("Bravo crew");
    (w, desk)
}

fn words(w: &Window, id: u32) -> String {
    let session: &Session = w.state().session();
    text_view(session.document().unwrap(), 1, id).map(|view| view.chars).unwrap_or_default()
}

/// Right click at (`x`, `y`) inches of the page, then Paste of the menu.
fn paste_by_menu(w: &mut Window, x: f64, y: f64) {
    let pos = at(w, x, y);
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(egui::Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
    let row = w.state().element("menu.CanvasPaste").expect("the menu has Paste").rect.center();
    click(w, row);
    settle(w);
}

#[test]
fn text_goes_into_every_shape_selected_and_they_stay_selected() {
    let (mut w, _desk) = drawing();
    select(&mut w, &[1, 2]);
    paste(&mut w);
    assert_eq!(shapes(&w), 2, "no shape is made: {:?}", w.state().notice());
    assert_eq!((words(&w, 1), words(&w, 2)), ("Bravo crew".to_owned(), "Bravo crew".to_owned()));
    assert_eq!(w.state().selection(), [1, 2]);
    run_command(&mut w, "edit.undo", Value::Null);
    assert_eq!((words(&w, 1), words(&w, 2)), ("Alpha".to_owned(), "Beta".to_owned()), "one step");
}

#[test]
fn text_pasted_with_nothing_selected_is_a_text_box() {
    let (mut w, _desk) = drawing();
    select(&mut w, &[]);
    paste(&mut w);
    assert_eq!(shapes(&w), 3, "{:?}", w.state().notice());
    assert_eq!(words(&w, 1), "Alpha");
}

#[test]
fn paste_special_of_unformatted_text_goes_into_the_selection_under_its_own_name() {
    let (mut w, _desk) = drawing();
    select(&mut w, &[1]);
    run_command(&mut w, "window.pasteSpecial", json!({"format": "text"}));
    settle(&mut w);
    assert_eq!((shapes(&w), words(&w, 1)), (2, "Bravo crew".to_owned()), "{:?}", w.state().notice());
    assert_eq!(w.state().session().history().and_then(|h| h.next_undo_label()), Some("Paste Special"));
}

#[test]
fn the_menu_of_a_shape_writes_into_it_and_the_menu_of_empty_paper_makes_a_text_box_while_shapes_are_selected() {
    let (mut w, _desk) = drawing();
    select(&mut w, &[1]);
    paste_by_menu(&mut w, 3.0, 5.0);
    assert_eq!((shapes(&w), words(&w, 1)), (2, "Bravo crew".to_owned()), "{:?}", w.state().notice());
    let (mut w, _desk) = drawing();
    select(&mut w, &[1]);
    paste_by_menu(&mut w, 9.0, 2.0);
    assert_eq!((shapes(&w), words(&w, 1)), (3, "Alpha".to_owned()), "{:?}", w.state().notice());
}
