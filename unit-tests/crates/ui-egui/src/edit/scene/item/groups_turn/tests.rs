//! The unit tests of [`GroupsTurn`](super::GroupsTurn). The expected places are worked out from the poses themselves ([`Pose::up`]), which the engine shares.

use diacraft_engine::draw::Pose;

use super::GroupsTurn;

fn pose(degrees: f64, flip_x: bool, flip_y: bool) -> Pose {
    Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle: degrees.to_radians(), flip_x, flip_y }
}

/// The direction on the page of the vector `v` of the innermost frame, carried up through the groups (the innermost first), in degrees.
fn direction(groups: &[Pose], v: (f64, f64)) -> f64 {
    let to = groups.iter().fold(v, |v, group| group.up(v));
    to.1.atan2(to.0).to_degrees()
}

fn same_angle(a: f64, b: f64) -> bool {
    let d = (a - b).rem_euclid(360.0);
    d < 1.0e-9 || 360.0 - d < 1.0e-9
}

#[test]
fn a_shape_in_no_group_keeps_its_own_angle() {
    let turn = GroupsTurn::of(&[]);
    assert_eq!(turn, GroupsTurn::default());
    assert!(same_angle(turn.page(25.0), 25.0));
    assert!(same_angle(turn.own_turn(-90.0), -90.0));
}

#[test]
fn a_turned_group_adds_its_turn() {
    let turn = GroupsTurn::of(&[pose(30.0, false, false)]);
    assert!(same_angle(turn.page(25.0), 55.0));
    assert!(!turn.mirrored);
    assert!(same_angle(turn.own_turn(90.0), 90.0));
}

#[test]
fn a_group_flipped_one_way_mirrors_and_runs_angles_the_other_way() {
    for flips in [(true, false), (false, true)] {
        let turn = GroupsTurn::of(&[pose(0.0, flips.0, flips.1)]);
        assert!(turn.mirrored, "{flips:?}");
        assert!(same_angle(turn.page(25.0), -25.0), "{flips:?}: {}", turn.page(25.0));
        assert!(same_angle(turn.own_turn(90.0), -90.0));
    }
}

#[test]
fn a_group_flipped_both_ways_mirrors_nothing() {
    let turn = GroupsTurn::of(&[pose(10.0, true, true)]);
    assert!(!turn.mirrored);
    assert!(same_angle(turn.page(25.0), 35.0));
}

/// The way the page angle says is up is the way the pose chain carries the shape's own up, or its opposite (a flip of the frame), for every chain of turns and flips.
#[test]
fn the_page_angle_is_along_the_up_of_the_shape_through_every_group() {
    let turns = [0.0, 17.0, 90.0, 145.0, -73.0];
    let flips = [(false, false), (true, false), (false, true), (true, true)];
    let mut chains = 0;
    for inner in turns {
        for outer in turns {
            for inner_flip in flips {
                for outer_flip in flips {
                    let groups = [pose(inner, inner_flip.0, inner_flip.1), pose(outer, outer_flip.0, outer_flip.1)];
                    let own: f64 = 23.0;
                    let (s, c) = own.to_radians().sin_cos();
                    let up = direction(&groups, (-s, c));
                    let page = GroupsTurn::of(&groups).page(own) + 90.0;
                    assert!(same_angle(up, page) || same_angle(up, page + 180.0), "{groups:?}: {up} is not {page}");
                    let by = 11.0;
                    let turned = direction(&groups, ((own + by).to_radians().cos(), (own + by).to_radians().sin()));
                    let before = direction(&groups, (c, s));
                    assert!(same_angle(turned - before, GroupsTurn::of(&groups).own_turn(by)), "{groups:?}");
                    chains += 1;
                }
            }
        }
    }
    assert_eq!(chains, 400);
}
