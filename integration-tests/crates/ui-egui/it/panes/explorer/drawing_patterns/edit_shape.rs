//! Edit Pattern Shape: a pattern is drawn in a window of its own from its row in Drawing Explorer, and the question at the close of that window updates the shapes that have it.

use egui::{Event, Modifiers, PointerButton, pos2};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use super::{BOX, choose, is_drawn, look, press, rect_of, steps, window};
use crate::drawings::strip::{cross_rect, front};
use crate::support::{Rest, Window, click, move_to, run_command};

/// The title of the program with the window of the pattern Dots in front.
const TITLE: &str = "Dots (Document Stencil) - DiaCraft";

/// Opens the pattern Dots from its row.
fn open_from_the_row(w: &mut Window) {
    choose(w, "explorer.master.1", "editpattern");
    assert_eq!(w.state().window_title(), TITLE, "{:?}", w.state().notice());
}

fn draw(w: &mut Window, points: [[f64; 2]; 2]) {
    run_command(w, "shape.draw", json!({"page": 1, "tool": "ellipse", "points": points}));
}

fn press_the_cross(w: &mut Window) {
    let (_, view) = front(w);
    let cross = cross_rect(w, view).center();
    click(w, cross);
    w.rest();
}

/// How many shapes the pattern of the drawing holds.
fn drawn(w: &Window) -> usize {
    w.state().session().drawing_document().unwrap().masters.get(0).unwrap().shapes.len()
}

/// The row opens the window, and Yes puts what was drawn into the pattern in one step. Catches a row that opens nothing, and an open or a close with nothing changed that is a step.
#[test]
fn a_pattern_is_drawn_from_its_row_and_yes_updates_the_shapes_that_have_it() {
    let mut w = window();
    run_command(&mut w, "pattern.new", json!({"kind": "fill", "name": "Dots"}));
    run_command(&mut w, "window.explorerBranch", json!({"branch": "fill_patterns", "open": true}));
    let before = steps(&w);
    open_from_the_row(&mut w);
    press_the_cross(&mut w);
    assert!(!is_drawn(&w, "prompt.save"), "nothing changed and nothing is asked");
    assert_eq!(steps(&w), before);

    open_from_the_row(&mut w);
    assert!(!is_drawn(&w, "explorer.branch.fill_patterns"), "the window of a master has no patterns of its own to make");
    draw(&mut w, [[4.0, 5.0], [4.2, 5.2]]);
    press_the_cross(&mut w);
    w.get_by_label("Update Dots and the shapes that use it?");
    press(&mut w, "prompt.save");
    assert_eq!((drawn(&w), steps(&w)), (1, before + 1), "{:?}", w.state().notice());
    run_command(&mut w, "shape.format", json!({"ids": [BOX], "page": 1, "pattern_stencil": "document", "fill_pattern_master": "Dots"}));

    // A double click on the row opens it too, a second after the press before it, with which it would be three clicks.
    for _ in 0..60 {
        w.step();
    }
    let row = rect_of(&w, "explorer.master.1");
    let pos = pos2(row.right() - 12.0, row.center().y);
    move_to(&mut w, pos);
    for pressed in [true, false, true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    }
    w.step();
    w.rest();
    assert_eq!(w.state().window_title(), TITLE);
    draw(&mut w, [[1.0, 1.0], [1.2, 1.2]]);
    press_the_cross(&mut w);
    press(&mut w, "prompt.dont_save");
    assert_eq!((drawn(&w), steps(&w)), (1, before + 2), "No drops the change and is no step");
    assert_eq!(look(&mut w, BOX)["fill_pattern_master"], "Dots");
    assert_eq!(w.state().ui_panics(), 0);
}
