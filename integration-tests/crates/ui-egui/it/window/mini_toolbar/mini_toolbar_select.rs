//! The text strip that comes by itself: words selected by a drag, a double click or a triple click show it with no menu,
//! a fifth of a second after the button came up. The pointer and the keyboard are given to the window as a person's would be.

use std::sync::Arc;
use std::time::Duration;

use diacraft_engine::Session;
use diacraft_engine::draw::shown_text_view;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use eframe::App;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, ViewportId};
use serde_json::json;

use crate::edit::text::editing::{at, click_at, edit_window, hold, key, key_without_waiting, type_text};
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, button, click, fast_window_with, move_to, press, run_command, window};
use crate::window::mini_toolbar::mini_toolbar::{closed, focused_name, live, look, page_id, strip, two_rectangles, undo_len};
use crate::window::mini_toolbar::mini_toolbar_text::{TEXT_STRIP, styles};

const WIDE: [f32; 2] = [1280.0, 900.0];

/// Frames of 1/60 s that are well past the time between the release of the button and the strip.
const REST_FRAMES: usize = 60;

/// Frames that are short of it: 0.167 s of the 0.2 s.
const SHORT: usize = 10;

/// A window with two rectangles, the first of which has its text "one two" open with a caret and nothing selected. → the window and the first rectangle.
fn typed(mut w: Window) -> (Window, u32) {
    let (a, _) = two_rectangles(&mut w);
    click_at(&mut w, 3.0, 5.0);
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "one two");
    assert_eq!(w.state().edited_text(), Some("one two"));
    (w, a)
}

fn words() -> (Window, u32) {
    typed(edit_window(WIDE))
}

/// The screen point in front of character `index` of the open text.
fn spot(w: &Window, index: usize) -> Pos2 {
    w.state().edited_text_caret_rect(index).expect("the box is drawn").center()
}

/// Presses in front of character `from`, drags to character `to` and releases there: the words between are selected by the pointer. No frame passes after the release.
fn drag_select(w: &mut Window, from: usize, to: usize) {
    // A press soon after a click is a second or third click, which selects a word or everything: let that time pass.
    frames(w, REST_FRAMES);
    let (a, b) = (spot(w, from), spot(w, to));
    for _ in 0..3 {
        move_to(w, a);
    }
    button(w, a, true);
    move_to(w, a.lerp(b, 0.5));
    move_to(w, b);
    button(w, b, false);
}

fn frames(w: &mut Window, count: usize) {
    for _ in 0..count {
        w.step();
    }
}

/// The rows of the box that hold the characters `from..to`, as one rectangle.
fn selected_rows(w: &Window) -> Rect {
    w.state().edited_text_rows().iter().map(|(rect, _)| *rect).fold(Rect::NOTHING, Rect::union)
}

fn has_menu(w: &Window) -> bool {
    w.state().element("menu.TextFont").is_some() || w.state().element("menu.CanvasCut").is_some()
}

fn text_of(w: &Window, id: u32) -> String {
    shown_text_view(w.state().session().document().unwrap(), page_id(w), id).unwrap().chars
}

