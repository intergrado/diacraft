use diacraft_engine::Session;
use egui::{Context, Event, Id, ImeEvent, Key, Modifiers, Pos2, RawInput, Rect, TextEdit, vec2};

use super::Card;
use crate::app::DiacraftApp;
use crate::window::theme::Tokens;

const BUTTONS: &[(&str, &str, bool)] = &[("OK", "test.ok", true), ("Cancel", "test.cancel", true)];

fn card(id: &'static str, enter: bool) -> Card<'static> {
    Card { id, heading: "Question?", detail: "", buttons: BUTTONS, cancel: 1, enter }
}

fn context() -> Context {
    let ctx = Context::default();
    ctx.set_fonts(crate::fonts::font_definitions());
    ctx
}

fn press(key: Key, repeat: bool) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat, modifiers: Modifiers::NONE }
}

/// The key let go: without it the next press of it is a repeat to the window.
fn release(key: Key) -> Event {
    Event::Key { key, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE }
}

fn input(events: Vec<Event>) -> RawInput {
    RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))), events, ..RawInput::default() }
}

fn pass(ctx: &Context, app: &mut DiacraftApp, events: Vec<Event>, card: &Card<'_>) -> Option<usize> {
    let mut answer = None;
    let output = ctx.run_ui(input(events), |ui| {
        answer = app.show_card(ui.ctx(), Tokens::light(), card);
    });
    output.drop_without_applying_deltas();
    answer
}

#[test]
fn enter_presses_the_first_enabled_button_and_the_number_blocks_enter_does_too() {
    let ctx = context();
    let mut app = DiacraftApp::new(Session::new(), None);
    let card = card("card_enter_test", true);
    assert_eq!(pass(&ctx, &mut app, Vec::new(), &card), None, "nothing is pressed yet");
    assert_eq!(pass(&ctx, &mut app, vec![press(Key::Enter, false)], &card), Some(0), "Enter presses OK");
    assert_eq!(pass(&ctx, &mut app, Vec::new(), &card), None, "the card opens again");
    assert_eq!(pass(&ctx, &mut app, vec![press(Key::NumpadEnter, false)], &card), Some(0), "the number block's Enter presses OK");
}

#[test]
fn enter_presses_the_first_button_that_is_enabled() {
    let ctx = context();
    let mut app = DiacraftApp::new(Session::new(), None);
    let buttons = [("Unavailable", "test.one", false), ("Second", "test.two", true), ("Cancel", "test.cancel", true)];
    let card = Card { id: "card_enter_enabled_test", heading: "Question?", detail: "", buttons: &buttons, cancel: 2, enter: true };
    assert_eq!(pass(&ctx, &mut app, Vec::new(), &card), None);
    assert_eq!(pass(&ctx, &mut app, vec![press(Key::Enter, false)], &card), Some(1), "the first enabled button answers Enter");
}

#[test]
fn the_enter_that_opened_the_card_is_not_its_answer() {
    let ctx = context();
    let mut app = DiacraftApp::new(Session::new(), None);
    let card = card("card_enter_open_test", true);
    assert_eq!(pass(&ctx, &mut app, vec![press(Key::Enter, false), release(Key::Enter)], &card), None, "the Enter that opened the card is no answer");
    assert_eq!(pass(&ctx, &mut app, vec![press(Key::Enter, false)], &card), Some(0), "the next Enter answers it");
}

#[test]
fn a_held_enter_never_answers() {
    let ctx = context();
    let mut app = DiacraftApp::new(Session::new(), None);
    let card = card("card_enter_repeat_test", true);
    assert_eq!(pass(&ctx, &mut app, vec![press(Key::Enter, false)], &card), None, "the card opens by an Enter that stays down");
    assert_eq!(pass(&ctx, &mut app, vec![press(Key::Enter, true)], &card), None, "a repeat of Enter is no answer");
    assert_eq!(pass(&ctx, &mut app, vec![release(Key::Enter)], &card), None, "the key let go is none either");
    assert_eq!(pass(&ctx, &mut app, vec![press(Key::Enter, false)], &card), Some(0), "a fresh Enter answers it");
}

#[test]
fn a_card_that_deletes_for_good_is_not_answered_by_enter() {
    let ctx = context();
    let mut app = DiacraftApp::new(Session::new(), None);
    let card = card("card_enter_destructive_test", false);
    assert_eq!(pass(&ctx, &mut app, Vec::new(), &card), None, "the card opens");
    assert_eq!(pass(&ctx, &mut app, vec![press(Key::Enter, false)], &card), None, "Enter does nothing on a card that deletes for good");
    let escape = Event::Key { key: Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE };
    assert_eq!(pass(&ctx, &mut app, vec![escape], &card), Some(1), "Escape is still Cancel");
}

#[test]
fn an_input_method_keeps_its_enter_while_it_composes_a_word() {
    let ctx = context();
    let mut app = DiacraftApp::new(Session::new(), None);
    let card = card("card_enter_ime_test", true);
    let preedit = Event::Ime(ImeEvent::Preedit { text: "に".to_owned(), active_range_chars: None });
    assert_eq!(pass(&ctx, &mut app, vec![preedit], &card), None, "the card opens while a word composes");
    assert_eq!(pass(&ctx, &mut app, vec![press(Key::Enter, false), release(Key::Enter)], &card), None, "Enter belongs to the input method");
    assert_eq!(pass(&ctx, &mut app, vec![Event::Ime(ImeEvent::Commit("日".to_owned()))], &card), None, "the word is committed");
    assert_eq!(pass(&ctx, &mut app, vec![press(Key::Enter, false)], &card), Some(0), "after the word, Enter answers the card");
}

#[test]
fn a_text_box_keeps_its_enter() {
    let ctx = context();
    let mut app = DiacraftApp::new(Session::new(), None);
    let card = card("card_enter_box_test", true);
    let box_id = Id::unique("ask_test_text_box");
    let mut text = String::new();
    assert_eq!(pass(&ctx, &mut app, Vec::new(), &card), None, "the card opens");
    let mut box_pass = |ctx: &Context, events: Vec<Event>, focus: bool, text: &mut String| -> Option<usize> {
        let mut answer = None;
        let output = ctx.run_ui(input(events), |ui| {
            if focus {
                let response = ui.add(TextEdit::singleline(text).id(box_id));
                response.request_focus();
            }
            answer = app.show_card(ui.ctx(), Tokens::light(), &card);
        });
        output.drop_without_applying_deltas();
        answer
    };
    assert_eq!(box_pass(&ctx, Vec::new(), true, &mut text), None, "a text box takes the keyboard in it");
    assert_eq!(box_pass(&ctx, vec![press(Key::Enter, false), release(Key::Enter)], false, &mut text), None, "the text box keeps its Enter");
    assert_eq!(box_pass(&ctx, vec![press(Key::Enter, false)], false, &mut text), Some(0), "with no text box focused, Enter answers");
}
