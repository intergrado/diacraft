//! The stage: the background, the flips and the turn, then the see-through colour.

use diacraft_picture::{Common, Pixels, Rotation, stage};

const RED: [u8; 4] = [255, 0, 0, 255];
const WHITE: [u8; 4] = [255, 255, 255, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const YELLOW: [u8; 3] = [255, 255, 0];

fn picture(width: u32, height: u32, pixels: &[[u8; 4]]) -> Pixels {
    Pixels::new(width, height, pixels.concat(), (96.0, 120.0)).unwrap()
}

fn pixels_of(picture: &Pixels) -> Vec<[u8; 4]> {
    picture.rgba().as_chunks::<4>().0.to_vec()
}

fn common() -> Common {
    Common::default()
}

#[test]
fn a_turn_left_is_counterclockwise_and_swaps_the_sides_and_the_resolutions() {
    let staged = stage(picture(2, 1, &[RED, WHITE]), &Common { rotation: Rotation::Left, ..common() });
    assert_eq!((staged.width(), staged.height(), staged.ppi()), (1, 2, (120.0, 96.0)));
    assert_eq!(pixels_of(&staged), [WHITE, RED]);
}

#[test]
fn a_turn_right_is_clockwise() {
    let staged = stage(picture(2, 1, &[RED, WHITE]), &Common { rotation: Rotation::Right, ..common() });
    assert_eq!(pixels_of(&staged), [RED, WHITE]);
    assert_eq!((staged.width(), staged.height()), (1, 2));
}

#[test]
fn every_pixel_goes_where_the_turn_says() {
    // A 3 by 2 picture of six marks:  a b c / d e f.
    let marks: Vec<[u8; 4]> = (1..=6).map(|n| [n * 10, 0, 0, 255]).collect();
    let [a, b, c, d, e, f] = [marks[0], marks[1], marks[2], marks[3], marks[4], marks[5]];
    let left = stage(picture(3, 2, &marks), &Common { rotation: Rotation::Left, ..common() });
    assert_eq!((left.width(), left.height()), (2, 3));
    assert_eq!(pixels_of(&left), [c, f, b, e, a, d]);
    let right = stage(picture(3, 2, &marks), &Common { rotation: Rotation::Right, ..common() });
    assert_eq!(pixels_of(&right), [d, a, e, b, f, c]);
    let mirrored = stage(picture(3, 2, &marks), &Common { flip_horizontal: true, ..common() });
    assert_eq!((mirrored.width(), mirrored.height(), mirrored.ppi()), (3, 2, (96.0, 120.0)));
    assert_eq!(pixels_of(&mirrored), [c, b, a, f, e, d]);
    let upside_down = stage(picture(3, 2, &marks), &Common { flip_vertical: true, ..common() });
    assert_eq!(pixels_of(&upside_down), [d, e, f, a, b, c]);
    let both = stage(picture(3, 2, &marks), &Common { flip_horizontal: true, flip_vertical: true, ..common() });
    assert_eq!(pixels_of(&both), [f, e, d, c, b, a]);
}

#[test]
fn the_flips_come_before_the_turn() {
    let flipped_and_turned = Common { flip_horizontal: true, rotation: Rotation::Left, ..common() };
    let staged = stage(picture(2, 1, &[RED, WHITE]), &flipped_and_turned);
    assert_eq!((staged.width(), staged.height(), pixels_of(&staged)), (1, 2, vec![RED, WHITE]));
    let flipped_and_turned = Common { flip_vertical: true, rotation: Rotation::Right, ..common() };
    let staged = stage(picture(1, 2, &[RED, WHITE]), &flipped_and_turned);
    assert_eq!((staged.width(), staged.height(), pixels_of(&staged)), (2, 1, vec![RED, WHITE]));
}

#[test]
fn the_background_shows_where_the_picture_is_see_through() {
    let yellow = Common { background: YELLOW, ..common() };
    let staged = stage(picture(3, 1, &[[0, 0, 0, 0], WHITE, [255, 0, 0, 128]]), &yellow);
    // The white fill stays white.
    assert_eq!(pixels_of(&staged), [[255, 255, 0, 255], WHITE, [255, 127, 0, 255]]);
    let on_white = stage(picture(2, 1, &[[0, 0, 0, 0], [255, 0, 0, 128]]), &common());
    assert_eq!(pixels_of(&on_white), [WHITE, [255, 127, 127, 255]]);
}

#[test]
fn the_see_through_colour_takes_every_pixel_of_it_a_white_fill_too() {
    let transparent = Common { transparent_color: Some([255, 255, 255]), ..common() };
    let staged = stage(picture(4, 1, &[[0, 0, 0, 0], WHITE, RED, [254, 255, 255, 255]]), &transparent);
    assert_eq!(pixels_of(&staged), [[255, 255, 255, 0], [255, 255, 255, 0], RED, [254, 255, 255, 255]]);
}

#[test]
fn the_see_through_colour_applies_after_the_turn_and_to_any_colour() {
    let transparent = Common { transparent_color: Some([0, 0, 255]), rotation: Rotation::Right, ..common() };
    let staged = stage(picture(2, 2, &[RED, BLUE, GREEN, BLUE]), &transparent);
    assert_eq!(pixels_of(&staged), [GREEN, RED, [0, 0, 255, 0], [0, 0, 255, 0]]);
}
