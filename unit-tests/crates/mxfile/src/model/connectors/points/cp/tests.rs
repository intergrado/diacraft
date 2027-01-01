use super::*;

/// A point with shares and an offset that no turn takes to themselves; each is a sum of powers of two, so the arithmetic of a turn is exact.
const POINT: Cp = Cp { x: 0.25, y: 0.125, dx: 10.0, dy: 4.0, perimeter: false };

#[test]
fn a_quarter_turn_clockwise_takes_the_top_left_to_the_top_right_and_turns_the_offset() {
    assert_eq!(POINT.turned(Direction::East), POINT);
    assert_eq!(POINT.turned(Direction::South), Cp { x: 0.875, y: 0.25, dx: -4.0, dy: 10.0, ..POINT });
    assert_eq!(POINT.turned(Direction::West), Cp { x: 0.75, y: 0.875, dx: -10.0, dy: -4.0, ..POINT });
    assert_eq!(POINT.turned(Direction::North), Cp { x: 0.125, y: 0.75, dx: 4.0, dy: -10.0, ..POINT });
}

#[test]
fn quarter_turns_add_up() {
    let south = |point: Cp| point.turned(Direction::South);
    assert_eq!(south(south(POINT)), POINT.turned(Direction::West));
    assert_eq!(south(south(south(POINT))), POINT.turned(Direction::North));
    assert_eq!(south(south(south(south(POINT)))), POINT);
}
