use egui::{Key, Rect, pos2, vec2};

use crate::canvas::view::View;

use super::*;

/// A Letter page's whole in the default window.
const HALF: f64 = 0.5;

fn track() -> Rect {
    Rect::from_min_size(pos2(10.0, 20.0), vec2(3.0, 180.0))
}

/// The stops of a page whose whole page is `whole`, from the top to the bottom, as percentages rounded to two places.
fn percents(whole: f64) -> Vec<f64> {
    let last = BOTTOM;
    (0..=last).map(|at| (zoom_at(at, whole) * 10000.0).round() / 100.0).collect()
}

/// The positions a key press after key press reaches from `from`, as the zooms it shows in percent.
fn pressing(key: Key, times: usize, from: usize, whole: f64) -> (usize, Vec<u32>) {
    let mut at = from;
    let mut seen = Vec::new();
    for _ in 0..times {
        let to = moved(at, key);
        if to != at {
            let zoom = zoom_at(to, whole);
            seen.push((zoom * 100.0).round() as u32);
        }
        at = to;
    }
    (at, seen)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

#[test]
fn a_page_of_eleven_by_seventeen_inches_has_its_ten_stops() {
    assert_eq!(percents(0.4062), [1000.0, 800.0, 600.0, 400.0, 200.0, 150.0, 100.0, 75.0, 50.0, 40.62]);
}

#[test]
fn an_a0_page_has_the_next_nine_stops_above_its_whole_page() {
    assert_eq!(percents(0.1458), [800.0, 600.0, 400.0, 200.0, 150.0, 100.0, 75.0, 50.0, 25.0, 14.58]);
}

#[test]
fn a_letter_page_has_its_whole_page_at_50_percent_and_nine_stops_above_it() {
    assert_eq!(percents(HALF), [1200.0, 1000.0, 800.0, 600.0, 400.0, 200.0, 150.0, 100.0, 75.0, 50.0]);
}

/// The whole of a page of 1 by 1 inch at 683 percent, one Up at 800 and the top at 2,400; a whole at 180 percent; and the tops of pages between.
#[test]
fn the_list_goes_on_by_200_percent_above_400_so_that_every_page_has_ten_stops() {
    assert_eq!(percents(6.83), [2400.0, 2200.0, 2000.0, 1800.0, 1600.0, 1400.0, 1200.0, 1000.0, 800.0, 683.0]);
    assert_eq!(percents(1.8), [1800.0, 1600.0, 1400.0, 1200.0, 1000.0, 800.0, 600.0, 400.0, 200.0, 180.0]);
    for (whole, top) in [(0.75, 14.0), (1.0, 16.0), (4.0, 22.0), (12.0, 30.0), (52.08, 70.0)] {
        assert_eq!(zoom_at(0, whole), top, "the top of a page whose whole shows at {whole}");
    }
    assert_eq!(pressing(Key::ArrowUp, 1, BOTTOM, 6.83).1, [800]);
    assert_eq!(zoom_at(0, MAX_TOP), MAX_TOP, "a step past the largest zoom there is");
}

#[test]
fn a_page_of_200_inches_has_10_percent_as_its_next_step_above_the_whole_page() {
    let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0));
    let whole = View::fit_page(area, (200.0, 200.0)).zoom;
    assert!((whole - 2.4 / 96.0).abs() < 1e-9, "{whole}");
    assert_eq!(percents(whole), [600.0, 400.0, 200.0, 150.0, 100.0, 75.0, 50.0, 25.0, 10.0, 2.5]);
}

#[test]
fn a_whole_page_below_10_percent_has_10_percent_as_its_next_step_before_25() {
    let whole = 0.05;
    assert_eq!(percents(whole), [600.0, 400.0, 200.0, 150.0, 100.0, 75.0, 50.0, 25.0, 10.0, 5.0]);
    let (_, up) = pressing(Key::ArrowUp, 2, BOTTOM, whole);
    assert_eq!(up, [10, 25], "10 percent is the next step, before 25");
    assert_eq!(pressing(Key::ArrowUp, 1, BOTTOM, 0.10).1, [25], "at 10 percent the next step is 25");
}

#[test]
fn stops_fall_from_the_top_to_the_bottom_for_every_whole_page_from_one_to_four_hundred_percent() {
    for percent in 1..=400 {
        let whole = f64::from(percent) / 100.0;
        let last = BOTTOM;
        let stops: Vec<f64> = (0..=last).map(|at| zoom_at(at, whole)).collect();
        assert_eq!(stops.len(), 10, "{percent}%: {stops:?}");
        assert!(stops.windows(2).all(|pair| pair[0] > pair[1]), "{percent}%: {stops:?}");
        assert_eq!(stops.last().copied(), Some(whole), "{percent}%: {stops:?}");
        assert!(stops.first().copied().unwrap_or(0.0) <= MAX_TOP);
    }
}

