use egui::{Key, Rect, pos2, vec2};

use super::*;

/// A Letter page's whole in the default window.
const HALF: f64 = 0.5;

fn track() -> Rect {
    Rect::from_min_size(pos2(10.0, 20.0), vec2(3.0, 180.0))
}

/// The positions a key press after key press reaches from `from`, as zooms in percent.
fn pressing(key: Key, times: usize, from: usize, whole: f64) -> (usize, Vec<u32>) {
    let mut at = from;
    let mut seen = Vec::new();
    for _ in 0..times {
        let to = moved(at, key);
        if to != at {
            seen.push((zoom_at(to, at, whole) * 100.0).round() as u32);
        }
        at = to;
    }
    (at, seen)
}

#[test]
fn up_from_the_whole_page_walks_the_zooms_read_and_down_walks_them_back() {
    let (top, up) = pressing(Key::ArrowUp, 10, WHOLE, HALF);
    assert_eq!(up, [73, 100, 147, 200, 400, 587, 800, 1013, 1173], "a tenth Up moves nothing");
    assert_eq!(top, 0);
    let (bottom, down) = pressing(Key::ArrowDown, 10, top, HALF);
    assert_eq!(down, [1013, 800, 587, 400, 200, 147, 100, 73, 50], "a tenth Down moves nothing");
    assert_eq!(bottom, WHOLE);
    assert_eq!(pressing(Key::ArrowRight, 2, WHOLE, HALF).1, [73, 100], "Right is Up");
    assert_eq!(pressing(Key::ArrowLeft, 1, 7, HALF).1, [73], "Left is Down");
}

#[test]
fn home_from_the_whole_page_gives_400_and_from_any_other_position_1173() {
    assert_eq!(moved(WHOLE, Key::Home), 0);
    assert_eq!(zoom_at(0, WHOLE, HALF), 4.0);
    for from in 1..WHOLE {
        assert_eq!(zoom_at(0, from, HALF), 11.73, "from {from}");
    }
    assert_eq!(moved(0, Key::End), WHOLE);
    assert_eq!(zoom_at(WHOLE, 0, HALF), HALF);
}

#[test]
fn a_page_whose_whole_is_over_73_percent_keeps_the_positions_and_the_bottom_is_the_whole() {
    let whole = 1.5;
    assert_eq!(zoom_at(WHOLE, 0, whole), 1.5);
    assert_eq!(zoom_at(8, WHOLE, whole), 0.73);
    assert_eq!(position(1.5, whole, None), WHOLE);
    assert_eq!(position(1.0, whole, None), 7);
}

#[test]
fn the_thumb_stands_at_the_position_the_slider_set_while_the_zoom_is_the_one_it_left() {
    // 400% is position 4, and the top too when it was reached from the whole page.
    assert_eq!(position(4.0, HALF, None), 4);
    assert_eq!(position(4.0, HALF, Some((0, 4.0))), 0);
    assert_eq!(position(4.0, HALF, Some((0, 11.73))), 4, "another zoom came since: the nearest stop");
}

/// Every zoom of the window's range stands at one of the ten positions, and a press on the thumb, which is at that position, moves nothing.
#[test]
fn every_zoom_of_the_range_stands_at_one_of_ten_positions_and_a_press_on_the_thumb_moves_nothing() {
    for whole in [0.05, 0.5, 0.73, 1.5, 6.0] {
        let mut zoom = MIN_ZOOM;
        while zoom <= MAX_TOP {
            let at = position(zoom, whole, None);
            assert!(at <= WHOLE, "{zoom} at {at}");
            assert_eq!(pressed(height_of(at, track()), track()), at, "{zoom} with whole {whole}");
            zoom *= 1.03;
        }
    }
    // A number that is none does not leave the range.
    assert!(position(f64::NAN, HALF, None) <= WHOLE);
}

#[test]
fn a_press_beside_the_thumb_goes_to_the_nearest_position_and_past_the_ends_to_the_ends() {
    assert_eq!(pressed(track().top() - 50.0, track()), 0);
    assert_eq!(pressed(track().bottom() + 50.0, track()), WHOLE);
    assert_eq!(pressed(height_of(3, track()) + 8.0, track()), 3, "nearer 3 than 4: the step is 20 points");
    assert_eq!(pressed(height_of(3, track()) + 12.0, track()), 4);
}
