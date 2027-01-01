//! The decimal mark of the person's region (`docs/commands/window.md`) on the drawing and in the panes: a box shows the comma where the person writes it and
//! reads the point beside it, and the status bar, the rulers and the labels of a drag have it. What a program reads of the window keeps the point.

use egui::{Event, Key, Modifiers, PointerButton};
use serde_json::{Value, json};

use super::audit::every_text;
use crate::edit::draw::lock_ghost::{drop_at, execute, press_and_move, release, select};
use crate::edit::text::editing::{at, click_at, edit_window, edit_window_with, frame_of, key, shape_ids};
use crate::panes::panes::{click_on, shown_in, type_in};
use crate::support::{Window, in_region, input, move_to, run_command};

const SIZE: [f32; 2] = [1280.0, 900.0];

/// The boxes of Size & Position for a shape with a width and a height.
const PLACE: [&str; 5] = ["pane.size.x", "pane.size.y", "pane.size.width", "pane.size.height", "pane.size.angle"];

/// A rectangle 1.5 by 0.75 inches with its pin at (4.25, 5), selected, with the pane `pane` open.
fn add_a_rectangle(w: &mut Window, pane: &str) -> u32 {
    let id = drop_at(w, "rectangle", (4.25, 5.0));
    execute(w, "shape.size", json!({"ids": [id], "width": 1.5, "height": 0.75, "page": 1}));
    select(w, &[id]);
    run_command(w, "window.pane", json!({"pane": pane, "shown": true}));
    id
}

/// A window of a person of the region `tag` on a page in inches with that rectangle.
fn window_of(tag: &'static str, pane: &str) -> (Window, u32) {
    let mut w = in_region(tag, || edit_window(SIZE));
    let id = add_a_rectangle(&mut w, pane);
    (w, id)
}

fn revision(w: &Window) -> u64 {
    w.state().session().revision()
}

