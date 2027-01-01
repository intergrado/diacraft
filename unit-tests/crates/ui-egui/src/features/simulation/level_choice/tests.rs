//! The three levels by their numbers, and the way of the arrow keys round them.

use diacraft_engine::simulation::Level;

use super::{LEAST, LEVELS, level_of, neighbour, number_of};

#[test]
fn each_level_has_its_number_and_its_row() {
    assert_eq!(LEVELS.map(|(number, ..)| level_of(number)), [Level::Validation, Level::Time, Level::Resources]);
    for (number, ..) in LEVELS {
        assert_eq!(number_of(level_of(number)), number);
    }
    assert_eq!(LEVELS[0].0, LEAST);
    assert_eq!([0, 4, u8::MAX].map(level_of), [Level::Validation; 3], "a number that names no level is the first");
}

#[test]
fn the_arrow_keys_go_round() {
    let ways = [0, 1, 2].map(|at| (neighbour(at, true), neighbour(at, false)));
    assert_eq!(ways, [(Some(2), Some(3)), (Some(3), Some(1)), (Some(1), Some(2))]);
}
