use egui::{Modifiers, PointerButton, pos2};

use super::*;

fn key(key: Key, modifiers: Modifiers) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }
}

/// What a frame with `events` typed.
fn typed(events: Vec<Event>) -> Vec<String> {
    let ctx = Context::default();
    let mut out = Vec::new();
    let mut output = ctx.run_ui(egui::RawInput { events, ..egui::RawInput::default() }, |ui| out = typed_in_the_frame(ui.ctx()));
    // Nothing is drawn here, so the textures of the frame go to nobody.
    output.textures_delta.clear();
    out
}

fn text(text: &str) -> Event {
    Event::Text(text.to_owned())
}

#[test]
fn typing_is_what_came_behind_the_last_other_thing() {
    assert_eq!(typed(vec![key(Key::A, Modifiers::NONE), text("a"), key(Key::Space, Modifiers::NONE), text(" ")]), ["a", " "]);
    assert_eq!(typed(vec![text("teh"), key(Key::Enter, Modifiers::NONE)]), ["teh", "\n"]);
    assert_eq!(typed(vec![Event::Ime(ImeEvent::Commit("teh ".to_owned()))]), ["teh "]);
    // egui takes no line break from the text of a key, and a commit of nothing ends a composition.
    assert!(typed(vec![text("\n"), text("\r"), text(""), Event::Ime(ImeEvent::Commit(String::new()))]).is_empty());
    for other in [
        Event::Paste("teh ".to_owned()),
        Event::Cut,
        key(Key::Backspace, Modifiers::NONE),
        key(Key::ArrowLeft, Modifiers::NONE),
        key(Key::Z, Modifiers::COMMAND),
        Event::PointerButton { pos: pos2(1.0, 1.0), button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE },
    ] {
        assert!(typed(vec![text("teh "), other.clone()]).is_empty(), "{other:?}");
        assert_eq!(typed(vec![other.clone(), text(" ")]), [" "], "{other:?}");
    }
}

#[test]
fn what_was_typed_stands_before_the_caret() {
    let words = |list: &[&str]| -> Vec<String> { list.iter().map(|word| (*word).to_owned()).collect() };
    assert!(stands_before("\u{e9}teh x", 5, &words(&["teh", " "])));
    assert!(!stands_before("\u{e9}teh x", 4, &words(&["teh", " "])));
    assert!(!stands_before("eh ", 3, &words(&["teh", " "])));
}

#[test]
fn letters_typed_later_are_left_out() {
    assert_eq!(without("t\u{e9}h ab", 4, 1), "t\u{e9}h b");
    assert_eq!(without("teh ", 4, 0), "teh ");
}

#[test]
fn the_key_that_undoes_is_the_first_thing_of_its_frame() {
    let undo = key(Key::Z, Modifiers::COMMAND);
    let redo = [key(Key::Y, Modifiers::COMMAND), key(Key::Z, Modifiers::COMMAND | Modifiers::SHIFT)];
    assert_eq!(first_undo(&[Event::PointerGone, undo.clone(), undo.clone()]), Some((1, true)));
    for redo in redo {
        assert_eq!(first_undo(&[redo]), Some((0, false)));
    }
    assert_eq!(first_undo(&[text("x"), undo]), None);
    assert_eq!(first_undo(&[key(Key::Z, Modifiers::NONE)]), None);
}
