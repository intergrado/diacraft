use super::*;
use crate::options::Paper;
use crate::sections;

fn sized(width: f64, height: f64) -> (f32, f32) {
    let picture = Picture { slot: 0, alt: String::new(), caption: Vec::new(), width, height, wide: false };
    fitted(&picture, &sections::sheet(Paper::A4, false))
}

fn near(length: f32, to: f32) -> bool {
    (length - to).abs() < 0.5
}

#[test]
fn a_picture_is_no_wider_than_the_room_between_the_margins() {
    let (width, height) = sized(20.0, 10.0);
    assert!(near(width, 480.1) && near(height, 240.05), "{width} by {height}");
}

#[test]
fn a_tall_picture_leaves_room_for_the_text_round_it() {
    let (width, height) = sized(1.0, 100.0);
    assert!(near(height, 636.7) && near(width, 6.367), "{width} by {height}");
}

#[test]
fn a_small_picture_grows_by_half_at_most() {
    let (width, height) = sized(1.0, 2.0);
    assert!(near(width, 108.0) && near(height, 216.0), "{width} by {height}");
}

#[test]
fn every_length_is_held_to_what_a_page_takes() {
    let (width, height) = sized(f64::MAX, f64::MIN_POSITIVE);
    assert!((1.0..=1584.0).contains(&width) && (1.0..=1584.0).contains(&height), "{width} by {height}");
}
