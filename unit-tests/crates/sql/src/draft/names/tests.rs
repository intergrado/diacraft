//! How a name is found among others.

use super::*;

fn name(text: &str, quoted: bool) -> Name {
    Name { text: text.to_owned(), quoted, cut: false }
}

#[test]
fn a_name_is_found_letter_for_letter_first_and_else_when_it_is_the_only_one() {
    let mut names = Names::default();
    names.add("Twin", true, 0);
    names.add("twin", true, 1);
    names.add("One", false, 2);
    assert_eq!((names.find("Twin"), names.find("twin"), names.find("TWIN")), (Some(0), Some(1), None));
    assert_eq!((names.find("ONE"), names.find("two")), (Some(2), None));
    names.remove("Twin", 0);
    assert_eq!((names.find("Twin"), names.find("TWIN")), (Some(1), Some(1)), "what is left is the only one");
    names.remove("twin", 1);
    assert_eq!(names.find("twin"), None);
}

#[test]
fn two_definitions_are_one_when_neither_is_quoted_or_their_letters_are_the_same() {
    let mut names = Names::default();
    names.add("a", false, 0);
    names.add("B", true, 1);
    assert_eq!((names.defined(&name("a", true)), names.defined(&name("A", false)), names.defined(&name("A", true))), (Some(0), Some(0), None));
    assert_eq!((names.defined(&name("B", false)), names.defined(&name("b", false))), (Some(1), None));
}