/// The texts the last frame painted.
fn painted(w: &Window) -> Vec<String> {
    every_text(w).into_iter().map(|(text, _)| text).collect()
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

#[test]
fn size_and_position_shows_the_comma_and_reads_both_marks() {
    let (mut w, id) = window_of("de-DE", "size_position");
    assert_eq!(PLACE.map(|name| shown_in(&w, name)), ["4,25 in", "5 in", "1,5 in", "0,75 in", "0 deg"]);
    for (typed, inches, shown) in [
        ("2,5", 2.5, "2,5 in"),
        ("2.25", 2.25, "2,25 in"),
        ("0 ft 1,75 in", 1.75, "0 ft. 1,75 in."),
        ("0,25 ft", 3.0, "0,25 ft"),
        ("1,25 in * 2", 2.5, "2,5 in"),
        (",5", 0.5, "0,5 in"),
        ("2,54 cm", 1.0, "2,54 cm"),
    ] {
        type_in(&mut w, "pane.size.width", typed);
        assert!(near(frame_of(&w, id).2, inches), "{typed}: {:?}", frame_of(&w, id));
        assert_eq!(shown_in(&w, "pane.size.width"), shown, "{typed}");
    }
    type_in(&mut w, "pane.size.angle", "22,5");
    assert_eq!(shown_in(&w, "pane.size.angle"), "22,5 deg");
    let placed = execute(&mut w, "shape.placement", json!({"ids": [id], "page": 1}));
    assert!(near(placed["shapes"][0]["angle"].as_f64().unwrap(), 22.5), "{placed}");
    assert_eq!(w.state().selection_summary().as_deref(), Some("Width: 1 in   Height: 0,75 in   Angle: 22,5 deg"));
}

/// The words are those of a region with a point, and the drawing stays as it was. A mark of thousands is never read, wherever the person is.
#[test]
fn a_mark_of_thousands_and_a_comma_between_two_lengths_are_refused_in_the_words_of_every_region() {
    let (mut german, id) = window_of("de-DE", "size_position");
    let (mut american, _) = window_of("en-US", "size_position");
    for typed in ["1.234,5", "1,234.5", "1,234,5", "5', 6\"", "5',6\"", "1,5, 2"] {
        for w in [&mut german, &mut american] {
            type_in(w, "pane.size.width", typed);
            assert!(near(frame_of(w, id).2, 1.5), "{typed}");
        }
        let words = german.state().pane_field_refusal("pane.size.width").map(str::to_owned);
        assert!(words.as_ref().is_some_and(|words| words.contains("A comma between values is not allowed")), "{typed}: {words:?}");
        assert_eq!(words.as_deref(), american.state().pane_field_refusal("pane.size.width"), "{typed}");
    }
    type_in(&mut american, "pane.size.width", "2,5");
    assert!(american.state().pane_field_refusal("pane.size.width").is_some(), "a comma is no decimal mark in the United States");
    assert!(near(frame_of(&american, id).2, 1.5));
}

/// A formula is worked out once, and the box shows its number. One that names a cell is refused, whether the shape has that cell or not.
#[test]
fn a_formula_in_a_box_is_worked_out_with_the_marks_of_the_region() {
    let (mut german, id) = window_of("de-DE", "size_position");
    let (mut american, _) = window_of("en-US", "size_position");
    for (typed, inches, shown) in
        [("=MAX(1;2)", 2.0, "2 in"), ("=MAX(1,2)", 1.2, "1,2 in"), ("=MAX(1, 2)", 2.0, "2 in"), ("=MAX(1,5 in;2 cm)", 1.5, "1,5 in")]
    {
        type_in(&mut german, "pane.size.width", typed);
        assert!(near(frame_of(&german, id).2, inches), "{typed}: {:?}", frame_of(&german, id));
        assert_eq!(shown_in(&german, "pane.size.width"), shown, "{typed}");
    }
    type_in(&mut american, "pane.size.width", "=MAX(1,2)");
    assert!(near(frame_of(&american, id).2, 2.0), "the comma parts the arguments where the point is the mark");
    type_in(&mut german, "pane.size.angle", "=90/4");
    assert_eq!(shown_in(&german, "pane.size.angle"), "22,5 deg");
    let (before, frame) = (revision(&german), frame_of(&german, id));
    for (typed, words) in [
        ("=1/0", "The formula gives #DIV/0!."),
        ("=MAX(1;", "The formula cannot be read"),
        ("=MAX(1,2,3)", "The formula cannot be read"),
        ("=Height*2", "A formula in this box takes numbers and functions"),
        ("=Hieght*2", "A formula in this box takes numbers and functions"),
    ] {
        type_in(&mut german, "pane.size.width", typed);
        let said = german.state().pane_field_refusal("pane.size.width").unwrap_or_default().to_owned();
        assert!(said.starts_with(words), "{typed}: {said}");
    }
    assert_eq!((revision(&german), frame_of(&german, id)), (before, frame), "what is refused changes nothing");
}

#[test]
fn a_formula_typed_for_several_shapes_gives_each_its_number() {
    let (mut w, first) = window_of("de-DE", "size_position");
    let second = drop_at(&mut w, "rectangle", (6.5, 5.0));
    execute(&mut w, "shape.size", json!({"ids": [second], "width": 1.0, "height": 0.5, "page": 1}));
    select(&mut w, &[first, second]);
    type_in(&mut w, "pane.size.width", "=MAX(3;1)");
    assert!(near(frame_of(&w, first).2, 3.0) && near(frame_of(&w, second).2, 3.0), "{:?} {:?}", frame_of(&w, first), frame_of(&w, second));
}

/// The box shows four places of a number that has more: what nobody typed is not written back, whatever the mark is.
#[test]
fn a_box_that_was_only_passed_through_leaves_the_number_as_it_was() {
    for tag in ["de-DE", "en-US"] {
        let (mut w, id) = window_of(tag, "size_position");
        execute(&mut w, "shape.size", json!({"ids": [id], "width": 1.0 / 3.0, "height": 2.0 / 3.0, "page": 1}));
        let (before, at_first) = (frame_of(&w, id), revision(&w));
        for name in PLACE {
            click_on(&mut w, name);
            key(&mut w, Key::Enter, Modifiers::NONE);
        }
        assert_eq!((frame_of(&w, id), revision(&w)), (before, at_first), "{tag}");
        // The same text typed again is no change either.
        let shown = shown_in(&w, "pane.size.width");
        type_in(&mut w, "pane.size.width", &shown);
        assert_eq!((frame_of(&w, id), revision(&w)), (before, at_first), "{tag}: {shown}");
    }
}

#[test]
fn a_value_copied_from_one_box_is_pasted_into_another() {
    let (mut w, id) = window_of("de-DE", "size_position");
    click_on(&mut w, "pane.size.width");
    key(&mut w, Key::A, crate::files::saving::ctrl());
    input(&mut w, Event::Copy);
    let commands = w.output().platform_output.commands.clone();
    let copied = commands.iter().find_map(|command| match command {
        egui::OutputCommand::CopyText(text) => Some(text.clone()),
        _ => None,
    });
    assert_eq!(copied.as_deref(), Some("1,5 in"), "{commands:?}");
    click_on(&mut w, "pane.size.height");
    key(&mut w, Key::A, crate::files::saving::ctrl());
    input(&mut w, Event::Paste("1,5 in".to_owned()));
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(near(frame_of(&w, id).3, 1.5), "{:?}", frame_of(&w, id));
}

#[test]
fn format_shape_shows_the_comma_and_reads_both_marks() {
    let (mut w, id) = window_of("de-DE", "format_shape");
    type_in(&mut w, "pane.format.line.weight", "0,75");
    assert_eq!(shown_in(&w, "pane.format.line.weight"), "0,75 pt");
    type_in(&mut w, "pane.format.line.weight", "=1 pt + 0,5 pt");
    assert_eq!(shown_in(&w, "pane.format.line.weight"), "1,5 pt");
    type_in(&mut w, "pane.format.line.weight", "2.25 pt");
    assert_eq!(shown_in(&w, "pane.format.line.weight"), "2,25 pt");
    // A transparency goes by half percents.
    type_in(&mut w, "pane.format.fill.transparency", "33,5%");
    assert_eq!(shown_in(&w, "pane.format.fill.transparency"), "33,5%");
    let look = execute(&mut w, "shape.formatting", json!({"ids": [id], "page": 1}));
    let look = &look["shapes"][0];
    assert!(near(look["weight"].as_f64().unwrap(), 2.25), "{look}");
    // The presets of the rounding say their length behind the name.
    click_on(&mut w, "pane.format.line.rounding.presets");
    let list = painted(&w);
    let listed = |text: &str| list.iter().any(|painted| painted == text);
    assert!(listed("Least rounding, 0,0625 in") && listed("Medium rounding, 0,25 in") && !listed("Medium rounding, 0.25 in"), "{list:?}");
    click_on(&mut w, "pane.format.line.rounding.presets.4");
    assert_eq!(shown_in(&w, "pane.format.line.rounding.presets"), "Medium rounding, 0,25 in");
    assert_eq!(shown_in(&w, "pane.format.line.rounding"), "0,25 in");
    run_command(&mut w, "format.options", json!({"section": "Glow"}));
    type_in(&mut w, "pane.format.glow.size", "7,5");
    assert_eq!(shown_in(&w, "pane.format.glow.size"), "7,5 pt");
}

/// The status bar, its menu and the rulers, of a line and of a guide. The state that a program reads has the point.
#[test]
fn the_status_bar_and_the_rulers_have_the_mark_and_the_state_has_the_point() {
    let mut w = in_region("de-DE", || edit_window(SIZE));
    execute(&mut w, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, 1.0], [3.5, 1.0]]}));
    let line = shape_ids(&w)[0];
    select(&mut w, &[line]);
    assert_eq!(w.state().selection_summary().as_deref(), Some("Length: 2,5 in   Angle: 0 deg"));
    let state = w.state().window_state();
    let length = state["statusBar"].as_array().unwrap().iter().find(|item| item["item"] == "length").unwrap();
    assert_eq!(length["value"], "2.5 in");

    execute(&mut w, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 6.25}));
    click_at(&mut w, 6.25, 6.0);
    assert_eq!(w.state().selection_summary().as_deref(), Some("Vertical guide at 6,25 in"));

    run_command(&mut w, "view.zoom", json!({"percent": 400}));
    let numbers: Vec<String> =
        painted(&w).into_iter().filter(|text| text.parse::<f64>().is_ok() || text.replace(',', ".").parse::<f64>().is_ok()).collect();
    assert!(numbers.iter().any(|text| text.contains(',')), "the rulers have halves and quarters: {numbers:?}");
    assert!(!numbers.iter().any(|text| text.contains('.')), "{numbers:?}");
}

