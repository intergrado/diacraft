use std::f64::consts::{FRAC_PI_2, PI};

use diacraft_doc::{Cell, CellAddr, Sheet, Value};

use super::*;
use crate::write::styling::fx::fill_shown;
use crate::write::styling::shown_looks::{OutlineBoxes, ShownGradient};

/// A turn of `angle` radians counterclockwise after the flips `flips`.
fn turn(angle: f64, flips: (f64, f64)) -> PageTurn {
    PageTurn { angle, flips }
}

/// A shape turned by `turn`, of an outline nothing is told of.
fn standing(turn: PageTurn, turns: bool) -> Stands {
    Stands { turn, turns, rectangle: false, outline: None }
}

#[test]
fn a_linear_gradient_is_turned_and_mirrored_as_its_shape_is() {
    // 0 runs from the top to the bottom, and a quarter turn counterclockwise makes it run from the left.
    assert_eq!(turned_angle(0, turn(FRAC_PI_2, (1.0, 1.0))), 900);
    assert_eq!(turned_angle(900, turn(PI, (1.0, 1.0))), 2700);
    assert_eq!(turned_angle(0, turn(-FRAC_PI_2, (1.0, 1.0))), 2700);
    assert_eq!(turned_angle(300, turn(0.0, (-1.0, 1.0))), 3300);
    assert_eq!(turned_angle(300, turn(0.0, (1.0, -1.0))), 1500);
    assert_eq!(turned_angle(300, turn(0.0, (-1.0, -1.0))), 2100);
    // A flip mirrors the gradient first, and the turn turns what it made.
    assert_eq!(turned_angle(300, turn(FRAC_PI_2, (1.0, -1.0))), 2400);
}

#[test]
fn a_corner_goes_to_the_next_corner_at_a_quarter_turn() {
    let quarter = turn(FRAC_PI_2, (1.0, 1.0));
    assert_eq!(turned_origin(7, quarter), 2, "top left to bottom left");
    assert_eq!(turned_origin(2, quarter), 1);
    assert_eq!(turned_origin(12, quarter), 9, "of the rectangular ones");
    assert_eq!(turned_origin(6, turn(PI, (1.0, 1.0))), 2);
    assert_eq!(turned_origin(4, turn(PI, (1.0, 1.0))), 5, "the middle of the top side to the bottom one");
    assert_eq!(turned_origin(2, turn(0.0, (-1.0, 1.0))), 1, "a flip");
    assert_eq!(turned_origin(9, turn(0.0, (1.0, -1.0))), 12);
    // No layout starts at the middle of a left or right side, and the centre stays.
    assert_eq!(turned_origin(4, quarter), 4);
    assert_eq!(turned_origin(3, quarter), 3);
    assert_eq!(turned_origin(13, quarter), 13);
    // Between the quarter turns the origin stays.
    assert_eq!(turned_origin(7, turn(0.5, (1.0, 1.0))), 7);
}

#[test]
fn a_gradient_that_does_not_turn_takes_the_box_round_the_turned_shape() {
    let stands = |turns| standing(turn(FRAC_PI_2, (1.0, 1.0)), turns);
    let (w, h) = stands(false).box_of((4.0, 2.0));
    assert!((w - 2.0).abs() < 1e-9 && (h - 4.0).abs() < 1e-9, "{w} {h}");
    assert_eq!(stands(true).box_of((4.0, 2.0)), (4.0, 2.0));
}

#[test]
fn a_linear_gradient_that_turns_is_as_long_as_the_box_round_its_shape_between_the_quarter_turns() {
    let stretch = |angle: f64, flips, turns| standing(turn(angle, flips), turns).stretch(FRAC_PI_2, (1.0, 2.0));
    // From the top to the bottom of a shape 1 wide and 2 high, turned by 30 degrees: 2.866 in place of 2.
    assert!((stretch(FRAC_PI_2 / 3.0, (1.0, 1.0), true) - 1.433_012_701_9).abs() < 1e-9);
    assert!((stretch(-3.0 * FRAC_PI_2 / 2.0, (1.0, 1.0), true) - 1.5).abs() < 1e-9);
    assert!((stretch(FRAC_PI_2 / 3.0, (-1.0, 1.0), true) - 1.433_012_701_9).abs() < 1e-9);
    for upright in
        [stretch(0.0, (1.0, 1.0), true), stretch(FRAC_PI_2, (1.0, -1.0), true), stretch(PI, (1.0, 1.0), true), stretch(0.5, (1.0, 1.0), false)]
    {
        assert!((upright - 1.0).abs() < 1e-9, "{upright}");
    }
}

