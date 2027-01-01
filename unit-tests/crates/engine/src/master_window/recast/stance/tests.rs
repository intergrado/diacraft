use super::*;

fn pose(pin: (f64, f64), angle: f64, flip_x: bool, flip_y: bool) -> Pose {
    Pose { pin, loc: (0.0, 0.0), angle, flip_x, flip_y }
}

#[test]
fn a_member_of_a_turned_or_flipped_group_stands_turned_and_flipped_as_both_say() {
    let group = Stance { pose: pose((3.0, 4.0), 0.5, false, false), size: (1.0, 1.0), ends: None };
    let held = group.carry(&pose((1.0, 0.0), 0.25, true, false));
    assert!((held.angle - 0.75).abs() < 1.0e-9);
    assert_eq!((held.flip_x, held.flip_y), (true, false));
    let flipped = Stance { pose: pose((0.0, 0.0), 0.5, true, false), size: (1.0, 1.0), ends: None };
    let held = flipped.carry(&pose((1.0, 0.0), 0.25, false, false));
    assert!((held.angle - 0.25).abs() < 1.0e-9, "a flip turns the member's turn the other way");
    assert_eq!((held.flip_x, held.flip_y), (true, false));
}
