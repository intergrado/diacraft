//! Enter on a card: the first enabled button answers when no control has the keyboard, while the Enter that opened the card does not, a
//! button in focus answers for itself, and a text box or an input method keeps its Enter.

use egui::{Event, Key, Modifiers};

use crate::dialogs::enter_key::focus_on;
use crate::edit::text::editing::key;
use crate::files::drawio_save_ui::{Asked, window_with as dialog_window};
use crate::files::export::replace_model::ask_save;
use crate::support::{Rest, TempDir};

#[test]
fn the_enter_that_opened_the_card_does_not_answer_it() {
    let dir = TempDir::new("card-enter-opened");
    let asked = Asked::default();
    let mut w = dialog_window(Vec::new(), vec![None], &asked);
    let ctx = w.ctx.clone();
    for pressed in [true, false] {
        w.input_mut().events.push(Event::Key { key: Key::Enter, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE });
    }
    w.state_mut().ask_replace_model_for_test(
        &ctx,
        "What the save leaves out:",
        vec!["1 unread line".to_owned()],
        dir.file("plan.bpmn").to_str().unwrap(),
    );
    w.step();
    assert!(w.state().element("replace_model.save_as").is_some(), "the card stands after the Enter that opened it");
    key(&mut w, Key::Enter, Modifiers::NONE);
    w.rest();
    assert!(w.state().element("replace_model.save_as").is_none(), "the next Enter answers it");
    assert_eq!(asked.lock().unwrap().len(), 1, "Save Under Another Name asked the Save dialog once");
}

#[test]
fn focus_on_cancel_makes_enter_cancel() {
    let dir = TempDir::new("card-enter-cancel");
    let asked = Asked::default();
    let mut w = dialog_window(Vec::new(), vec![None], &asked);
    let target = dir.file("plan.bpmn");
    ask_save(&mut w, target.to_str().unwrap(), vec!["1 unread line".to_owned()]);
    focus_on(&mut w, "replace_model.cancel", "Cancel");
    key(&mut w, Key::Enter, Modifiers::NONE);
    w.rest();
    assert!(w.state().element("replace_model.save_as").is_none(), "Enter on Cancel closes the card");
    assert!(asked.lock().unwrap().is_empty(), "Cancel asks for no name");
}