/// The places of the two ends of a gradient, in whole thousandths.
fn places(laid: Laid) -> (f64, f64) {
    ((laid.place(0.0) * 1000.0).round(), (laid.place(1.0) * 1000.0).round())
}

#[test]
fn a_gradient_is_laid_out_by_the_boxes_of_the_outline_between_the_quarter_turns() {
    let thirty = turn(FRAC_PI_2 / 3.0, (1.0, 1.0));
    let (sin, cos) = (thirty.angle.sin(), thirty.angle.cos());
    // An ellipse 2 wide and 1 high, whose box on the page is smaller than the box round its turned frame.
    let ellipse = OutlineBoxes { own: (2.0, 1.0), upright: (2.0 * cos.hypot(0.5 * sin), 2.0 * sin.hypot(0.5 * cos)), shift: (0.0, 0.0) };
    let told = standing(thirty, true).with_outline(Some(ellipse));
    assert_eq!(places(told.lay(0.0, (2.0, 1.0))), (50.0, 950.0));
    // A shift of the middle moves every stop by its share of the length along the gradient.
    let beside = OutlineBoxes { shift: (0.0, 0.1), ..ellipse };
    let shifted = places(standing(thirty, true).with_outline(Some(beside)).lay(0.0, (2.0, 1.0)));
    let along = ellipse.upright.0 * cos + ellipse.upright.1 * sin;
    assert_eq!(shifted.0, (50.094 + 100.0 * sin / along).round());
    // At a quarter turn and for a gradient that does not turn, the boxes say nothing.
    let quarter = standing(turn(FRAC_PI_2, (1.0, 1.0)), true).with_outline(Some(beside));
    assert_eq!(places(quarter.lay(0.0, (2.0, 1.0))), (0.0, 1000.0));
    let still = standing(thirty, false).with_outline(Some(beside));
    assert_eq!(places(still.lay(0.0, (2.0, 1.0))), (0.0, 1000.0));
}

#[test]
fn without_the_boxes_a_plain_rectangle_takes_its_frame_and_any_other_shape_keeps_its_stops() {
    let thirty = turn(FRAC_PI_2 / 3.0, (1.0, 1.0));
    let rectangle = Stands { rectangle: true, ..standing(thirty, true) };
    assert_eq!(places(rectangle.lay(FRAC_PI_2, (1.0, 2.0))), (151.0, 849.0));
    assert_eq!(places(standing(thirty, true).lay(FRAC_PI_2, (1.0, 2.0))), (0.0, 1000.0));
}

/// The sheet of a frame `w` by `h`.
fn frame(w: f64, h: f64) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, value) in [("Width", w), ("Height", h)] {
        sheet.set_cell(&CellAddr::direct(name), Cell::constant(Value::from_number(value).unwrap())).unwrap();
    }
    sheet
}

#[test]
fn a_gradient_that_would_need_a_place_further_out_than_a_name_holds_keeps_its_stops() {
    let thirty = turn(FRAC_PI_2 / 3.0, (1.0, 1.0));
    let shown = ShownGradient { dir: 0, angle: 0.0, stops: vec![(0, 0.0), (0x00ff_ffff, 1.0)], ..ShownGradient::default() };
    let sheet = frame(2.0, 1.0);
    let named = |boxes| match fill_shown(&sheet, &shown, standing(thirty, true).with_outline(Some(boxes))) {
        Some(Fill::Gradient(key)) => key.name(),
        other => panic!("{other:?}"),
    };
    // A box on the page a tenth as long asks for places around -4 and 5.
    let short = OutlineBoxes { own: (2.0, 1.0), upright: (0.2, 0.1), shift: (0.0, 0.0) };
    assert!(named(short).ends_with("_20_000000p0_20_ffffffp1000"), "{}", named(short));
    let longer = OutlineBoxes { upright: (1.5, 0.8), ..short };
    assert!(!named(longer).ends_with("_20_000000p0_20_ffffffp1000"), "{}", named(longer));
}
