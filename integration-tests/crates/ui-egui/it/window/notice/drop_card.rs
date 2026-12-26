//! What the follow rules say of a drop that asks for data: the card lies over the status bar, so the words are the notice once it is gone, and their
//! time starts then.

use std::time::Duration;

use diacraft_ui_egui::notice::LIFETIME;

use crate::dialogs::garden::garden_panel::{asked, asked_rows, drop_tile, space_of_twelve, window_from_template};
use crate::edit::text::editing::{drag_tile_to, type_text};
use crate::support::{Rest, Window, press};

/// What the rule says, up to the number of the free space the breaker went to, which the snap of the drop decides.
const MOVED: &str = "Space 5 is taken by Studio equipment. The breaker went to space ";

/// A panel of twelve spaces whose space 5 holds a breaker of the studio's circuit.
fn panel() -> Window {
    let mut w = window_from_template("residential_electrical_panel");
    drop_tile(&mut w, "Panel Enclosure, 12 Spaces", 3.0, 4.25);
    let (x, y) = space_of_twelve(5);
    let first = drop_tile(&mut w, "Single-Pole Breaker", x, y);
    let command = serde_json::json!({"id": first, "row": "Circuit", "value": "Studio equipment"});
    w.state_mut().execute("shapedata.set", &command).unwrap();
    w.rest();
    w
}

/// A breaker dragged from its tile to just above the taken space 5, so that it goes to space 3, with its card up.
fn drop_on_the_taken_space(w: &mut Window) {
    let (x, y) = space_of_twelve(5);
    drag_tile_to(w, "Single-Pole Breaker", x, y + 0.05);
    assert_eq!(asked_rows(w), ["Circuit"], "the drop asks for the circuit: {}", asked(w));
}

/// The card stays up for longer than a notice, is closed with `button`, and then the words are there for their whole time.
fn words_wait_for_the_card(button: &str, fill: bool) {
    let mut w = panel();
    drop_on_the_taken_space(&mut w);
    assert_eq!(w.state().notice(), None, "the card covers the status bar, so nothing is said under it");
    w.advance(LIFETIME + Duration::from_secs(1));
    w.rest();
    if fill {
        press(&mut w, "ask.Circuit");
        type_text(&mut w, "Kitchen");
    }
    press(&mut w, button);
    w.rest();
    assert!(asked(&w).is_null(), "the card is gone");
    let said = w.state().notice().expect("the words are the notice").to_owned();
    assert!(said.starts_with(MOVED), "{said}");
    w.advance(LIFETIME - Duration::from_millis(10));
    w.rest();
    assert_eq!(w.state().notice(), Some(said.as_str()), "their time starts when the card closes");
    w.advance(Duration::from_millis(20));
    w.rest();
    assert_eq!(w.state().notice(), None);
}

#[test]
fn the_words_of_a_drop_wait_for_the_ok_of_its_card() {
    words_wait_for_the_card("ask.ok", true);
}

#[test]
fn the_words_of_a_drop_wait_for_the_cancel_of_its_card() {
    words_wait_for_the_card("ask.cancel", false);
}

#[test]
fn the_words_of_a_drop_that_asks_nothing_are_the_notice_at_once() {
    let mut w = panel();
    let (x, y) = space_of_twelve(5);
    drag_tile_to(&mut w, "Filler Plate", x, y + 0.05);
    assert!(asked(&w).is_null(), "a filler plate asks for nothing");
    assert!(w.state().notice().is_some_and(|said| said.starts_with("Space 5 is taken by Studio equipment.")), "{:?}", w.state().notice());
}