/// Words selected by a drag, and the pointer at rest: the fifteen controls of the text strip, with no menu, the words kept and the box open.
#[test]
fn words_selected_by_a_drag_show_the_text_strip_with_no_menu() {
    let (mut w, _) = words();
    drag_select(&mut w, 4, 7);
    assert_eq!(w.state().edited_text_selection(), Some((4, 7)), "\"two\" is selected");
    assert!(closed(&w), "not while the pointer has only just let go");
    frames(&mut w, REST_FRAMES);
    let strip = strip(&w).expect("the strip comes by itself");
    assert!(!has_menu(&w), "with no menu");
    for id in TEXT_STRIP {
        assert!(w.state().element(&format!("ribbon.mini.{id}")).is_some(), "{id} is in the strip");
    }
    assert!(!strip.intersects(selected_rows(&w)), "it covers none of the selected words: {strip:?}");
    assert!(strip.bottom() <= selected_rows(&w).top(), "it stands above them: {strip:?}");
    assert_eq!((w.state().edited_text(), w.state().edited_text_selection()), (Some("one two"), Some((4, 7))), "the text stays open as it was");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Nothing comes while the button is down, however long the pointer stays where it is. The strip comes a fifth of a second after the button came up, whatever
/// the pointer does meanwhile, and stays when the pointer goes far away.
#[test]
fn the_strip_comes_a_fifth_of_a_second_after_the_release_whatever_the_pointer_does() {
    let (mut w, _) = words();
    frames(&mut w, REST_FRAMES);
    let (a, b) = (spot(&w, 4), spot(&w, 7));
    move_to(&mut w, a);
    move_to(&mut w, a);
    button(&mut w, a, true);
    move_to(&mut w, b);
    frames(&mut w, REST_FRAMES);
    assert!(closed(&w), "the button is down");
    button(&mut w, b, false);
    for step in 0..SHORT {
        let off = if step % 2 == 0 { 20.0 } else { -20.0 };
        move_to(&mut w, b + egui::vec2(off, off));
        assert!(closed(&w), "not yet, frame {step}");
    }
    for step in 0..SHORT {
        let off = if step % 2 == 0 { 40.0 } else { -40.0 };
        move_to(&mut w, b + egui::vec2(off, 0.0));
    }
    assert!(strip(&w).is_some(), "it comes while the pointer is moving");
    let far = at(&w, 9.0, 2.0);
    move_to(&mut w, far);
    frames(&mut w, REST_FRAMES);
    assert!(strip(&w).is_some(), "and stays when the pointer goes far away");
}

/// A double click on a word shows the strip once the fifth of a second has passed, over the word it selected.
#[test]
fn a_double_click_on_a_word_shows_the_strip_with_no_menu() {
    let (mut w, _) = words();
    frames(&mut w, REST_FRAMES);
    let on_two = spot(&w, 5);
    click(&mut w, on_two);
    click(&mut w, on_two);
    assert_eq!(w.state().edited_text_selection(), Some((4, 7)), "\"two\" is selected");
    frames(&mut w, SHORT);
    assert!(closed(&w), "not before the time is up");
    frames(&mut w, SHORT);
    let strip = strip(&w).expect("the strip comes");
    assert!(!has_menu(&w), "with no menu");
    assert!(!strip.intersects(selected_rows(&w)), "it covers none of the selected words: {strip:?}");
}

/// A third press within the fifth of a second starts the wait anew, so that a triple click shows the strip once, over the line it selected.
#[test]
fn a_triple_click_shows_the_strip_once_after_the_third() {
    let (mut w, _) = words();
    frames(&mut w, REST_FRAMES);
    let on_two = spot(&w, 5);
    for _ in 0..3 {
        click(&mut w, on_two);
        assert!(closed(&w), "no click shows it at once");
    }
    assert_eq!(w.state().edited_text_selection(), Some((0, 7)), "the line is selected");
    frames(&mut w, SHORT);
    assert!(closed(&w), "the time starts at the third release");
    frames(&mut w, SHORT);
    assert!(strip(&w).is_some(), "the strip comes");
}

/// A press and a release in one frame, as a quick hand's can be.
fn quick_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    }
    w.step();
}

/// The text box has the words a quick double click selects a frame after the release: the strip goes over those and not over what was selected before it.
#[test]
fn a_quick_double_click_takes_the_words_it_selected() {
    let (mut w, _) = words();
    drag_select(&mut w, 0, 3);
    frames(&mut w, REST_FRAMES);
    let on_two = spot(&w, 5);
    quick_click(&mut w, on_two);
    quick_click(&mut w, on_two);
    frames(&mut w, REST_FRAMES);
    assert_eq!(w.state().edited_text_selection(), Some((4, 7)), "\"two\" is selected");
    assert!(strip(&w).is_some(), "the strip comes for \"two\"");
}

/// The double click that opens a shape's text selects all of it, and its press was not on the open box: no strip.
#[test]
fn the_double_click_that_opens_a_shapes_text_brings_no_strip() {
    let (mut w, _) = words();
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(w.state().edited_text(), None, "the text is committed and closed");
    frames(&mut w, REST_FRAMES);
    let on_a = at(&w, 3.0, 5.0);
    click(&mut w, on_a);
    click(&mut w, on_a);
    w.rest();
    assert_eq!((w.state().edited_text(), w.state().edited_text_selection()), (Some("one two"), Some((0, 7))), "the double click opened the text");
    frames(&mut w, REST_FRAMES);
    assert!(closed(&w));
}

