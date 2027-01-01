//! Escape in a ribbon menu, a gallery or the card of a folded group, while the words of a shape are being edited: it closes that and leaves the words open, so
//! that a person goes on typing at the place they were. A second Escape, with nothing open, ends the edit. The pointer and the keys are given to the window as a
//! person's would be, and what is checked is the box that stays open, its words, its caret and the undo steps.

use egui::{Key, Modifiers};
use serde_json::json;

use crate::edit::text::editing::{edit_window, key, legacy_drop, type_text};
use crate::support::{Rest, Window, click, elements_named, run_command};

/// What an open menu or gallery draws.
const MENU_PARTS: [&str; 2] = ["menu.", "palette."];

/// The box open over a rectangle with `ab` typed and the caret between the two letters: the shape, and the undo steps and revision before the menu opens.
struct Editing {
    w: Window,
    id: u32,
    steps: usize,
    revision: u64,
}

impl Editing {
    /// The box is open on the same words at the same caret, and nothing of the drawing changed.
    fn assert_still_there(&self, when: &str) {
        assert_eq!(self.w.state().edited_text_shape(), Some(self.id), "{when}: the box is open");
        assert_eq!(self.w.state().edited_text(), Some("ab"), "{when}: with its words");
        assert_eq!(self.w.state().edited_text_selection(), Some((1, 1)), "{when}: the caret is where it was");
        assert_eq!((undo_steps(&self.w), self.w.state().session().revision()), (self.steps, self.revision), "{when}: no undo step");
    }

    /// What is typed goes in at the caret, and the next Escape, with nothing open, ends the edit.
    fn assert_goes_on_and_ends(&mut self) {
        type_text(&mut self.w, "c");
        assert_eq!(self.w.state().edited_text(), Some("acb"), "typing goes on at the caret");
        escape(&mut self.w);
        assert_eq!(self.w.state().edited_text_shape(), None, "Escape with no menu ends the edit");
        assert_eq!(undo_steps(&self.w), self.steps + 1, "one step for the words");
        assert_eq!(self.w.state().ui_panics(), 0);
    }
}

fn menu_parts(w: &Window) -> usize {
    MENU_PARTS.iter().map(|prefix| elements_named(w, prefix).len()).sum()
}

/// A click on the control called `name`, then the window comes to rest.
fn hit(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

fn escape(w: &mut Window) {
    key(w, Key::Escape, Modifiers::NONE);
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

fn editing_ab(size: [f32; 2]) -> Editing {
    let mut w = edit_window(size);
    let id = legacy_drop(&mut w, "rectangle", 4.0, 5.0);
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    run_command(&mut w, "window.editText", json!({}));
    type_text(&mut w, "ab");
    key(&mut w, Key::ArrowLeft, Modifiers::NONE);
    assert_eq!(w.state().edited_text_shape(), Some(id), "the box is open");
    assert_eq!(w.state().edited_text_selection(), Some((1, 1)), "the caret is between the letters");
    let steps = undo_steps(&w);
    let revision = w.state().session().revision();
    Editing { w, id, steps, revision }
}

/// Escape in Font Color and in the Bullets list closes the menu and leaves the words open; a second Escape ends the edit.
#[test]
fn escape_in_a_ribbon_menu_keeps_the_text_open() {
    for button in ["ribbon.Home.FontColorGallery.menu", "ribbon.Home.Bullets.menu"] {
        let mut e = editing_ab([1280.0, 900.0]);
        hit(&mut e.w, button);
        assert!(menu_parts(&e.w) > 0, "{button}: its menu is open");
        e.assert_still_there(button);
        escape(&mut e.w);
        assert_eq!(menu_parts(&e.w), 0, "{button}: Escape closed the menu");
        e.assert_still_there(button);
        e.assert_goes_on_and_ends();
    }
}

/// At 480 points the Font group is one button with a card. Escape closes the card and leaves the words open; with a menu open over the card, the first Escape
/// closes the menu and the second the card. The words are open after each, and the Escape after the last ends the edit.
#[test]
fn escape_in_a_folded_groups_card_keeps_the_text_open() {
    const FOLD: &str = "ribbon.Home.fold.GroupFont";
    const COLOR: &str = "ribbon.Home.FontColorGallery.menu";
    for with_menu in [false, true] {
        let mut e = editing_ab([480.0, 700.0]);
        assert!(e.w.state().element(FOLD).is_some() && e.w.state().element(COLOR).is_none(), "Font is folded at 480");
        hit(&mut e.w, FOLD);
        assert!(e.w.state().element(COLOR).is_some(), "the card is open");
        e.assert_still_there("the card");
        if with_menu {
            hit(&mut e.w, COLOR);
            assert!(menu_parts(&e.w) > 0, "the menu is open over the card");
            escape(&mut e.w);
            assert_eq!(menu_parts(&e.w), 0, "the first Escape closed the menu");
            assert!(e.w.state().element(COLOR).is_some(), "and left the card");
            e.assert_still_there("after the menu");
        }
        escape(&mut e.w);
        assert!(e.w.state().element(COLOR).is_none(), "Escape closed the card");
        e.assert_still_there("after the card");
        e.assert_goes_on_and_ends();
    }
}