#[test]
fn up_from_the_whole_page_walks_the_letter_page_stops_and_down_walks_them_back() {
    let (top, up) = pressing(Key::ArrowUp, 10, BOTTOM, HALF);
    assert_eq!(up, [75, 100, 150, 200, 400, 600, 800, 1000, 1200], "a tenth Up moves nothing");
    assert_eq!(top, 0);
    let (whole, down) = pressing(Key::ArrowDown, 10, top, HALF);
    assert_eq!(down, [1000, 800, 600, 400, 200, 150, 100, 75, 50], "a tenth Down moves nothing");
    assert_eq!(whole, BOTTOM);
    assert_eq!(pressing(Key::ArrowRight, 2, BOTTOM, HALF).1, [75, 100], "Right is Up");
    assert_eq!(pressing(Key::ArrowLeft, 1, 7, HALF).1, [75], "Left is Down");
}

/// Home goes to the top from every position, the whole page among them, and to the zoom that nine presses of Up come to.
#[test]
fn home_goes_to_the_top_from_every_position() {
    for (whole, top) in [(0.625, 12.0), (HALF, 12.0), (6.83, 24.0)] {
        for from in 1..=BOTTOM {
            assert_eq!(pressing(Key::Home, 1, from, whole), (0, vec![(top * 100.0) as u32]), "Home from {from} on a whole page of {whole}");
        }
        assert_eq!(pressing(Key::ArrowUp, 9, BOTTOM, whole).1.last().copied(), Some((top * 100.0) as u32));
    }
    assert_eq!(moved(0, Key::End), BOTTOM);
    assert_eq!(zoom_at(BOTTOM, HALF), HALF);
}

#[test]
fn a_page_whose_whole_shows_at_150_percent_goes_up_to_1800() {
    let whole = 1.5;
    assert_eq!((zoom_at(BOTTOM, whole), zoom_at(8, whole), zoom_at(0, whole)), (whole, 2.0, 18.0));
    assert_eq!(position(1.5, whole, None), 9);
    assert_eq!(position(1.0, whole, None), 9, "1 in is nearer the whole page at 1.5 in than 2 in by ratio");
    assert_eq!(position(1.8, whole, None), 8, "1.8 in is nearer 2 in than the whole page");
    assert_eq!(position(2.0, whole, None), 8);
}

#[test]
fn the_thumb_stands_at_the_position_the_slider_set_while_the_zoom_is_the_one_it_left() {
    // 400% is position 4; the position the slider set stands while the zoom is the one it left, else the nearest stop.
    assert_eq!(position(4.0, HALF, None), 4);
    assert_eq!(position(4.0, HALF, Some((0, 4.0))), 0);
    assert_eq!(position(4.0, HALF, Some((0, 10.0))), 4, "another zoom came since: the nearest stop");
    // The whole page wins a tie by ratio, and the nearer of two stops otherwise.
    let tie = (75.0_f64 * 50.0).sqrt() / 100.0;
    assert_eq!(position(tie, HALF, None), BOTTOM);
    assert_eq!(position(0.66, HALF, None), 8, "66% is nearer 75% than 50% by ratio");
    assert_eq!(position(0.4, HALF, None), BOTTOM, "40% is nearer 50% than 75%");
}

#[test]
fn positions_marks_and_keys_go_by_the_ten_places() {
    let track = track();
    assert_eq!(pressed(track.top(), track), 0);
    assert_eq!(pressed(track.bottom(), track), BOTTOM);
    assert_eq!(pressed(height_of(3, track), track), 3);
    assert!(near(f64::from(height_of(0, track)), f64::from(track.top())));
    assert!(near(f64::from(height_of(BOTTOM, track)), f64::from(track.bottom())));
    assert!(near(f64::from(height_of(BOTTOM + 3, track)), f64::from(track.bottom())));
    assert_eq!(moved(0, Key::ArrowUp), 0);
    assert_eq!(moved(BOTTOM, Key::ArrowDown), BOTTOM);
    assert_eq!(moved(BOTTOM, Key::ArrowUp), BOTTOM - 1);
    assert_eq!(position(2.0, 1.5, Some((BOTTOM + 3, 2.0))), BOTTOM, "a set position beyond the stops stays at the bottom");
}

