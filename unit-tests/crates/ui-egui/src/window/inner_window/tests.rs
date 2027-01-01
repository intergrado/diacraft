use egui::{Rect, pos2, vec2};

use super::*;
use crate::panes::Pane;

fn screen() -> Rect {
    Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 800.0))
}

fn place(x: f32, y: f32, w: f32, h: f32) -> Place {
    Place::new(pos2(x, y), vec2(w, h))
}

#[test]
fn a_window_stays_whole_inside_the_program_window() {
    let least = vec2(200.0, 120.0);
    assert_eq!(place(100.0, 100.0, 300.0, 400.0).fitted(least, screen()), place(100.0, 100.0, 300.0, 400.0));
    assert_eq!(place(-900.0, -50.0, 300.0, 400.0).fitted(least, screen()), place(0.0, 0.0, 300.0, 400.0), "over the top left edge");
    assert_eq!(place(5000.0, 5000.0, 300.0, 400.0).fitted(least, screen()), place(700.0, 400.0, 300.0, 400.0), "over the bottom right edge");
    assert_eq!(place(0.0, 0.0, 5000.0, 5000.0).fitted(least, screen()), place(0.0, 0.0, 1000.0, 800.0), "never larger than the window");
    assert_eq!(place(10.0, 10.0, 20.0, 10.0).fitted(least, screen()).size, vec2(200.0, 120.0), "never under its least size");
}

#[test]
fn a_window_that_does_not_fit_a_small_screen_takes_the_screen() {
    let small = Rect::from_min_size(pos2(0.0, 0.0), vec2(150.0, 90.0));
    let fitted = place(40.0, 40.0, 300.0, 400.0).fitted(vec2(200.0, 120.0), small);
    assert_eq!(fitted, place(0.0, 0.0, 150.0, 90.0), "the least size gives way to the window");
}

#[test]
fn odd_numbers_give_a_place_and_not_a_panic() {
    let least = vec2(200.0, 120.0);
    for odd in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let fitted = place(odd, odd, odd, odd).fitted(least, screen());
        assert!(fitted.pos.is_finite() && fitted.size.is_finite(), "{odd}: {fitted:?}");
        assert!(screen().contains_rect(fitted.rect()), "{odd}: {fitted:?}");
    }
    let empty = Rect::from_min_size(pos2(0.0, 0.0), vec2(0.0, 0.0));
    assert_eq!(place(1.0, 2.0, 3.0, 4.0).fitted(least, empty), place(1.0, 2.0, 3.0, 4.0), "no window to fit to, nothing changes");
    let kept = place(1.0, 2.0, 300.0, 400.0);
    assert_eq!(kept.resized(Edges::ALL[1], vec2(f32::NAN, 0.0), least), kept);
}

#[test]
fn an_edge_follows_the_pointer_and_stops_at_the_least_size() {
    let least = vec2(200.0, 120.0);
    let start = place(100.0, 100.0, 300.0, 300.0);
    let [left, right, top, bottom, top_left, top_right, bottom_left, bottom_right] = Edges::ALL;
    assert_eq!(start.resized(right, vec2(40.0, 99.0), least), place(100.0, 100.0, 340.0, 300.0), "a side moves one way only");
    assert_eq!(
        start.resized(left, vec2(-30.0, 0.0), least),
        place(70.0, 100.0, 330.0, 300.0),
        "the left side moves the corner and keeps the right side"
    );
    assert_eq!(start.resized(top, vec2(0.0, 50.0), least), place(100.0, 150.0, 300.0, 250.0));
    assert_eq!(start.resized(bottom, vec2(0.0, -500.0), least), place(100.0, 100.0, 300.0, 120.0), "stops at the least height");
    assert_eq!(start.resized(left, vec2(500.0, 0.0), least), place(200.0, 100.0, 200.0, 300.0), "the right side stays where it was");
    assert_eq!(start.resized(top_left, vec2(10.0, 10.0), least), place(110.0, 110.0, 290.0, 290.0));
    assert_eq!(start.resized(top_right, vec2(10.0, 10.0), least), place(100.0, 110.0, 310.0, 290.0));
    assert_eq!(start.resized(bottom_left, vec2(10.0, 10.0), least), place(110.0, 100.0, 290.0, 310.0));
    assert_eq!(start.resized(bottom_right, vec2(10.0, 10.0), least), place(100.0, 100.0, 310.0, 310.0));
}

#[test]
fn windows_floated_one_after_another_do_not_hide_each_other() {
    let origin = pos2(50.0, 80.0);
    let size = vec2(280.0, 400.0);
    let first = Place::stacked(origin, size, 0);
    let second = Place::stacked(origin, size, 1);
    assert_eq!(first.pos, pos2(74.0, 80.0));
    assert_eq!(second.pos - first.pos, vec2(28.0, 28.0));
    assert_eq!(Place::stacked(origin, size, 6), first, "the step wraps after six");
}

