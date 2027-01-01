use kurbo::Point;

use super::super::tests::look;
use super::*;
use crate::painting::effects::three_d::rotation;

#[test]
fn the_homography_of_the_front_plane_is_the_projection_of_its_points() {
    let look = look(rotation(0.4, -0.3, 0.2), (0.1, -0.2, 0.0));
    let camera = Camera::new(&look, 0.5, &frame(0.8)).unwrap();
    let pin = Point::new(2.0, 3.0);
    let homography = camera.homography(pin, look.front);
    for (u, v) in [(0.0, 0.0), (0.7, -0.4), (-0.9, 0.8), (1.1, 1.1)] {
        let by_point = camera.seen(camera.view(u, v, look.front)).unwrap();
        let got = homography.apply(Point::new(pin.x + u, pin.y + v));
        assert!((got.x - (pin.x + by_point.x)).abs() < 1.0e-9 && (got.y - (pin.y + by_point.y)).abs() < 1.0e-9, "{u} {v}: {got:?} {by_point:?}");
    }
}

#[test]
fn a_solid_that_comes_near_the_eye_cannot_be_seen_and_one_far_from_it_can() {
    let lifted = look(rotation(0.0, 0.0, 0.0), (100.0, 99.8, 100.0));
    assert!(Camera::new(&lifted, 0.5, &frame(0.7)).is_err(), "a lift of 100 inches toward the viewer");
    let fine = look(rotation(0.4, 0.2, 0.0), (0.2, -0.2, 0.0));
    assert!(Camera::new(&fine, 0.5, &frame(0.7)).is_ok());
    let mut hostile = look(rotation(0.4, 0.2, 0.0), (0.2, -0.2, 0.0));
    hostile.turn[1][1] = f64::NAN;
    assert!(Camera::new(&hostile, 0.5, &frame(0.7)).is_err(), "a turn that is not a number");
    let nothing = look(rotation(0.4, 0.2, 0.0), (0.0, 0.0, 0.0));
    assert!(Camera::new(&nothing, 0.5, &frame(0.0)).is_ok(), "a frame with no size is seen from the same eye");
}

#[test]
fn the_eye_is_a_length_over_the_tangent_of_half_the_field_whatever_the_shape_is() {
    let look = look(rotation(0.0, 0.0, 0.0), (3.0, -5.0, 1.0));
    for (field, want) in [(60.0_f64, 10.825), (90.0, 6.25), (120.0, 3.608)] {
        for half_side in [0.0, 1.0, 40.0] {
            let camera = Camera::new(&look, field.to_radians() / 2.0, &frame(half_side));
            let eye = camera.map(|camera| camera.eye);
            assert!(matches!(eye, Ok(eye) if (eye - want).abs() < 0.001), "{field} {half_side}: {eye:?}");
        }
    }
}

#[test]
fn only_the_corners_of_the_frame_say_whether_a_shape_is_near_the_eye() {
    // At 120 degrees the eye is 3.61 inches off, and nothing may stand 3.25 in toward the viewer. Turned 40 degrees about the vertical axis, a
    // frame 12 in wide does; one 12 in high, which reaches as far from the pin, does not.
    let look = look(rotation(40.0_f64.to_radians(), 0.0, 0.0), (0.0, 0.0, 0.0));
    let half = 60.0_f64.to_radians();
    let wide = [(-6.0, -0.5), (6.0, -0.5), (6.0, 0.5), (-6.0, 0.5)].map(Point::from);
    let tall = [(-0.5, -6.0), (0.5, -6.0), (0.5, 6.0), (-0.5, 6.0)].map(Point::from);
    assert!(Camera::new(&look, half, &wide).is_err());
    assert!(Camera::new(&look, half, &tall).is_ok());
}

/// The corners of a square that goes `half_side` inches from the pin each way.
fn frame(half_side: f64) -> [Point; 4] {
    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| Point::new(x * half_side, y * half_side))
}
