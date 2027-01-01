use egui::{Rect, pos2, vec2};

use super::*;
use crate::canvas::view::Fit;

const AREA: Rect = Rect { min: pos2(100.0, 50.0), max: pos2(900.0, 650.0) };

fn view(zoom: f64, center: (f64, f64)) -> View {
    View { zoom, center, fit: Fit::None, top: 10.0 }
}

fn near(a: egui::Pos2, b: egui::Pos2) -> bool {
    a.distance(b) < 0.01
}

#[test]
fn a_glide_starts_at_the_old_view_and_ends_at_the_new_one() {
    let (from, to) = (view(1.0, (4.0, 3.0)), view(3.0, (9.0, 1.0)));
    let start = between(&from, &to, 0.0);
    assert!((start.zoom - 1.0).abs() < 1e-12 && (start.center.0 - 4.0).abs() < 1e-12 && (start.center.1 - 3.0).abs() < 1e-12);
    let end = between(&from, &to, 1.0);
    assert!((end.zoom - 3.0).abs() < 1e-12 && (end.center.0 - 9.0).abs() < 1e-12 && (end.center.1 - 1.0).abs() < 1e-12);
}

#[test]
fn every_point_of_the_page_moves_straight_across_the_screen() {
    let (from, to) = (view(0.5, (4.0, 3.0)), view(4.0, (6.5, 5.0)));
    for point in [(0.0, 0.0), (6.0, 4.0), (11.0, 8.5)] {
        let (a, b) = (from.to_screen(AREA, point), to.to_screen(AREA, point));
        let way = b - a;
        for step in 1..20 {
            let at = between(&from, &to, f64::from(step) / 20.0).to_screen(AREA, point) - a;
            let aside = (way.x * at.y - way.y * at.x).abs() / way.length().max(1.0);
            assert!(aside < 0.05, "{point:?} at step {step} is {aside} points beside its way");
            assert!(at.dot(way) >= -0.01 && at.length() <= way.length() + 0.01);
        }
    }
}

#[test]
fn a_zoom_about_a_point_keeps_the_point_where_it_is_all_the_way() {
    let from = view(1.0, (4.0, 3.0));
    let mut to = from;
    let anchor = pos2(250.0, 500.0);
    to.zoom_about(AREA, anchor, 3.0);
    let held = from.to_page(AREA, anchor);
    for step in 0..=10 {
        let at = between(&from, &to, f64::from(step) / 10.0).to_screen(AREA, held);
        assert!(near(at, anchor), "step {step}: {at:?}");
    }
}

#[test]
fn a_move_with_no_zoom_goes_in_even_shares() {
    let (from, to) = (view(2.0, (1.0, 1.0)), view(2.0, (3.0, 5.0)));
    let half = between(&from, &to, 0.5);
    assert!((half.center.0 - 2.0).abs() < 1e-9 && (half.center.1 - 3.0).abs() < 1e-9 && half.zoom == 2.0);
}

#[test]
fn a_view_of_hostile_numbers_is_the_new_one_at_once() {
    let to = view(1.0, (2.0, 2.0));
    for from in [view(0.0, (1.0, 1.0)), view(f64::NAN, (1.0, 1.0)), view(f64::INFINITY, (1.0, 1.0))] {
        assert_eq!(between(&from, &to, 0.5), to);
    }
}

#[test]
fn a_glide_is_over_after_its_time_and_when_the_view_goes_elsewhere() {
    let (from, to) = (view(1.0, (1.0, 1.0)), view(1.0, (5.0, 1.0)));
    let began = Duration::from_secs(7);
    let mut glide = ViewGlide { page: 1, from, to: None, began };
    assert_eq!(glide.at(&to, began).unwrap().center.0, 1.0);
    let on = glide.at(&to, began + LASTS / 2).unwrap();
    assert!((on.center.0 - 4.5).abs() < 1e-9, "{on:?}");
    assert_eq!(glide.at(&view(1.0, (5.0, 2.0)), began + LASTS / 2), None, "another goal");
    assert_eq!(glide.at(&to, began + LASTS), None, "over");
    let moved = to.to_screen(AREA, (0.0, 0.0)) - from.to_screen(AREA, (0.0, 0.0));
    assert!((moved - vec2(-384.0, 0.0)).length() < 0.01);
}
