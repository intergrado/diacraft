use super::*;

/// Letter, 8.5 by 11 inches.
const LETTER: (f64, f64) = (8.5, 11.0);

impl View {
    /// Device pixels to one paper inch at this zoom on a display of `ppp` device pixels to a point (egui's `pixels_per_point`): [`View::scale`]
    /// times `ppp`, so 96 at 100% zoom at 100% display scaling and 120 at 125%. The one mapping from the zoom to the
    /// screen's pixels: the grid's one-pixel lines and the page's picture use it.
    fn device_px_per_inch(&self, ppp: f32) -> f64 {
        self.scale() * f64::from(ppp)
    }
}

fn area() -> Rect {
    Rect::from_min_size(pos2(100.0, 50.0), egui::vec2(800.0, 600.0))
}

#[test]
fn zoom_keeps_the_point_under_the_pointer() {
    let mut v = View::fit_page(area(), (11.0, 8.5));
    let anchor = pos2(300.0, 200.0);
    let before = v.to_page(area(), anchor);
    v.zoom_about(area(), anchor, v.zoom * 1.7);
    let after = v.to_page(area(), anchor);
    assert!((before.0 - after.0).abs() < 1e-6 && (before.1 - after.1).abs() < 1e-6, "{before:?} {after:?}");
    assert_eq!(v.fit, Fit::None, "a hand zoom ends Fit");
}

#[test]
fn zoom_is_clamped_and_hostile_numbers_change_nothing() {
    let mut v = View::default();
    v.zoom_about(area(), pos2(0.0, 0.0), 1e9);
    assert_eq!(v.zoom, TOP_FLOOR);
    v.zoom_about(area(), pos2(0.0, 0.0), 1e-9);
    assert_eq!(v.zoom, MIN_ZOOM);
    let kept = v;
    v.zoom_about(area(), pos2(0.0, 0.0), f64::NAN);
    v.zoom_about(area(), pos2(f32::NAN, 0.0), 2.0);
    v.pan_by(Vec2::new(f32::INFINITY, 0.0));
    assert_eq!(v, kept);
}

#[test]
fn fit_centres_the_page_and_leaves_a_margin() {
    let v = View::fit_page(area(), (11.0, 8.5));
    let page = v.page_rect(area(), (11.0, 8.5));
    assert!((page.center().x - area().center().x).abs() < 0.5 && (page.center().y - area().center().y).abs() < 0.5);
    assert!(area().contains_rect(page), "{page:?} in {:?}", area());
    assert_eq!(v.fit, Fit::Page);
}

/// A zoom given in percent, to compare with one of the specification's numbers.
fn pct(zoom: f64) -> f64 {
    (zoom * 100.0 * 100.0).round() / 100.0
}

#[test]
fn the_top_is_the_larger_of_1000_percent_and_the_page_at_32717_device_pixels() {
    // Letter at 125% and 100% display scaling, the 200 inch page at both, and the three inferred pages.
    assert_eq!(pct(top_zoom(LETTER, 1.25)), 2478.56);
    assert!((top_zoom(LETTER, 1.0) * 100.0 - 3098.2).abs() < 0.01, "{}", top_zoom(LETTER, 1.0));
    assert_eq!(top_zoom((200.0, 200.0), 1.25), TOP_FLOOR);
    assert_eq!(top_zoom((200.0, 200.0), 1.0), TOP_FLOOR);
    assert!((top_zoom((22.0, 11.0), 1.25) * 100.0 - 1239.28).abs() < 0.01);
    assert_eq!(top_zoom((40.0, 40.0), 1.0), TOP_FLOOR);
    assert!((top_zoom((4.0, 3.0), 1.0) * 100.0 - 8520.05).abs() < 0.01);
    // The engine's smallest page stays under the bound, and numbers that are none give the floor.
    assert!(top_zoom((0.1, 0.1), 1.0) < MAX_TOP);
    // A side that is no number or not above 0 gives the floor even beside a good one (a NaN would otherwise be passed over by `max`), and so does a display
    // scale that is none.
    let bad = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.0, -11.0];
    for v in bad {
        for size in [(v, 1.0), (1.0, v), (v, 11.0), (8.5, v), (v, v)] {
            assert_eq!(top_zoom(size, 1.0), TOP_FLOOR, "{size:?}");
            assert_eq!(top_zoom(size, 1.25), TOP_FLOOR, "{size:?} at 1.25");
        }
    }
    for ppp in [0.0, -1.25, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(top_zoom(LETTER, ppp), TOP_FLOOR, "{ppp}");
    }
    // Ordinary pages keep the measured top.
    assert_eq!(pct(top_zoom((11.0, 8.5), 1.25)), 2478.56, "Letter landscape");
}

