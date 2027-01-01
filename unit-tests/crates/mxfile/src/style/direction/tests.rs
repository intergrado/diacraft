use super::*;

const ALL: [Direction; 4] = [Direction::East, Direction::South, Direction::West, Direction::North];

#[test]
fn a_place_turned_and_turned_back_is_where_it_was() {
    for direction in ALL {
        for place in [(0.25, 0.125), (1.0, 0.5), (0.0, 0.0), (-0.5, 2.0)] {
            assert_eq!(direction.turned_back(direction.turned(place)), place, "{direction:?}");
            assert_eq!(direction.turned(direction.turned_back(place)), place, "{direction:?}");
        }
    }
}

#[test]
fn a_word_names_its_direction_and_any_other_turns_nothing() {
    assert_eq!(["east", "south", "west", "north"].map(Direction::named), ALL);
    for word in ["", "South", "down", "0"] {
        assert_eq!(Direction::named(word), Direction::East, "{word}");
    }
}