/// A shape dragged to repeat the gap of two others: the two gaps are 1.5 inches.
#[test]
fn the_labels_of_a_drag_have_the_mark_and_the_marks_a_program_reads_have_the_point() {
    let mut w = in_region("de-DE", || edit_window(SIZE));
    run_command(&mut w, "snap.set", json!({"grid": false, "ruler": false}));
    let ids = [2.0, 5.0, 8.2].map(|x| drop_at(&mut w, "rectangle", (x, 4.0)));
    execute(&mut w, "shape.size", json!({"ids": ids, "width": 1.5, "height": 1.0, "page": 1}));
    select(&mut w, &[]);
    let (from, to) = (at(&w, 8.2, 4.0), at(&w, 8.03, 4.0));
    press_and_move(&mut w, from, to);
    // The window draws on while the button is down: it never comes to rest here.
    w.step();
    let marks = w.state().window_state()["drag"]["marks"].clone();
    let gaps = marks.as_array().unwrap().iter().filter(|mark| mark["mark"] == "gap" && mark["label"] == "1.5 in").count();
    assert_eq!(gaps, 2, "{marks}");
    let texts = painted(&w);
    assert!(texts.iter().filter(|text| *text == "1,5 in").count() >= 2 && !texts.iter().any(|text| text == "1.5 in"), "{texts:?}");
    release(&mut w, to);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_label_at_the_edge_of_a_page_that_is_dragged_has_the_mark() {
    let mut w = in_region("de-DE", || edit_window(SIZE));
    run_command(&mut w, "page.size", json!({"page": 1, "width": 8, "height": 6}));
    run_command(&mut w, "view.fitPage", json!({}));
    run_command(&mut w, "autoconnect.set", json!({"on": false}));
    let (start, end) = (at(&w, 8.0, 2.0), at(&w, 6.0, 2.0));
    move_to(&mut w, start);
    input(&mut w, Event::PointerButton { pos: start, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::COMMAND });
    move_to(&mut w, end);
    w.step();
    let state = w.state().window_state()["pageResize"].clone();
    let told = state.as_str().expect("the drag is on").to_owned();
    assert!(told.ends_with(" \u{d7} 6.00 in"), "a program reads the point: {told}");
    let texts = painted(&w);
    assert!(texts.contains(&told.replace('.', ",")), "{told}: {texts:?}");
}

/// The mark is the region's and not the language's. A start in a language with a region after it has both.
#[test]
fn the_language_of_the_window_does_not_change_the_mark() {
    for (asked, language, shown) in [("en-DE", "en", "1,5 in"), ("de", "de", "1.5 in"), ("de-DE", "de", "1,5 in"), ("auto", "en", "1.5 in")] {
        let mut w = edit_window_with(SIZE, |app| app.with_language_override(asked));
        add_a_rectangle(&mut w, "size_position");
        assert_eq!((w.state().display_language_code(), shown_in(&w, "pane.size.width").as_str()), (language, shown), "{asked}");
    }
    let mut w = in_region("de-DE", || edit_window(SIZE));
    add_a_rectangle(&mut w, "size_position");
    for code in ["en", "fr", "de"] {
        run_command(&mut w, "window.displayLanguage", json!({"code": code}));
        assert_eq!(shown_in(&w, "pane.size.width"), "1,5 in", "{code}");
        assert_eq!(w.state().window_state()["displayLanguage"], Value::from(code));
    }
}