#[test]
fn a_zoom_is_held_to_1_percent_and_the_views_top() {
    let mut v = View::default();
    v.set_top(LETTER, 1.25);
    v.zoom_about(area(), area().center(), 8.0);
    assert_eq!(v.zoom, 8.0, "past the old 400%");
    v.zoom_about(area(), area().center(), 100.0);
    assert_eq!(pct(v.zoom), 2478.56);
    v.zoom_about(area(), area().center(), 0.001);
    assert_eq!(v.zoom, MIN_ZOOM);
    // A page that grows brings the zoom down to its top; a fitted view stays fitted.
    v.zoom = 20.0;
    v.fit = Fit::Page;
    v.set_top((200.0, 200.0), 1.25);
    assert_eq!((v.zoom, v.fit), (TOP_FLOOR, Fit::Page));
    v.top = f64::NAN;
    v.zoom_about(area(), area().center(), 50.0);
    assert_eq!(v.zoom, TOP_FLOOR, "a top that is no number is the floor");
}

#[test]
fn a_page_point_and_its_screen_point_map_back_across_the_range() {
    for zoom in [MIN_ZOOM, 1.0, 8.0, 24.7856, 30.0] {
        let mut v = View::fit_page(area(), (11.0, 8.5));
        v.set_top(LETTER, 1.0);
        v.zoom_about(area(), pos2(321.0, 222.0), zoom);
        for p in [(0.0, 0.0), (11.0, 8.5), (5.25, 3.125)] {
            let back = v.to_page(area(), v.to_screen(area(), p));
            assert!((back.0 - p.0).abs() < 1e-3 && (back.1 - p.1).abs() < 1e-3, "{p:?} at {zoom}: {back:?}");
        }
        let page = v.page_rect(area(), (11.0, 8.5));
        assert!((f64::from(page.width()) - 11.0 * v.scale()).abs() < 0.5, "{page:?} at {zoom}");
    }
}

#[test]
fn device_pixels_to_an_inch_are_the_points_times_the_display_scale() {
    let mut v = View::default();
    assert_eq!(v.device_px_per_inch(1.0), 96.0);
    assert_eq!(v.device_px_per_inch(1.25), 120.0);
    v.zoom = 8.0;
    assert_eq!((v.device_px_per_inch(1.0), v.device_px_per_inch(1.25)), (768.0, 960.0));
}

/// Steps from `from` with `step` until the zoom stops moving, in percent.
fn walk(from: f64, step: impl Fn(f64) -> f64) -> Vec<f64> {
    let mut out = Vec::new();
    let mut z = from;
    for _ in 0..64 {
        let next = step(z);
        if next == z {
            break;
        }
        out.push(pct(next));
        z = next;
    }
    out
}

#[test]
fn the_wheel_and_the_magnifier_step_through_the_presets_to_the_pages_top() {
    // Rounded as the specification writes 133⅓ and 166⅔.
    let (t125, t100) = (top_zoom(LETTER, 1.25), top_zoom(LETTER, 1.0));
    let up = |top: f64| walk(1.0, |z| preset_step(z, true, top)).into_iter().map(f64::floor).collect::<Vec<_>>();
    let common = [133.0, 166.0, 200.0, 300.0, 400.0, 600.0, 800.0, 1000.0, 1250.0, 1500.0, 1750.0, 2000.0];
    assert_eq!(up(t125), [&common[..], &[2478.0]].concat(), "at 125% the last step lands on the top, 2478.56");
    assert_eq!(walk(1.0, |z| preset_step(z, true, t125)).last(), Some(&2478.56));
    assert_eq!(up(t100), [&common[..], &[2500.0, 3000.0]].concat(), "at 100% the list ends at 3000, below the top");
    let down = walk(1.0, |z| preset_step(z, false, t125)).into_iter().map(f64::round).collect::<Vec<_>>();
    assert_eq!(down, [75.0, 67.0, 50.0, 25.0, 10.0, 7.0, 5.0, 3.0, 1.0]);
    assert_eq!(pct(preset_step(1.17, true, t125)), 133.33);
    assert_eq!(preset_step(1.17, false, t125), 1.0);
    // The 200 inch page stops at 1000%.
    assert_eq!(walk(8.0, |z| preset_step(z, true, TOP_FLOOR)), [1000.0]);
    assert!(preset_step(f64::NAN, true, t125).is_nan());
    assert_eq!(preset_step(1.0 + 1e-12, true, t125), 4.0 / 3.0, "a hair off a preset is the preset");
    assert!(PRESETS.windows(2).all(|w| w[0] < w[1]));
}