/// A drag that began on the box is let go wherever the hand stops, often a little beside the box, and the strip comes all the same.
#[test]
fn a_drag_let_go_outside_the_box_shows_the_strip_too() {
    let (mut w, _) = words();
    frames(&mut w, REST_FRAMES);
    let (inside, outside) = (spot(&w, 4), at(&w, 9.0, 2.0));
    move_to(&mut w, inside);
    move_to(&mut w, inside);
    button(&mut w, inside, true);
    move_to(&mut w, outside);
    button(&mut w, outside, false);
    assert!(w.state().edited_text_selection().is_some_and(|(from, to)| from < to), "the drag selected words");
    frames(&mut w, SHORT);
    assert!(closed(&w), "not before the time is up");
    frames(&mut w, SHORT);
    assert!(strip(&w).is_some(), "the strip comes");
}

/// Ctrl+A, Shift with an arrow key and Shift with a click or a double click bring none: only a drag, a double click and a triple click do.
#[test]
fn a_selection_by_the_keyboard_or_with_shift_brings_no_strip() {
    let (mut w, _) = words();
    frames(&mut w, REST_FRAMES);
    key(&mut w, Key::A, Modifiers::COMMAND);
    assert_eq!(w.state().edited_text_selection(), Some((0, 7)), "Ctrl+A selected all");
    frames(&mut w, REST_FRAMES);
    assert!(closed(&w), "Ctrl+A");
    let (start, end) = (spot(&w, 1), spot(&w, 7));
    click(&mut w, start);
    frames(&mut w, REST_FRAMES);
    hold(&mut w, Modifiers::SHIFT);
    click(&mut w, end);
    frames(&mut w, REST_FRAMES);
    assert!(w.state().edited_text_selection().is_some_and(|(from, to)| from < to), "Shift and a click extended the selection");
    assert!(closed(&w), "Shift with a click");
    click(&mut w, end);
    click(&mut w, end);
    frames(&mut w, REST_FRAMES);
    assert!(closed(&w), "Shift with a double click");
    hold(&mut w, Modifiers::NONE);
}

/// A key pressed while the strip waits ends the wait, whatever the selection then is.
#[test]
fn a_key_within_the_wait_ends_it() {
    let (mut w, _) = words();
    for (name, pressed, modifiers) in [("Shift+Left", Key::ArrowLeft, Modifiers::SHIFT), ("Ctrl+A", Key::A, Modifiers::COMMAND)] {
        drag_select(&mut w, 4, 7);
        frames(&mut w, SHORT / 2);
        key_without_waiting(&mut w, pressed, modifiers);
        assert!(w.state().edited_text_selection().is_some_and(|(from, to)| from < to), "{name}: words are still selected");
        frames(&mut w, REST_FRAMES);
        assert!(closed(&w), "{name}");
    }
}

/// While the strip waits the window asks for a frame when the time is up and not for one after another.
#[test]
fn the_wait_asks_for_one_frame_when_the_time_is_up() {
    let (mut w, _) = words();
    drag_select(&mut w, 4, 7);
    frames(&mut w, 4);
    let delay = w.output().viewport_output.get(&ViewportId::ROOT).map(|v| v.repaint_delay);
    assert!(delay.is_some_and(|d| d > Duration::ZERO && d <= Duration::from_millis(200)), "{delay:?}");
    assert!(closed(&w));
}

/// A click that selects nothing, and a selection made with the keyboard, bring no strip.
#[test]
fn a_click_and_a_selection_by_the_keyboard_bring_no_strip() {
    let (mut w, _) = words();
    // The box was opened with a click at this place just before: a click within egui's double-click time is the second of two, which selects a word.
    frames(&mut w, REST_FRAMES);
    let inside = spot(&w, 3);
    crate::support::click(&mut w, inside);
    assert_eq!(w.state().edited_text_selection(), Some((3, 3)), "a single click sets the caret");
    frames(&mut w, REST_FRAMES);
    assert!(closed(&w), "a click selects nothing");
    for _ in 0..3 {
        key(&mut w, Key::ArrowLeft, Modifiers::SHIFT);
    }
    assert!(w.state().edited_text_selection().is_some_and(|(from, to)| from < to), "the keyboard selected words");
    frames(&mut w, REST_FRAMES);
    assert!(closed(&w), "a selection by the keyboard brings no strip");
}