#[test]
fn a_window_is_found_by_its_word_or_its_title() {
    assert_eq!(Window::from_name("shapes"), Some(Window::Shapes));
    assert_eq!(Window::from_name(" Shapes "), Some(Window::Shapes));
    assert_eq!(Window::from_name("size_position"), Some(Window::Pane(Pane::SizePosition)));
    assert_eq!(Window::from_name("Pan & Zoom"), Some(Window::Pane(Pane::PanZoom)));
    assert_eq!(Window::from_name("nothing"), None);
    assert!(Window::Pane(Pane::ShapeData).can_float() && Window::Shapes.can_float());
    assert!(!Window::Pane(Pane::Help).can_float());
    for pane in Pane::ALL {
        let window = Window::Pane(pane);
        assert_eq!(Window::from_name(window.word()), Some(window));
        assert!(window.least().x >= 100.0 && window.least().y >= 100.0);
    }
}

#[test]
fn the_windows_that_float_are_remembered_by_their_place() {
    let mut floats = Floats::default();
    let (shapes, data) = (Window::Shapes, Window::Pane(Pane::ShapeData));
    floats.set(shapes, place(10.0, 20.0, 300.0, 400.0));
    floats.set(data, place(50.0, 60.0, 250.0, 300.0));
    assert!(floats.is_floating(shapes) && floats.is_floating(data) && floats.count() == 2);
    floats.set(shapes, place(11.0, 21.0, 300.0, 400.0));
    assert_eq!(floats.count(), 2, "a window has one place");
    floats.move_to(data, pos2(70.0, 80.0));
    assert_eq!(floats.place(data), Some(place(70.0, 80.0, 250.0, 300.0)));
    floats.move_to(Window::Pane(Pane::PanZoom), pos2(1.0, 1.0));
    assert!(!floats.is_floating(Window::Pane(Pane::PanZoom)), "a window that does not float is not moved into floating");
    assert!(floats.covers(pos2(100.0, 100.0)) && !floats.covers(pos2(900.0, 700.0)));
}

#[test]
fn a_window_shown_elsewhere_keeps_the_place_it_was_put_at() {
    let mut floats = Floats::default();
    let data = Window::Pane(Pane::ShapeData);
    floats.show_at(data, place(1.0, 2.0, 250.0, 300.0));
    assert_eq!((floats.place(data), floats.wanted(data)), (None, None), "a window that does not float is shown nowhere");
    let (wanted, shown) = (place(1500.0, 60.0, 250.0, 300.0), place(550.0, 60.0, 250.0, 300.0));
    floats.set(data, wanted);
    floats.show_at(data, shown);
    assert_eq!((floats.place(data), floats.wanted(data), floats.kept(data)), (Some(shown), Some(wanted), Some(wanted)));
    assert!(floats.covers(pos2(600.0, 100.0)) && !floats.covers(pos2(1600.0, 100.0)), "it covers what it is shown over");
    assert!(floats.close(data));
    assert_eq!((floats.wanted(data), floats.take_reopen(data)), (None, Some(wanted)));
}

#[test]
fn a_docked_window_forgets_it_floated_and_a_closed_one_floats_again_where_it_stood() {
    let mut floats = Floats::default();
    let data = Window::Pane(Pane::ShapeData);
    floats.set(data, place(50.0, 60.0, 250.0, 300.0));
    assert!(floats.dock(data));
    assert!(!floats.is_floating(data) && !floats.dock(data));
    assert_eq!(floats.take_reopen(data), None, "docked, it opens docked");
    assert_eq!(floats.kept(data), Some(place(50.0, 60.0, 250.0, 300.0)), "the place stays for the next float");
    floats.set(data, place(55.0, 65.0, 250.0, 300.0));
    assert!(floats.close(data));
    assert!(!floats.is_floating(data));
    assert_eq!(floats.take_reopen(data), Some(place(55.0, 65.0, 250.0, 300.0)), "closed while floating, it floats again where it stood");
    assert_eq!(floats.take_reopen(data), None, "once");
    assert!(!floats.close(data), "a window that did not float is not marked");
    assert_eq!(floats.take_reopen(data), None);
}

#[test]
fn a_docked_size_is_noted_for_each_window() {
    let mut floats = Floats::default();
    let size = Window::Pane(Pane::SizePosition);
    assert_eq!(floats.docked_size(size), None);
    floats.note_docked(size, vec2(280.0, 300.0));
    floats.note_docked(size, vec2(300.0, 310.0));
    assert_eq!(floats.docked_size(size), Some(vec2(300.0, 310.0)));
}

#[test]
fn a_window_never_floated_has_a_size_a_dock_would_give_it() {
    let canvas = Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 700.0));
    let size = Window::Pane(Pane::PanZoom).default_size(Some(canvas));
    assert_eq!(size, vec2(280.0, 600.0), "as high as the drawing less a margin, and at most 600");
    let short = Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 100.0));
    assert_eq!(Window::Pane(Pane::PanZoom).default_size(Some(short)).y, 120.0, "never under the least height");
    assert!(Window::Shapes.default_size(None).y <= 600.0);
}