#[test]
fn the_zoom_keys_take_the_next_preset_a_quarter_away() {
    let (t125, t100) = (top_zoom(LETTER, 1.25), top_zoom(LETTER, 1.0));
    let up = |top: f64| walk(1.0, |z| key_step(z, true, top)).into_iter().map(f64::floor).collect::<Vec<_>>();
    let common = [133.0, 166.0, 300.0, 400.0, 600.0, 800.0, 1000.0, 1250.0, 1750.0];
    assert_eq!(up(t125), [&common[..], &[2478.0]].concat());
    assert_eq!(up(t100), [&common[..], &[2500.0]].concat(), "2500 is the last: the next would need 3125");
    let down = walk(1.0, |z| key_step(z, false, t125)).into_iter().map(f64::round).collect::<Vec<_>>();
    assert_eq!(down, [75.0, 50.0, 25.0, 10.0, 7.0, 5.0, 3.0, 1.0]);
    assert_eq!(pct(key_step(1.17, true, t125)), 166.67);
    assert_eq!(key_step(1.17, false, t125), 0.75);
    assert_eq!(walk(8.0, |z| key_step(z, true, TOP_FLOOR)), [1000.0], "the 200 inch page");
}

#[test]
fn the_wheel_steps_once_a_notch_and_adds_up_smaller_turns() {
    use MouseWheelUnit::{Line, Page, Point};
    assert_eq!(wheel_steps([(Line, 1.0)], 0.0), (1, 0.0));
    assert_eq!(wheel_steps([(Line, -1.0), (Line, -1.0)], 0.0), (-2, 0.0), "two notches in a frame are two steps");
    assert_eq!(wheel_steps([(Line, 3.0)], 0.0), (1, 0.0), "one event of three lines is one notch");
    assert_eq!(wheel_steps([(Point, 120.0)], 0.0), (1, 0.0));
    assert_eq!(wheel_steps([(Page, -2.0)], 0.0), (-1, 0.0));
    let (steps, rest) = wheel_steps([(Point, 20.0), (Point, 20.0)], 0.0);
    assert_eq!(steps, 0);
    assert!((rest - 0.8).abs() < 1e-6);
    let (steps, rest) = wheel_steps([(Point, 20.0)], rest);
    assert_eq!(steps, 1);
    assert!((rest - 0.2).abs() < 1e-6, "{rest}");
    assert_eq!(wheel_steps([(Line, -0.25)], 0.75), (0, -0.25), "a turn the other way drops what was left");
    assert_eq!(wheel_steps([(Line, f32::NAN), (Line, f32::INFINITY), (Line, 0.0)], f32::NAN), (0, 0.0));
    assert_eq!(wheel_steps(std::iter::repeat_n((Line, 1.0), 1000), 0.0).0, 32, "a hostile stream is bounded");
}

/// A wheel that turns sideways by pages sends an event with no turn up or down in it: that is no notch.
#[test]
fn a_page_event_with_no_turn_up_or_down_is_no_notch() {
    assert_eq!(wheel_steps([(MouseWheelUnit::Page, 0.0)], 0.0), (0, 0.0));
    assert_eq!(wheel_steps([(MouseWheelUnit::Page, -0.0)], 0.5), (0, 0.5), "what was left of the turn before stays");
}

