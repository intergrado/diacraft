//! The arithmetic of the shape walk: which shape Tab goes to, the outline round a shape's box and how far the view moves to show it.

use egui::{Event, Key, Modifiers, Pos2, Rect, Vec2, pos2, vec2};

use super::{is_press, outline, pan_into, shift, step, walk_key};

fn press(key: Key, modifiers: Modifiers) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }
}

#[test]
fn tab_goes_to_the_next_shape_and_round_the_end() {
    assert_eq!(step(3, Some(0), false), Some(1));
    assert_eq!(step(3, Some(2), false), Some(0));
    assert_eq!(step(3, None, false), Some(0));
    assert_eq!(step(1, Some(0), false), Some(0));
}

#[test]
fn shift_tab_goes_to_the_shape_before_and_round_the_start() {
    assert_eq!(step(3, Some(2), true), Some(1));
    assert_eq!(step(3, Some(0), true), Some(2));
    assert_eq!(step(3, None, true), Some(2));
    assert_eq!(step(1, Some(0), true), Some(0));
}

#[test]
fn a_place_past_the_end_still_answers_inside_it_and_an_empty_walk_answers_nothing() {
    assert_eq!(step(3, Some(9), true), Some(2));
    assert_eq!(step(3, Some(9), false), Some(0));
    for from in [None, Some(0), Some(4)] {
        assert_eq!(step(0, from, false), None);
        assert_eq!(step(0, from, true), None);
    }
}

#[test]
fn only_tab_and_enter_with_no_modifier_but_shift_are_the_walks() {
    assert_eq!(walk_key(&press(Key::Tab, Modifiers::NONE)), Some((Key::Tab, false)));
    assert_eq!(walk_key(&press(Key::Tab, Modifiers::SHIFT)), Some((Key::Tab, true)));
    assert_eq!(walk_key(&press(Key::Enter, Modifiers::SHIFT)), Some((Key::Enter, true)));
    for modifiers in [Modifiers::CTRL, Modifiers::ALT, Modifiers::COMMAND, Modifiers::MAC_CMD] {
        assert_eq!(walk_key(&press(Key::Tab, modifiers)), None, "{modifiers:?}");
    }
    assert_eq!(walk_key(&press(Key::ArrowUp, Modifiers::NONE)), None);
    let released = Event::Key { key: Key::Tab, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE };
    assert_eq!(walk_key(&released), None);
}

#[test]
fn a_button_going_down_is_a_press_and_a_release_is_not() {
    let button = |pressed| Event::PointerButton { pos: pos2(1.0, 2.0), button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE };
    assert!(is_press(&button(true)));
    assert!(!is_press(&button(false)));
    assert!(!is_press(&Event::PointerMoved(pos2(1.0, 2.0))));
    assert!(!is_press(&press(Key::Tab, Modifiers::NONE)));
}

/// Two points out along both sides of an upright box, the first point again at the end.
#[test]
fn the_outline_runs_two_points_outside_an_upright_box() {
    let corners = [pos2(10.0, 30.0), pos2(30.0, 30.0), pos2(30.0, 20.0), pos2(10.0, 20.0)];
    let around = outline(corners, 2.0);
    let expected = [pos2(8.0, 32.0), pos2(32.0, 32.0), pos2(32.0, 18.0), pos2(8.0, 18.0), pos2(8.0, 32.0)];
    for (got, want) in around.iter().zip(expected) {
        assert!((*got - want).length() < 1e-4, "{around:?}");
    }
}

/// A turned box keeps its sides: each of its corners goes two points out along both of its own sides.
#[test]
fn the_outline_turns_with_a_turned_box() {
    let turn = |p: Pos2| {
        let (sin, cos) = 0.5_f32.sin_cos();
        pos2(p.x * cos - p.y * sin, p.x * sin + p.y * cos)
    };
    let upright = [pos2(0.0, 0.0), pos2(20.0, 0.0), pos2(20.0, 10.0), pos2(0.0, 10.0)];
    let wide = [pos2(-2.0, -2.0), pos2(22.0, -2.0), pos2(22.0, 12.0), pos2(-2.0, 12.0)];
    let around = outline(upright.map(turn), 2.0);
    for (got, want) in around.iter().zip(wide.map(turn)) {
        assert!((*got - want).length() < 1e-4, "{around:?}");
    }
}

#[test]
fn a_box_with_no_height_or_no_size_still_has_an_outline() {
    let flat = outline([pos2(0.0, 5.0), pos2(10.0, 5.0), pos2(10.0, 5.0), pos2(0.0, 5.0)], 2.0);
    let ys: Vec<f32> = flat.iter().map(|p| p.y).collect();
    assert!(ys.iter().all(|y| (y - 3.0).abs() < 1e-4 || (y - 7.0).abs() < 1e-4), "{flat:?}");
    assert!(flat.iter().map(|p| p.x).fold(f32::MIN, f32::max) > 11.9, "{flat:?}");
    let tall = outline([pos2(5.0, 0.0), pos2(5.0, 0.0), pos2(5.0, 10.0), pos2(5.0, 10.0)], 2.0);
    let xs: Vec<f32> = tall.iter().map(|p| p.x).collect();
    assert!(xs.iter().all(|x| (x - 3.0).abs() < 1e-4 || (x - 7.0).abs() < 1e-4), "{tall:?}");
    let point = outline([pos2(5.0, 5.0); 4], 2.0);
    assert!(point.iter().all(|p| p.x.is_finite() && p.y.is_finite() && (p.x - 5.0).abs() > 1.9), "{point:?}");
}

#[test]
fn a_shape_in_the_room_does_not_move_the_view_and_one_outside_moves_it_no_further_than_needed() {
    let room = Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 80.0));
    let at = |x: f32, y: f32| Rect::from_min_size(pos2(x, y), vec2(10.0, 10.0));
    assert_eq!(pan_into(at(20.0, 20.0), room), Vec2::ZERO);
    assert_eq!(pan_into(at(0.0, 70.0), room), Vec2::ZERO);
    assert_eq!(pan_into(at(-30.0, 20.0), room), vec2(30.0, 0.0));
    assert_eq!(pan_into(at(130.0, 20.0), room), vec2(-40.0, 0.0));
    assert_eq!(pan_into(at(20.0, -5.0), room), vec2(0.0, 5.0));
    assert_eq!(pan_into(at(20.0, 200.0), room), vec2(0.0, -130.0));
}

/// A span longer than the room comes to cover it, by the least move; one that covers it already stays.
#[test]
fn a_shape_longer_than_the_room_comes_to_cover_it() {
    assert_eq!(shift(-50.0, 200.0, 0.0, 100.0), 0.0);
    assert_eq!(shift(30.0, 200.0, 0.0, 100.0), -30.0);
    assert_eq!(shift(-300.0, 60.0, 0.0, 100.0), 40.0);
}
