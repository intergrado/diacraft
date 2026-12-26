use egui::{Event, InputState, Key, Modifiers};

use super::*;

#[test]
fn the_keys_of_the_table_ask_for_moves_choices_and_the_shape() {
    let asked = |key, modifiers| ask_of(key, modifiers);
    assert!(matches!(asked(Key::ArrowDown, Modifiers::NONE), Some(Ask::Go(Step::Down, Reach::Only))));
    assert!(matches!(asked(Key::Home, Modifiers::SHIFT), Some(Ask::Go(Step::First, Reach::Extend))));
    assert!(matches!(asked(Key::PageUp, Modifiers::COMMAND), Some(Ask::Go(Step::PageUp, Reach::Stay))));
    assert!(matches!(asked(Key::Enter, Modifiers::NONE), Some(Ask::Show)));
    assert!(matches!(asked(Key::Space, Modifiers::NONE), Some(Ask::Turn)));
    assert!(matches!(asked(Key::A, Modifiers::COMMAND), Some(Ask::All)));
    assert!(matches!(asked(Key::ArrowLeft, Modifiers::NONE), Some(Ask::Across(-1))));
    assert!(asked(Key::Enter, Modifiers::SHIFT).is_none());
    assert!(asked(Key::A, Modifiers::NONE).is_none());
}

#[test]
fn a_move_stays_within_the_lines() {
    assert_eq!(line_after(Step::Up, 0, 5, 3), 0);
    assert_eq!(line_after(Step::Down, 4, 5, 3), 4);
    assert_eq!(line_after(Step::PageDown, 1, 5, 3), 4);
    assert_eq!(line_after(Step::PageUp, 4, 5, 3), 1);
    assert_eq!(line_after(Step::Last, 0, 0, 3), 0, "a table without rows");
}

#[test]
fn only_the_keys_of_the_table_are_taken_from_the_frame() {
    let mut input = InputState::default();
    input.events.extend([Event::Text("x".to_owned()), Event::Copy]);
    assert_eq!(take_asks(&mut input).len(), 1);
    assert_eq!(input.events, [Event::Text("x".to_owned())]);
}
