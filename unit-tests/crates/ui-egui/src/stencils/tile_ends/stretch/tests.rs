use egui::pos2;

use super::*;

/// How long the stretches of `line` are, to the nearest point.
fn lengths(line: &[Pos2]) -> Vec<i32> {
    stretches(line).0.iter().map(|stretch| length(&stretch.points).round() as i32).collect()
}

#[test]
fn a_line_is_cut_at_its_corners_and_a_ring_not_where_it_begins() {
    assert_eq!(lengths(&[pos2(0.0, 0.0), pos2(16.0, 0.0), pos2(16.0, 33.0), pos2(24.0, 33.0)]), [16, 33, 8]);
    // A box that begins in the middle of a side has four sides, the one it begins on among them.
    let from_the_middle = [pos2(5.0, 0.0), pos2(10.0, 0.0), pos2(10.0, 6.0), pos2(0.0, 6.0), pos2(0.0, 0.0), pos2(5.0, 0.0)];
    let (cut, is_closed) = stretches(&from_the_middle);
    assert!(is_closed && cut.iter().all(|stretch| !stretch.is_ring));
    assert_eq!(lengths(&from_the_middle), [6, 10, 6, 10]);
}

#[test]
fn a_curve_is_one_stretch() {
    let circle: Vec<Pos2> = (0..=24).map(|k| pos2(0.0, 0.0) + egui::Vec2::angled(std::f32::consts::TAU * (k % 24) as f32 / 24.0) * 10.0).collect();
    let (whole, is_closed) = stretches(&circle);
    assert!(is_closed && whole.len() == 1 && whole[0].is_ring);
    let half = stretches(&circle[..13]);
    assert!(!half.1 && half.0.len() == 1 && !half.0[0].is_ring);
}

#[test]
fn places_that_repeat_and_lines_of_no_length_cut_nothing() {
    let twice = [pos2(0.0, 0.0), pos2(0.0, 0.0), pos2(5.0, 0.0), pos2(5.0, 0.001), pos2(9.0, 0.0)];
    assert_eq!(lengths(&twice), [9]);
    assert_eq!((lengths(&[]), lengths(&[pos2(1.0, 1.0); 5])), (vec![0], vec![0]));
}
