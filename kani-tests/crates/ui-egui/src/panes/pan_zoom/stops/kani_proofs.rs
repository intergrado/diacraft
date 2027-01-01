//! Kani harnesses of the slider of Pan & Zoom: the ten places, and the list of steps that they are taken from. Unit tests hold [`nearest`], which asks for a logarithm.

use egui::pos2;

use super::*;

/// A press at the height of any stop, on a track of `$height` points at any place of the grid: that stop.
macro_rules! a_press_at_a_stop_is_that_stop {
    ($harness:ident, $height:expr) => {
        #[kani::proof]
        fn $harness() {
            let (at, top) = (usize::from(kani::any::<u8>()), f32::from(kani::any::<i16>()) / 16.0);
            kani::assume(at <= BOTTOM);
            let track = Rect::from_min_max(pos2(0.0, top), pos2(3.0, top + $height));
            assert!(pressed(height_of(at, track), track) == at);
            kani::cover!(at == BOTTOM, "the whole page");
            kani::cover!(at == 0, "the top");
        }
    };
}

/// [`nearest`] as any position there is.
fn any_nearest(_zoom: f64, _whole: f64) -> usize {
    let at = usize::from(kani::any::<u8>());
    kani::assume(at <= BOTTOM);
    at
}

/// A zoom of the window's range.
fn any_zoom() -> f64 {
    let zoom: f64 = kani::any();
    kani::assume((zoom >= MIN_ZOOM) & (zoom <= MAX_TOP));
    zoom
}

/// [`step`]: each step of the list is larger than the one before it, as far as any page goes.
#[kani::proof]
fn the_steps_of_the_list_grow() {
    let at = usize::from(kani::any::<u16>());
    assert!((step(at) > 0.0) & (step(at + 1) > step(at)));
    assert!((at < 7) | (step(at + 1) - step(at) == 2.0));
    kani::cover!(step(at) == 4.0, "400 percent");
    kani::cover!(step(at) > MAX_TOP, "past the largest zoom");
}

/// [`first_above`] for **any** limit up to twice the largest zoom, below 0 too: a step above it, and the smallest one that is.
#[kani::proof]
#[kani::unwind(9)]
fn the_first_step_above_a_limit_is_the_smallest_above_it() {
    let cutoff: f64 = kani::any();
    kani::assume((cutoff >= -1.0) & (cutoff < 2.0 * MAX_TOP));
    let first = first_above(cutoff);
    assert!(step(first) > cutoff);
    assert!((first == 0) | (step(first.saturating_sub(1)) <= cutoff));
    kani::cover!(first == 0, "the smallest step there is");
    kani::cover!(step(first) == 4.0, "400 percent");
    kani::cover!(step(first) > 100.0, "a step far up the list");
}

/// [`pressed`] at **any** height, no number too, of any track within a million points: a position from the top to the whole page.
#[kani::proof]
fn a_press_anywhere_gives_a_position() {
    let (y, top, end): (f32, f32, f32) = (kani::any(), kani::any(), kani::any());
    kani::assume((top.abs() <= 1.0e6) & (end.abs() <= 1.0e6) & !y.is_infinite());
    let at = pressed(y, Rect::from_min_max(pos2(0.0, top), pos2(3.0, end)));
    assert!(at <= BOTTOM);
    assert!(!(y <= top) | (at == 0));
    kani::cover!(at == BOTTOM, "the whole page");
    kani::cover!(y.is_nan(), "no number");
}

/// [`height_of`] for any position, past the last too, on a track of the grid: on the track, the top at its upper end and the whole page at its lower.
#[kani::proof]
fn a_thumb_stands_on_its_track() {
    let (at, top, height) = (usize::from(kani::any::<u8>()), f32::from(kani::any::<i16>()) / 16.0, f32::from(kani::any::<u16>()) / 16.0);
    let track = Rect::from_min_max(pos2(0.0, top), pos2(3.0, top + height));
    let y = height_of(at, track);
    assert!((y >= track.top()) & (y <= track.bottom()));
    assert!((at < BOTTOM) | (y == track.bottom()));
    assert!((at > 0) | (y == track.top()));
    kani::cover!((at > 0) & (at < BOTTOM) & (y > track.top()) & (y < track.bottom()), "a stop between the ends");
    kani::cover!(at > BOTTOM, "a position past the last");
}

/// [`moved`] by each key from any position: a position from the top to the whole page, one farther or at an end.
#[kani::proof]
fn a_key_moves_to_a_position() {
    let from: usize = kani::any();
    let held = from.min(BOTTOM);
    for (up, down) in [(Key::ArrowUp, Key::ArrowDown), (Key::ArrowRight, Key::ArrowLeft)] {
        assert!(moved(from, up) == if held == 0 { 0 } else { held - 1 });
        assert!(moved(from, down) == if held == BOTTOM { BOTTOM } else { held + 1 });
    }
    assert!((moved(from, Key::Home) == 0) & (moved(from, Key::End) == BOTTOM) & (moved(from, Key::Tab) == held));
    kani::cover!((held > 0) & (held < BOTTOM), "a stop between the ends");
}

/// [`position`] for any position the slider was set to, past the last too: one of the ten, and the one it was set to while the zoom is the one that the slider left.
#[kani::proof]
#[kani::stub(nearest, any_nearest)]
fn a_thumb_stays_where_the_slider_set_it() {
    let (at, zoom) = (kani::any::<usize>(), any_zoom());
    assert!(position(zoom, 1.0, Some((at, 0.5))) <= BOTTOM);
    assert!(position(zoom, 1.0, Some((at, zoom))) == at.min(BOTTOM));
    kani::cover!(at > BOTTOM, "a position past the last");
}

/// [`zoom_at`] for any position and **any** whole page: a zoom that the window takes, never smaller than the whole page's, and the whole page's at the last position and past it.
#[kani::proof]
#[kani::unwind(12)]
fn a_position_shows_a_zoom_of_the_windows_range() {
    let (to, whole) = (usize::from(kani::any::<u8>()), any_zoom());
    let zoom = zoom_at(to, whole);
    assert!((zoom >= MIN_ZOOM) & (zoom <= MAX_TOP) & (zoom >= whole));
    assert!((to < BOTTOM) | (zoom == whole));
    kani::cover!((to == 0) & (zoom > 30.0), "the top of a small page");
    kani::cover!(to > BOTTOM, "a position that is none");
}

a_press_at_a_stop_is_that_stop!(a_press_at_a_stop_of_the_lowest_track_is_that_stop, 132.0);
a_press_at_a_stop_is_that_stop!(a_press_at_a_stop_of_a_higher_track_is_that_stop, 180.5);