/// A turn in pages goes one step the way it turns.
#[test]
fn a_page_event_turns_one_step_each_way() {
    assert_eq!(wheel_steps([(MouseWheelUnit::Page, 1.0)], 0.0), (1, 0.0));
    assert_eq!(wheel_steps([(MouseWheelUnit::Page, -1.0)], 0.0), (-1, 0.0));
}

#[test]
fn the_slider_has_two_straight_halves_that_meet_at_100_percent() {
    // Positions of 2000 and the whole percentages they give.
    let seen = [
        (0, 10),
        (50, 15),
        (100, 19),
        (250, 33),
        (500, 55),
        (750, 78),
        (930, 94),
        (980, 98),
        (990, 99),
        (999, 100),
        (1000, 100),
        (1001, 100),
        (1010, 103),
        (1020, 106),
        (1070, 121),
        (1250, 175),
        (1500, 250),
        (1750, 325),
        (1900, 370),
        (1950, 385),
        (2000, 400),
    ];
    for (at, percent) in seen {
        assert_eq!(pct(slider_zoom(f64::from(at) / 2000.0)), f64::from(percent), "position {at}");
    }
    for z in [0.10, 0.55, 1.0, 2.5, 4.0] {
        assert!((slider_zoom(slider_place(z)) - z).abs() < 1e-12, "{z}");
    }
    assert_eq!((slider_place(0.01), slider_place(30.0), slider_place(f64::NAN)), (0.0, 1.0, 0.0), "past the ends, at an end");
    assert_eq!((slider_zoom(-3.0), slider_zoom(7.0), slider_zoom(f64::NAN)), (BAR_MIN, BAR_MAX, BAR_MIN));
}

#[test]
fn the_status_bar_buttons_step_by_points_to_the_inch() {
    let cases: [(f64, [f64; 10]); 4] = [
        (0.60, [71.0, 83.0, 96.0, 100.0, 113.0, 100.0, 88.0, 75.0, 63.0, 50.0]),
        (0.90, [100.0, 113.0, 125.0, 138.0, 158.0, 142.0, 125.0, 113.0, 100.0, 88.0]),
        (1.40, [158.0, 175.0, 200.0, 225.0, 250.0, 225.0, 200.0, 175.0, 150.0, 133.0]),
        (3.00, [333.0, 367.0, 400.0, 400.0, 400.0, 350.0, 317.0, 283.0, 250.0, 225.0]),
    ];
    for (from, want) in cases {
        let mut zoom = from;
        for (at, percent) in want.into_iter().enumerate() {
            let up = at < 5;
            zoom = button_step(zoom, up);
            assert_eq!((zoom * 100.0).round(), percent, "from {from} step {at} ({up}): {}% ({zoom} zoom)", zoom * 100.0);
        }
    }
}

/// The rule holds for every zoom, also below 13% and past 400%, and a press never goes the wrong way.
#[test]
fn the_status_bar_buttons_take_the_one_rule_at_every_zoom() {
    // The zoom the press begins at, the button, and the zoom it gives, in points to the inch.
    let cases = [
        (9.6, true, 20.0),
        (9.6, false, 9.6),
        (12.0, true, 24.0),
        (11.52, false, 9.6),
        (4.8, true, 16.0),
        (0.96, true, 12.0),
        (4.8, false, 4.8),
        (384.0, true, 384.0),
        (768.0, false, 384.0),
        (768.0, true, 768.0),
        (2880.0, false, 384.0),
    ];
    for (from, up, to) in cases {
        let got = button_step(from / 96.0, up) * 96.0;
        assert!((got - to).abs() < 1e-9, "{from} points, plus {up}: {got}, not {to}");
    }
    let mut zoom = 0.01;
    while zoom < 30.0 {
        assert!(button_step(zoom, true) >= zoom, "plus from {zoom} goes to {}", button_step(zoom, true));
        assert!(button_step(zoom, false) <= zoom, "minus from {zoom} goes to {}", button_step(zoom, false));
        zoom *= 1.01;
    }
    assert!(button_step(f64::NAN, true).is_nan());
}

