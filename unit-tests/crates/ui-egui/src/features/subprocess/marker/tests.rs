//! Where the marker of a sub-process stands, on plain numbers, and whether its colours show.

use egui::{Pos2, Rect, pos2, vec2};

use super::{marker_fill, marker_ink, marker_middle};
use crate::window::theme::Tokens;

/// A box of `width` by `height` points whose lower right corner is at (500, 400).
fn box_of(width: f32, height: f32) -> Rect {
    Rect::from_min_size(pos2(500.0 - width, 400.0 - height), vec2(width, height))
}

#[test]
fn a_box_of_48_and_28_points_has_the_marker_inside_its_lower_right_corner() {
    assert_eq!(marker_middle(box_of(48.0, 28.0)), Some(Pos2::new(490.0, 390.0)));
    assert_eq!(marker_middle(box_of(200.0, 100.0)), Some(Pos2::new(490.0, 390.0)));
}

#[test]
fn a_box_narrower_than_48_or_lower_than_28_points_has_the_marker_right_of_it() {
    assert_eq!(marker_middle(box_of(47.9, 28.0)), Some(Pos2::new(510.0, 393.0)));
    assert_eq!(marker_middle(box_of(48.0, 27.9)), Some(Pos2::new(510.0, 393.0)));
}

#[test]
fn a_box_under_8_points_on_both_sides_has_no_marker() {
    assert_eq!(marker_middle(box_of(7.9, 7.9)), None);
    assert_eq!(marker_middle(box_of(0.0, 0.0)), None);
    assert_eq!(marker_middle(box_of(8.0, 8.0)), Some(Pos2::new(510.0, 393.0)));
    assert_eq!(marker_middle(box_of(7.9, 30.0)), Some(Pos2::new(510.0, 393.0)));
    assert_eq!(marker_middle(box_of(30.0, 7.9)), Some(Pos2::new(510.0, 393.0)));
}

#[test]
fn a_negative_or_a_non_finite_box_has_no_marker() {
    let negative = Rect { min: pos2(100.0, 100.0), max: pos2(40.0, 40.0) };
    assert_eq!(marker_middle(negative), None);
    assert_eq!(marker_middle(Rect { min: pos2(f32::NAN, 0.0), max: pos2(100.0, 100.0) }), None);
    assert_eq!(marker_middle(Rect { min: pos2(0.0, 0.0), max: pos2(f32::INFINITY, 100.0) }), None);
    assert_eq!(marker_middle(Rect::NOTHING), None);
}

/// The relative luminance of an opaque colour (sRGB).
fn luminance(colour: egui::Color32) -> f32 {
    let channel = |c: u8| {
        let c = f32::from(c) / 255.0;
        if c <= 0.040_45 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * channel(colour.r()) + 0.7152 * channel(colour.g()) + 0.0722 * channel(colour.b())
}

#[test]
fn the_figure_keeps_a_contrast_of_three_to_one_against_its_fill_in_every_theme() {
    for t in [Tokens::light(), Tokens::dark()] {
        let (a, b) = (luminance(marker_fill(&t)), luminance(marker_ink(&t)));
        let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
        assert!(ratio >= 3.0, "{ratio}");
    }
}