/// The keys go on to the open text: a letter replaces the words and the strip goes; an arrow moves the caret; Tab gives the strip no focus.
#[test]
fn the_strip_takes_no_key_from_the_open_text() {
    let (mut w, _) = words();
    drag_select(&mut w, 4, 7);
    frames(&mut w, REST_FRAMES);
    assert!(strip(&w).is_some());
    type_text(&mut w, "too");
    assert_eq!(w.state().edited_text(), Some("one too"), "the letters replaced the words selected");
    assert!(closed(&w), "typing closes the strip");
    drag_select(&mut w, 4, 7);
    frames(&mut w, REST_FRAMES);
    assert!(strip(&w).is_some());
    key(&mut w, Key::ArrowLeft, Modifiers::NONE);
    assert_eq!(w.state().edited_text_selection(), Some((4, 4)), "the arrow moved the caret to the start of the words");
    assert!(closed(&w));
    drag_select(&mut w, 4, 7);
    frames(&mut w, REST_FRAMES);
    key(&mut w, Key::Tab, Modifiers::NONE);
    assert!(focused_name(&w).is_none_or(|name| !["Font", "Font Size", "Bold", "Italic"].contains(&name.as_str())), "no focus for the strip");
    assert!(closed(&w), "a key closes it");
}

/// With "Pressing ENTER commits shape text" on, Enter ends the text while the strip is up, as without it.
#[test]
fn enter_still_ends_the_text_while_the_strip_is_up() {
    let (mut w, a) = words();
    run_command(&mut w, "window.enterEndsText", json!({"on": true}));
    drag_select(&mut w, 4, 7);
    frames(&mut w, REST_FRAMES);
    assert!(strip(&w).is_some());
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(w.state().edited_text(), None, "Enter ended the text");
    assert_eq!(text_of(&w, a), "one two", "and wrote nothing of its own");
    assert!(closed(&w));
}

/// Escape closes the strip and leaves the text open with the words selected; the next Escape ends the text.
#[test]
fn escape_closes_the_strip_and_leaves_the_text_open() {
    let (mut w, _) = words();
    drag_select(&mut w, 4, 7);
    frames(&mut w, REST_FRAMES);
    assert!(strip(&w).is_some());
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(closed(&w), "the strip closed");
    assert_eq!((w.state().edited_text(), w.state().edited_text_selection()), (Some("one two"), Some((4, 7))));
    frames(&mut w, REST_FRAMES);
    assert!(closed(&w), "and does not come back for the same selection");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(w.state().edited_text(), None, "the second Escape ends the text");
}

/// A press elsewhere takes the strip away: in the open text, on the drawing and on the ribbon.
#[test]
fn a_press_elsewhere_closes_the_strip() {
    let (mut w, _) = words();
    drag_select(&mut w, 4, 7);
    frames(&mut w, REST_FRAMES);
    let inside = spot(&w, 1);
    crate::support::click(&mut w, inside);
    frames(&mut w, REST_FRAMES);
    assert!(closed(&w), "a click in the text closes it and selects nothing");
    drag_select(&mut w, 0, 3);
    frames(&mut w, REST_FRAMES);
    assert!(strip(&w).is_some(), "a new selection brings a new strip");
    let out = at(&w, 9.0, 2.0);
    crate::support::click(&mut w, out);
    frames(&mut w, SHORT);
    assert!(closed(&w), "a click on the page closes it");
    assert_eq!(w.state().edited_text(), None, "and ends the text, as before");
}

/// A press on a control of the strip formats the selected words, and the text stays open with them selected and the strip up; letters typed next replace them.
#[test]
fn bold_in_the_strip_formats_the_words_and_leaves_the_text_open() {
    let (mut w, a) = words();
    drag_select(&mut w, 4, 7);
    frames(&mut w, REST_FRAMES);
    let steps = undo_len(&w);
    press(&mut w, "ribbon.mini.Bold");
    w.rest();
    assert_eq!(styles(&w, a, 4, 7), (false, true), "\"two\" is bold");
    assert_eq!(undo_len(&w), steps + 2, "what was typed, and the style");
    assert_eq!((w.state().edited_text(), w.state().edited_text_selection()), (Some("one two"), Some((4, 7))));
    assert!(strip(&w).is_some(), "the strip stays");
    type_text(&mut w, "one");
    assert_eq!(w.state().edited_text(), Some("one one"), "the keyboard went back to the text");
    assert!(!look(&w, a).bold, "only the selected word was bold");
}

/// Format Painter and the order buttons are the right-click strip's: with the shape alone beside another, Bring Forward is live.
#[test]
fn the_strip_greys_as_the_right_click_strip_does() {
    let (mut w, _) = words();
    drag_select(&mut w, 4, 7);
    frames(&mut w, REST_FRAMES);
    assert!(live(&w, "MiniBringForward") && live(&w, "MiniSendBackward"));
}