/// Every zoom of the window's range stands at one of the page's positions, and a press on the thumb, which is at that position, moves nothing.
#[test]
fn every_zoom_of_the_range_stands_at_one_of_the_positions_and_a_press_on_the_thumb_moves_nothing() {
    for whole in [0.05, 0.5, 0.73, 1.5, 6.0] {
        let mut zoom = MIN_ZOOM;
        while zoom <= MAX_TOP {
            let at = position(zoom, whole, None);
            assert!(at <= BOTTOM, "{zoom} at {at}");
            assert_eq!(pressed(height_of(at, track()), track()), at, "{zoom} with whole {whole}");
            zoom *= 1.03;
        }
    }
    assert!(position(f64::NAN, HALF, None) <= BOTTOM);
}

#[test]
fn a_press_beside_the_thumb_goes_to_the_nearest_position_and_past_the_ends_to_the_ends() {
    assert_eq!(pressed(track().top() - 50.0, track()), 0);
    assert_eq!(pressed(track().bottom() + 50.0, track()), BOTTOM);
    assert_eq!(pressed(height_of(3, track()) + 8.0, track()), 3, "nearer 3 than 4: the step is 20 points");
    assert_eq!(pressed(height_of(3, track()) + 12.0, track()), 4);
}

/// Whole pages at every zoom beside which the list of the stops changes, a hair to either side of it, at each step of the list and at the ends of the window's range, and at every
/// half percent to 1,300.
fn wholes() -> Vec<f64> {
    let beside = |at: f64| (-3..=3).map(move |by| f64::from_bits(at.to_bits().wrapping_add_signed(by)));
    let edges = (0..40).chain([200, 2_000]).map(step).flat_map(|step| [step, step / 1.01, step * 1.01]).flat_map(beside);
    edges.chain((2..=2_600).map(|halves| f64::from(halves) / 200.0)).chain([MIN_ZOOM, 0.0145, 100.0, MAX_TOP]).collect()
}

#[test]
fn a_page_of_any_whole_has_the_next_nine_larger_steps_and_each_is_a_zoom_of_the_window() {
    for whole in wholes() {
        let larger: Vec<f64> = (0..).map(step).filter(|step| *step > whole * 1.01).take(9).collect();
        let last = BOTTOM;
        for to in 0..=last + 2 {
            let zoom = zoom_at(to, whole);
            assert!((MIN_ZOOM..=MAX_TOP).contains(&zoom), "{whole}: {zoom} at {to}");
            let stop = if to < last { larger[last - 1 - to] } else { whole };
            assert_eq!(zoom, stop.clamp(MIN_ZOOM, MAX_TOP), "{whole}: at {to}");
        }
    }
}

#[test]
fn the_thumb_stands_at_the_stop_whose_zoom_the_window_shows() {
    for whole in wholes() {
        let last = BOTTOM;
        for at in 0..=last {
            let zoom = zoom_at(at, whole);
            // Steps above the largest zoom there is all show that one, and the thumb stays where it was put.
            assert!(zoom >= MAX_TOP || position(zoom, whole, None) == at, "{whole}: {zoom}");
            assert_eq!(position(zoom, whole, Some((at, zoom))), at, "{whole}: {zoom}");
        }
        for zoom in [MIN_ZOOM, 0.03, 0.7, 3.0, 40.0, MAX_TOP, f64::NAN, f64::INFINITY, 0.0, -1.0] {
            assert!(position(zoom, whole, None) <= last, "{whole}: {zoom}");
        }
    }
}

/// On a track of every quarter of a point from 1 to 600 points high.
#[test]
fn a_press_at_the_height_of_a_stop_is_that_stop_on_a_track_of_every_height() {
    for quarters in 4..=2_400_u16 {
        for top in [-250.25_f32, 0.0, 33.3, 1_800.7] {
            let track = Rect::from_min_size(pos2(0.0, top), vec2(3.0, f32::from(quarters) / 4.0));
            for at in 0..=BOTTOM {
                let y = height_of(at, track);
                assert!((track.top() - 0.001..=track.bottom() + 0.001).contains(&y), "{track:?}: {at} at {y}");
                assert_eq!(pressed(y, track), at, "{track:?}: {y}");
            }
        }
    }
}

/// One press of Up, on a page of any size: larger, by one step.
#[test]
fn a_press_of_up_from_the_whole_page_shows_the_next_larger_step() {
    for whole in wholes().into_iter().filter(|whole| *whole < 4_900.0) {
        let zoom = zoom_at(moved(BOTTOM, Key::ArrowUp), whole);
        let next = (0..).map(step).find(|step| *step > whole * 1.01);
        assert_eq!(Some(zoom), next, "Up from a whole page of {whole}");
    }
}
