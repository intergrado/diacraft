//! The ordered pattern and the spreading of the error.

use super::{bayer, spread};

#[test]
fn the_pattern_holds_every_threshold_once() {
    let mut all: Vec<u8> = (0..64).map(|at| bayer(at % 8, at / 8)).collect();
    all.sort_unstable();
    assert_eq!(all, (0..64).collect::<Vec<u8>>());
    assert_eq!((bayer(1, 0), bayer(0, 1), bayer(1, 1), bayer(4, 0)), (32, 48, 16, 2));
}

#[test]
fn the_whole_error_is_passed_on() {
    for error in [[1, -1, 0], [2_040, -2_040, 7], [16, 9, -15]] {
        let (mut current, mut next) = (vec![[0; 3]; 3], vec![[0; 3]; 3]);
        spread(&mut current, &mut next, 0, error);
        let total = current.iter().chain(&next).fold([0; 3], |sum, part| [sum[0] + part[0], sum[1] + part[1], sum[2] + part[2]]);
        assert_eq!(total, error);
    }
}

#[test]
fn seven_parts_go_right_and_three_five_and_one_below() {
    let (mut current, mut next) = (vec![[0; 3]; 3], vec![[0; 3]; 3]);
    spread(&mut current, &mut next, 0, [160, 0, 0]);
    assert_eq!(current, [[0, 0, 0], [0, 0, 0], [70, 0, 0]]);
    assert_eq!(next, [[30, 0, 0], [50, 0, 0], [10, 0, 0]]);
}