#[test]
fn a_rectangle_is_zoomed_to_fill_the_area_about_its_middle() {
    let mut v = View::default();
    let r = Rect::from_min_size(pos2(300.0, 200.0), egui::vec2(200.0, 100.0));
    let middle = v.to_page(area(), r.center());
    assert!(v.zoom_to_rect(area(), r));
    assert_eq!(v.zoom, 4.0, "800 by 600 holds 200 by 100 four times across and six times up");
    let now = v.to_page(area(), area().center());
    assert!((now.0 - middle.0).abs() < 1e-9 && (now.1 - middle.1).abs() < 1e-9);
    assert_eq!(v.fit, Fit::None);
    let kept = v;
    assert!(!v.zoom_to_rect(area(), Rect::from_min_size(pos2(1.0, 1.0), egui::vec2(0.5, 30.0))), "a rectangle of no size");
    assert!(!v.zoom_to_rect(area(), Rect::from_min_size(pos2(f32::NAN, 1.0), egui::vec2(10.0, 10.0))));
    assert_eq!(v, kept);
    assert!(v.zoom_to_rect(area(), Rect::from_min_size(pos2(1.0, 1.0), egui::vec2(1.0, 1.0))));
    assert_eq!(v.zoom, TOP_FLOOR, "held to the view's top");
}

#[test]
fn fit_reaches_past_400_percent_on_a_small_page_and_below_10_on_a_large_one() {
    let v = View::fit_page(area(), (1.0, 1.0));
    assert!((v.zoom - 533.0 / 96.0).abs() < 1e-12, "{}", v.zoom);
    assert!(v.zoom > 4.0 && v.top >= v.zoom);
    let big = View::fit_page(area(), (200.0, 200.0));
    assert!((big.zoom - 2.4 / 96.0).abs() < 1e-12 && big.zoom < 0.10, "{}", big.zoom);
    assert!((View::fit_width(area(), (200.0, 200.0)).zoom - 3.6 / 96.0).abs() < 1e-12);
    assert_eq!(View::fit_page(area(), (1.0e9, 1.0e9)).zoom, MIN_ZOOM);
}

#[test]
fn a_fit_takes_whole_points_to_the_inch_with_the_new_margins() {
    let room = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1000.0, 800.0));
    let page = View::fit_page(room, LETTER);
    assert!((page.zoom * 96.0 - 67.0).abs() < 1e-9, "Letter in 1000 by 800: {} points to the inch", page.zoom * 96.0);
    assert!((page.center.0 - 4.25).abs() < 1e-9 && (page.center.1 - 5.5).abs() < 1e-9);
    let width = View::fit_width(room, LETTER);
    assert!((width.zoom * 96.0 - 111.0).abs() < 1e-9, "Page Width in 1000 by 800: {} points to the inch", width.zoom * 96.0);
    let big = View::fit_page(room, (200.0, 200.0));
    assert!((big.zoom * 96.0 - 3.6).abs() < 1e-9, "200 inch page: {} points to the inch", big.zoom * 96.0);
    let wide = View::fit_width(room, (200.0, 200.0));
    assert!((wide.zoom * 96.0 - 4.8).abs() < 1e-9, "200 inch wide page: {} points to the inch", wide.zoom * 96.0);
}

#[test]
fn the_measured_letter_fits_take_76_and_60_points_to_the_inch() {
    let room = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1600.0, 900.0));
    let page = View::fit_page(room, LETTER);
    assert!((page.zoom * 96.0 - 76.0).abs() < 1e-9, "Letter upright in 1600 by 900: {} points to the inch", page.zoom * 96.0);
    assert!((page.zoom * 100.0 - 79.17).abs() < 0.01, "79.17%: {}", page.zoom * 100.0);
    let width = View::fit_width(room, LETTER);
    assert!((width.zoom * 96.0 - 177.0).abs() < 1e-9, "Letter across 1600 points: {} points to the inch", width.zoom * 96.0);
    assert!((width.zoom * 100.0 - 184.375).abs() < 1e-9, "184.375%: {}", width.zoom * 100.0);
    let short = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1600.0, 716.0));
    let page = View::fit_page(short, LETTER);
    assert!((page.zoom * 96.0 - 60.0).abs() < 1e-9, "716 points high: {} points to the inch", page.zoom * 96.0);
    assert!((page.zoom * 100.0 - 62.5).abs() < 1e-9, "62.5%: {}", page.zoom * 100.0);
}

