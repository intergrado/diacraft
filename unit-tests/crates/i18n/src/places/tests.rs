//! The places of a row by their names, and the count of a row's own letters.

use super::{is_checked_place, is_short, takes};

#[test]
fn a_place_is_checked_by_its_name_without_its_number() {
    for name in ["why", "error2", "message", "n", "id", "index2", "number", "cell"] {
        assert!(is_checked_place(name), "{name}");
    }
    for name in ["name", "label", "row", "page", "shape", "text"] {
        assert!(!is_checked_place(name), "{name}");
    }
}

#[test]
fn a_number_is_digits_and_a_cell_is_one_word_without_a_full_stop_at_its_end() {
    for (place, value, fits) in [
        ("n", "7", true),
        ("id2", "0123", true),
        ("n", "", false),
        ("n", "1,000", false),
        ("number2", "2.", false),
        ("number", "three", false),
        ("cell", "Geometry1.NoLine", true),
        ("cell", "PinX.", false),
        ("cell", "Pin X", false),
        ("cell", "", false),
        ("name", "7", false),
    ] {
        assert_eq!(takes(place, value), fits, "{place} {value}");
    }
}

#[test]
fn the_letters_of_a_row_are_those_outside_its_places_and_its_braces_written_twice() {
    assert!(is_short("link {n}: {why}"));
    assert!(is_short("{why} (shape {id})"));
    assert!(is_short("The cell is {cell}"), "nine letters");
    assert!(!is_short("It is shape {number} on page {number2}"));
    assert!(!is_short("a field stands between {{ and }}"), "braces written twice are words");
    assert!(is_short("{{{name}}}: {why}"));
}
