//! Which sets of the path of a custom shape get the letter for no fill.

use super::unfilled;

#[track_caller]
fn gives(path: &str, no_fill: &[bool], want: &str, given: &[bool]) {
    assert_eq!(unfilled(path, no_fill), Some((want.to_owned(), given.to_vec())), "{path} with {no_fill:?}");
}

/// The letter stands before the `N` of its set, or at the end of a path with none.
#[test]
fn a_set_whose_section_has_no_fill_says_so() {
    gives("M 0 $0 L 21600 $0 N", &[true], "M 0 $0 L 21600 $0 F N", &[true]);
    gives("M 0 0 L 5 5", &[true], "M 0 0 L 5 5 F", &[true]);
    gives("M0,0L5,?f1 N", &[true], "M 0 0 L 5 ?f1 F N", &[true]);
}

/// Of more sets than one only those whose sections have no fill get it, and one that says it already does not get it twice.
#[test]
fn each_set_says_it_of_its_own_section() {
    let two = "M 0 0 L 5 0 5 5 Z N M 0 9 L 5 9 N";
    gives(two, &[false, true], "M 0 0 L 5 0 5 5 Z N M 0 9 L 5 9 F N", &[false, true]);
    gives("M 0 0 L 5 0 F N M 0 9 L 5 9 N", &[true, true], "M 0 0 L 5 0 F N M 0 9 L 5 9 F N", &[false, true]);
}

/// A set can make several sections. While each of them has no fill, and no set says so, every set gets the letter.
#[test]
fn a_set_of_several_sections_says_it_once() {
    gives("M 0 0 L 5 0 M 0 9 L 5 9 N", &[true, true], "M 0 0 L 5 0 M 0 9 L 5 9 F N", &[true, true]);
}

/// Where it cannot be told which set a section is of, or there is nothing to say, there is no path.
#[test]
fn a_path_that_cannot_say_it_is_none() {
    for (path, no_fill) in [
        ("M 0 0 L 5 0 N", &[false][..]),
        ("M 0 0 L 5 0 F N", &[true]),
        ("M 0 0 L 5 0 M 0 9 L 5 9 N", &[true, false]),
        ("M 0 0 L 5 0 M 0 9 L 5 9 F N M 1 1 L 2 2 N", &[true, true, true]),
        ("M 0 0 L 5 0 S N", &[true]),
        ("", &[true]),
        ("", &[]),
        ("N N", &[]),
    ] {
        assert_eq!(unfilled(path, no_fill), None, "{path} with {no_fill:?}");
    }
}