/// Read by hand: a page 8.5 inches wide takes 120 points to the inch in an area 1,082 points wide, and 62 in one 566 wide: a quarter of an inch of the page on each side.
#[test]
fn a_fit_across_leaves_a_quarter_of_an_inch_on_each_side() {
    for (wide, points) in [(1082.0, 120.0), (566.0, 62.0)] {
        let room = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(wide, 1700.0));
        for view in [View::fit_width(room, LETTER), View::fit_page(room, LETTER)] {
            assert!((view.zoom * 96.0 - points).abs() < 1e-9, "{wide} wide: {} points to the inch", view.zoom * 96.0);
        }
    }
}

#[test]
fn page_width_keeps_half_the_room_of_a_fit_above_the_page() {
    let room = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1000.0, 800.0));
    for page in [LETTER, (200.0, 200.0)] {
        let top = View::fit_width(room, page).to_screen(room, (0.0, page.1)).y;
        assert!((top - 27.0).abs() < 0.01, "{page:?}: the page starts {top} points down");
    }
}

#[test]
fn a_fit_again_on_the_same_area_is_the_same_view() {
    let room = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1000.0, 800.0));
    assert_eq!(View::fit_page(room, LETTER), View::fit_page(room, LETTER));
    assert_eq!(View::fit_width(room, LETTER), View::fit_width(room, LETTER));
}

#[test]
fn every_fit_from_300_to_3000_points_across_is_whole_points_or_fifths_below_10() {
    for across in 300..=3000 {
        let room = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(across as f32, across as f32));
        for width in [false, true] {
            for page in [LETTER, (200.0, 200.0)] {
                let v = if width { View::fit_width(room, page) } else { View::fit_page(room, page) };
                let points = v.zoom * 96.0;
                if points >= 10.0 {
                    assert!((points - points.round()).abs() < 1e-9, "{across}, width {width}, {page:?}: {points} points");
                } else {
                    let steps = points / 0.4;
                    assert!((steps - steps.round()).abs() < 1e-9, "{across}, width {width}, {page:?}: {points} points");
                }
            }
        }
    }
}

/// The reference application's fits in drawing areas of known size (device pixels), beside DiaCraft's with its quarter of an inch on each
/// side, its 54 points down and its whole points to the inch. They are **not matched**: the reference's margin and rounding are unknown, and below 10 points to the inch
/// DiaCraft steps by 0.4 of a point, 6.25% from the reference on the 200-inch page. The test pins DiaCraft's numbers so that the gap is reported,
/// and that every fit is centred across.
#[test]
fn fit_beside_the_reference_applications_measured_fits() {
    /// A display scale, the drawing area in device px, the page, Page width or not, the reference's zoom % and DiaCraft's.
    type Row = (f32, (f32, f32), (f64, f64), bool, f64, f64);
    let rows: [Row; 8] = [
        (1.25, (1549.0, 713.0), (8.5, 11.0), false, 50.0, 47.9167),
        (1.25, (1549.0, 713.0), (8.5, 11.0), true, 145.833, 142.7083),
        (1.25, (1549.0, 713.0), (200.0, 200.0), false, 2.66667, 2.5),
        (1.25, (1549.0, 713.0), (200.0, 200.0), true, 6.0, 6.25),
        (1.0, (1629.0, 785.0), (8.5, 11.0), false, 70.8333, 68.75),
        (1.0, (1629.0, 785.0), (8.5, 11.0), true, 192.708, 188.5417),
        (1.0, (1629.0, 785.0), (200.0, 200.0), false, 3.75, 3.75),
        (1.0, (1629.0, 785.0), (200.0, 200.0), true, 7.91667, 8.33333),
    ];
    for (ppp, (w, h), page, width, reference, ours) in rows {
        let rect = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(w / ppp, h / ppp));
        let v = if width { View::fit_width(rect, page) } else { View::fit_page(rect, page) };
        assert!((v.zoom * 100.0 - ours).abs() < 1e-3, "{page:?} at {ppp}: {}", v.zoom * 100.0);
        assert!(((ours - reference) / reference).abs() < 0.07, "{page:?} at {ppp}: {ours} beside {reference}");
        let shown = v.page_rect(rect, page);
        assert!((shown.center().x - rect.center().x).abs() < 0.5, "centred across: {shown:?} in {rect:?}");
    }
}

