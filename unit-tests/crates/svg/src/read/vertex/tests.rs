use super::*;
use crate::read::geometry::{Segments, drawn_path};

/// The vertices of `d`: where each is and the direction there in degrees.
fn of(d: &str) -> Vec<((f64, f64), f64)> {
    let outline = drawn_path(d, 0.01, &mut Segments::new(10_000)).unwrap_or_else(|e| panic!("`{d}`: {e:?}"));
    vertices(&outline.path, &outline.unmarked).iter().map(|v| ((v.at.x, v.at.y), v.direction().to_degrees())).collect()
}

#[track_caller]
fn is(d: &str, want: &[((f64, f64), f64)]) {
    let got = of(d);
    assert_eq!(got.len(), want.len(), "`{d}`: {got:?}");
    for (i, (((x, y), angle), ((wx, wy), wangle))) in got.iter().zip(want).enumerate() {
        assert!((x - wx).abs() < 1e-6 && (y - wy).abs() < 1e-6, "`{d}` vertex {i}: at {x},{y}");
        let turn = (angle - wangle).rem_euclid(360.0);
        assert!(turn.min(360.0 - turn) < 1e-6, "`{d}` vertex {i}: {angle} degrees, wanted {wangle}");
    }
}

#[test]
fn an_open_figure_takes_the_path_at_its_ends_and_the_middle_between() {
    is("M0 0H10V10", &[((0.0, 0.0), 0.0), ((10.0, 0.0), 45.0), ((10.0, 10.0), 90.0)]);
}

#[test]
fn a_turn_back_over_the_half_circle_takes_the_middle_on_its_own_side() {
    // In at 170 degrees and out at -170: the middle is 180 and not 0.
    let (c, s) = (10f64.to_radians().cos() * 10.0, 10f64.to_radians().sin() * 10.0);
    let d = format!("M0 0L{} {}L{} {}", -c, s, -2.0 * c, 0.0);
    let got = of(&d);
    assert!((got[1].1.abs() - 180.0).abs() < 1e-6, "{got:?}");
}

#[test]
fn a_closed_figure_has_the_middle_at_its_first_and_last_vertex() {
    is("M0 0H10V10Z", &[((0.0, 0.0), -67.5), ((10.0, 0.0), 45.0), ((10.0, 10.0), 157.5), ((0.0, 0.0), -67.5)]);
}

#[test]
fn a_figure_after_a_z_begins_at_the_point_the_z_came_back_to_without_a_vertex_of_its_own() {
    let got = of("M0 0H10V10Z L-10 0");
    assert_eq!(got.len(), 5, "{got:?}");
}

#[test]
fn an_arc_is_one_segment_however_many_curves_it_is_drawn_with() {
    let got = of("M0 0A50 50 0 0 1 100 0");
    assert_eq!(got.len(), 2, "{got:?}");
    assert!((got[0].1 + 90.0).abs() < 1e-3 && (got[1].1 - 90.0).abs() < 1e-3, "{got:?}");
}

#[test]
fn a_segment_of_no_length_takes_the_direction_of_its_neighbour() {
    is("M0 0L10 0L10 0", &[((0.0, 0.0), 0.0), ((10.0, 0.0), 0.0), ((10.0, 0.0), 0.0)]);
    is("M0 0L0 0L0 10", &[((0.0, 0.0), 90.0), ((0.0, 0.0), 90.0), ((0.0, 10.0), 90.0)]);
    is("M5 5H5", &[((5.0, 5.0), 0.0), ((5.0, 5.0), 0.0)]);
}

#[test]
fn a_curve_whose_control_points_stand_on_its_ends_takes_its_direction_from_the_far_one() {
    is("M0 0C0 0 10 10 10 10", &[((0.0, 0.0), 45.0), ((10.0, 10.0), 45.0)]);
}

#[test]
fn each_move_begins_a_figure_with_its_own_directions() {
    is("M0 0H10M20 0V10", &[((0.0, 0.0), 0.0), ((10.0, 0.0), 0.0), ((20.0, 0.0), 90.0), ((20.0, 10.0), 90.0)]);
}
