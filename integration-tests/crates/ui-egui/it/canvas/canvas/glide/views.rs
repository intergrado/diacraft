//! A view that the Pan & Zoom pane moves: by a click and by the slider it glides, and under a drag it follows the hand.

use diacraft_ui_egui::canvas::view::Fit;
use egui::{Key, Modifiers};
use serde_json::json;

use super::*;
use crate::panes::panes::open;
use crate::support::{button, click, move_to};

/// Where the page is painted, and where it is as every answer has it.
fn painted_and_true(w: &Window) -> (Rect, [f32; 4]) {
    (w.state().canvas_report().page.expect("the page is painted"), w.state().shown_page_rect().unwrap())
}

fn is_there(w: &Window) -> bool {
    let (painted, [left, top, width, _]) = painted_and_true(w);
    (painted.left() - left).abs() < 0.5 && (painted.top() - top).abs() < 0.5 && (painted.width() - width).abs() < 0.5
}

fn pane_window(textures: &Textures) -> Window {
    let mut w = gliding_window([1280.0, 900.0], textures, |app| app);
    blue_and_red(&mut w);
    open(&mut w, "pan_zoom");
    run_command(&mut w, "view.zoom", json!({"percent": 200}));
    w
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

#[test]
fn a_click_in_the_pane_lets_the_view_glide_there() {
    let textures = Textures::default();
    let mut w = pane_window(&textures);
    let (thumb, view) = (rect_of(&w, "pane.pan_zoom.thumb"), rect_of(&w, "pane.pan_zoom.view"));
    let place = thumb.right_bottom() - egui::vec2(12.0, 12.0);
    assert!(!view.contains(place), "a place outside the rectangle");
    let was = painted_and_true(&w).0;
    click(&mut w, place);
    assert!(gliding(&w));
    let goal = painted_and_true(&w).1;
    assert!((goal[0] - was.left()).abs() > 50.0, "the view is the new one at once: {goal:?} {was:?}");
    let away = |w: &Window| (painted_and_true(w).0.left() - goal[0]) / (was.left() - goal[0]);
    after(&mut w, 100);
    let middle = away(&w);
    assert!((middle - 0.125).abs() < 0.02, "an eighth of the way is left after half the time: {middle}");
    after(&mut w, 100);
    assert!(!gliding(&w) && is_there(&w));
    w.rest();
}

#[test]
fn a_key_on_the_slider_lets_the_zoom_glide_and_a_second_goes_on_from_there() {
    let textures = Textures::default();
    let mut w = pane_window(&textures);
    let thumb = rect_of(&w, "pane.pan_zoom.slider").center_top() + egui::vec2(0.0, 9.0);
    click(&mut w, thumb);
    after(&mut w, 300);
    let press = |w: &mut Window| {
        w.input_mut().events.push(egui::Event::Key {
            key: Key::ArrowDown,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
        w.step();
    };
    let width = |w: &Window| painted_and_true(w).0.width();
    let was = width(&w);
    press(&mut w);
    assert!(gliding(&w));
    after(&mut w, 40);
    let on_the_way = width(&w);
    assert!(on_the_way < was - 1.0 && on_the_way > painted_and_true(&w).1[2] + 1.0, "{on_the_way} between {was} and {}", painted_and_true(&w).1[2]);
    press(&mut w);
    assert!((width(&w) - on_the_way).abs() < 1.0, "it goes on from where it is: {} {on_the_way}", width(&w));
    after(&mut w, 200);
    assert!(!gliding(&w) && is_there(&w));
}

#[test]
fn a_drag_in_the_pane_follows_the_hand_and_the_wheel_does_not_glide() {
    let textures = Textures::default();
    let mut w = pane_window(&textures);
    let from = rect_of(&w, "pane.pan_zoom.view").center();
    move_to(&mut w, from);
    button(&mut w, from, true);
    for step in 1..=4 {
        move_to(&mut w, from + egui::vec2(6.0 * step as f32, 0.0));
        w.step();
        assert!(!gliding(&w) && is_there(&w), "step {step}");
    }
    button(&mut w, from + egui::vec2(24.0, 0.0), false);
    assert!(!gliding(&w));
    for command in ["view.zoomIn", "view.fitPage"] {
        run_and_step(&mut w, command, json!({}));
        assert!(!gliding(&w) && is_there(&w), "`{command}` from anywhere else jumps");
    }
}

/// The slider's bottom is Fit to Window: the view glides to the fit, is then exactly there, and the fit holds, so that it follows the window.
#[test]
fn a_glide_to_the_whole_page_ends_in_the_fit_which_then_follows_the_window() {
    let textures = Textures::default();
    let mut w = pane_window(&textures);
    let bottom = rect_of(&w, "pane.pan_zoom.slider").center_bottom() - egui::vec2(0.0, 9.0);
    click(&mut w, bottom);
    assert!(gliding(&w));
    after(&mut w, 300);
    assert!(!gliding(&w) && is_there(&w));
    assert_eq!(w.state().shown_view().unwrap().0.fit, Fit::Page);
    let before = w.state().zoom();
    w.set_size(egui::vec2(1000.0, 700.0));
    w.rest();
    assert!(w.state().zoom() < before, "the fit follows the window: {before} then {}", w.state().zoom());
}

/// A box drawn beside the rectangle is taken when the button comes up, and the view glides to it as it does to a place clicked.
#[test]
fn a_box_drawn_in_the_pane_lets_the_view_glide_when_the_button_comes_up() {
    let textures = Textures::default();
    let mut w = pane_window(&textures);
    let from = rect_of(&w, "pane.pan_zoom.thumb").right_bottom() - egui::vec2(50.0, 40.0);
    assert!(!rect_of(&w, "pane.pan_zoom.view").expand(8.0).contains(from), "a place beside the rectangle");
    move_to(&mut w, from);
    button(&mut w, from, true);
    for step in 1..=4 {
        move_to(&mut w, from + egui::vec2(6.0 * step as f32, 4.0 * step as f32));
        w.step();
        assert!(!gliding(&w) && is_there(&w), "nothing moves while it is drawn: step {step}");
    }
    button(&mut w, from + egui::vec2(24.0, 16.0), false);
    assert!(gliding(&w));
    after(&mut w, 200);
    assert!(!gliding(&w) && is_there(&w));
    w.rest();
}

#[test]
fn with_the_setting_off_the_view_jumps() {
    let textures = Textures::default();
    let mut w = pane_window(&textures);
    run_command(&mut w, "window.transitions", json!({"on": false}));
    let place = rect_of(&w, "pane.pan_zoom.thumb").right_bottom() - egui::vec2(12.0, 12.0);
    click(&mut w, place);
    assert!(!gliding(&w) && is_there(&w));
}