/// A shape at the top of the page: the strip stays inside the window and covers none of the words.
#[test]
fn at_the_top_of_the_drawing_the_strip_covers_no_word() {
    let mut w = edit_window(WIDE);
    crate::edit::text::editing::drag_tile_to(&mut w, "Rectangle", 3.0, 7.4);
    click_at(&mut w, 3.0, 7.4);
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "one two");
    drag_select(&mut w, 4, 7);
    frames(&mut w, REST_FRAMES);
    let strip = strip(&w).expect("the strip");
    assert!(!strip.intersects(selected_rows(&w)), "{strip:?} {:?}", selected_rows(&w));
    assert!(w.ctx.content_rect().contains_rect(strip), "{strip:?}");
}

/// Options, General, Show Mini Toolbar on selection: off, selecting words brings nothing; a right click still does.
#[test]
fn with_the_option_off_selecting_words_brings_no_strip() {
    let (mut w, _) = words();
    run_command(&mut w, "window.miniToolbarOnSelection", json!({"on": false}));
    assert_eq!(w.state().window_state()["miniToolbarOnSelection"], json!(false));
    drag_select(&mut w, 4, 7);
    frames(&mut w, REST_FRAMES);
    assert!(closed(&w));
    let words = spot(&w, 5);
    crate::window::mini_toolbar::mini_toolbar::right_click(&mut w, words);
    assert!(strip(&w).is_some(), "the right click brings it");
    run_command(&mut w, "window.miniToolbarOnSelection", json!({}));
    assert_eq!(w.state().window_state()["miniToolbarOnSelection"], json!(true), "without on it is turned over");
}

/// The box of the General page is ticked at first, and OK keeps what a person chose.
#[test]
fn the_general_page_has_the_box_and_ok_keeps_it() {
    let mut w = window(DiacraftApp::new(Session::new(), None), [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "window.options", json!({"tab": "General"}));
    assert!(w.state().element("options.miniOnSelection").is_some(), "the General page has the box");
    press(&mut w, "options.miniOnSelection");
    w.rest();
    assert_eq!(w.state().window_state()["miniToolbarOnSelection"], json!(true), "nothing is sent before OK");
    press(&mut w, "options.ok");
    w.rest();
    assert_eq!(w.state().window_state()["miniToolbarOnSelection"], json!(false));
}

/// The choice is kept with the person's settings and is there at the next start.
#[test]
fn the_choice_is_kept_with_the_settings() {
    let host = Arc::new(MemoryHost::default());
    let start = |host: &Arc<MemoryHost>| {
        let (profile, report) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
        assert!(!report.has_problems(), "{report:?}");
        window(DiacraftApp::new(Session::new(), None).with_prefs(profile), [900.0, 600.0])
    };
    let mut first = start(&host);
    first.rest();
    assert_eq!(first.state().window_state()["miniToolbarOnSelection"], json!(true), "on at first");
    run_command(&mut first, "window.miniToolbarOnSelection", json!({"on": false}));
    first.state_mut().on_exit();
    drop(first);
    let text = host.config_text().unwrap_or_default();
    assert!(text.contains("mini_toolbar_on_selection = false"), "{text}");
    let second = start(&host);
    assert_eq!(second.state().window_state()["miniToolbarOnSelection"], json!(false));
}

/// Pictures of the text strip over words selected by a drag, by a double click and by a triple click, in both looks, written to the folder `STRIP_SHOTS` names.
/// Not a test of anything.
#[test]
#[ignore = "writes pictures of the text strip over selected words to STRIP_SHOTS, for a person to look at"]
fn a_look_at_the_strip_over_selected_words() {
    let dir = std::path::PathBuf::from(std::env::var_os("STRIP_SHOTS").expect("STRIP_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for theme in ["light", "dark"] {
        for (name, clicks) in [("strip-after-a-drag", 0), ("strip-after-a-double-click", 2), ("strip-after-a-triple-click", 3)] {
            let textures = Textures::default();
            let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
                .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
            let mut w = fast_window_with(app, WIDE, textures.clone());
            w.rest();
            run_command(&mut w, "view.zoom", json!({"percent": 100}));
            run_command(&mut w, "window.theme", json!({"theme": theme}));
            let (mut w, _) = typed(w);
            if clicks == 0 {
                drag_select(&mut w, 4, 7);
            } else {
                frames(&mut w, REST_FRAMES);
                let on_two = spot(&w, 5);
                for _ in 0..clicks {
                    click(&mut w, on_two);
                }
            }
            frames(&mut w, REST_FRAMES);
            save_png(&dir.join(format!("{theme}-{name}.png")), paint(&w, &textures));
        }
    }
}