#[test]
fn panning_moves_the_page_with_the_drag() {
    let mut v = View::fit_page(area(), (11.0, 8.5));
    let before = v.page_rect(area(), (11.0, 8.5));
    v.pan_by(Vec2::new(30.0, -12.0));
    let after = v.page_rect(area(), (11.0, 8.5));
    assert!((after.min.x - before.min.x - 30.0).abs() < 0.01 && (after.min.y - before.min.y + 12.0).abs() < 0.01);
}

/// Any page in any window: the zoom is within the range, and the page fits with its room beside it, and above and below it for the whole page, unless the least zoom is too large for it.
#[test]
fn every_page_fits_every_window_or_has_the_least_zoom() {
    let sides = [1.0e-300, 1.0e-6, 0.1, 1.0, 8.5, 11.0, 44.0, 1.0e3, 1.0e4, 1.0e300];
    for (width, height) in (0..70).flat_map(|w| (0..20).map(move |h| (60.0 + w as f32 * 53.7, 40.0 + h as f32 * 91.3))) {
        let window = Rect::from_min_size(pos2(17.0, 31.0), Vec2::new(width, height));
        for size in sides.iter().flat_map(|w| sides.map(|h| (*w, h))) {
            for across_alone in [false, true] {
                let zoom = fit_zoom(window, size, across_alone);
                let told = format!("{width} x {height}, {size:?}, {across_alone}: {zoom}");
                assert!((MIN_ZOOM..=MAX_TOP).contains(&zoom), "{told}");
                if zoom > MIN_ZOOM {
                    let points = zoom * POINTS_PER_INCH;
                    assert!((size.0 + FIT_BESIDE) * points <= f64::from(window.width()) * (1.0 + 1.0e-9), "{told}");
                    assert!(across_alone || size.1 * points <= (f64::from(window.height()) - FIT_ABOVE_BELOW) * (1.0 + 1.0e-9), "{told}");
                }
            }
        }
    }
}

#[test]
fn a_fit_of_numbers_that_are_none_is_a_zoom_within_the_range() {
    let lengths = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -5.0, 0.0, 1.0e38, 800.0];
    let sides = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, 0.0, 8.5];
    for (width, height) in lengths.iter().flat_map(|w| lengths.map(|h| (*w, h))) {
        for size in sides.iter().flat_map(|w| sides.map(|h| (*w, h))) {
            for across_alone in [false, true] {
                let zoom = fit_zoom(Rect::from_min_max(pos2(0.0, 0.0), pos2(width, height)), size, across_alone);
                assert!((MIN_ZOOM..=MAX_TOP).contains(&zoom), "{width} x {height}, {size:?}: {zoom}");
            }
        }
    }
}

/// From every twenty-fifth of a percent from 1% to 500%, from both sides of each zoom where the step changes and from zooms far past the range, plus comes to 400% and minus to 10% in at most 22
/// presses, and one that is past its end stays.
#[test]
fn any_number_of_presses_goes_one_way_and_comes_to_the_end() {
    let turns = [MIN_ZOOM, BAR_MIN, 1.0, 128.0 / 96.0, 160.0 / 96.0, 256.0 / 96.0, BAR_MAX, MAX_TOP].into_iter();
    let beside = turns.flat_map(|zoom: f64| [zoom.next_down(), zoom, zoom.next_up()]);
    let zooms = (25..=12_500).map(|n| f64::from(n) / 2_500.0).chain(beside).chain([f64::MIN, -3.0, 0.0, 5.0e-324, f64::MAX]);
    let mut most = 0;
    for (from, up) in zooms.flat_map(|zoom| [(zoom, true), (zoom, false)]) {
        let mut zoom = from;
        let mut presses = 0;
        loop {
            let next = button_step(zoom, up);
            if next == zoom {
                break;
            }
            assert_eq!(next > zoom, up, "{from}: {zoom} to {next}");
            zoom = next;
            presses += 1;
            assert!(presses <= 22, "{from}: still at {zoom}");
        }
        most = most.max(presses);
        assert_eq!(zoom, if up { from.max(BAR_MAX) } else { from.min(BAR_MIN) }, "{from} {up}");
    }
    assert_eq!(most, 22);
}
