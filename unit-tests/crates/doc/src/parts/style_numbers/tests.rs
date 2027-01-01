//! The numbers that new style sheets get.

use std::sync::Arc;

use super::StyleNumbers;
use crate::Style;

fn style((id, name): (u32, &str)) -> Style {
    Style { id, name_u: Some(Arc::from(name)), ..Style::default() }
}

/// The numbers of the styles `names`, which join a drawing that has `held`, in turn.
fn given(held: &[(u32, &str)], names: &[&str]) -> Vec<Option<u32>> {
    let mut numbers = StyleNumbers::beside(held.iter().map(|(id, _)| *id));
    names.iter().map(|name| numbers.take(Some(name), Some(name))).collect()
}

#[test]
fn the_styles_of_a_person_are_numbered_from_seven() {
    assert_eq!(given(&[(0, "No Style")], &["Own 1", "Own 2", "Connector"]), [Some(7), Some(8), Some(9)]);
    assert_eq!(given(&[], &["Own 1"]), [Some(7)], "a drawing with no root");
    assert_eq!(given(&[(0, "No Style"), (2, "Odd")], &["Own 1"]), [Some(7)]);
    assert_eq!(given(&[(0, "No Style"), (6, "Theme")], &["Own 1"]), [Some(7)]);
    assert_eq!(given(&[(0, "No Style"), (7, "Own 1"), (30, "Far")], &["Own 2", "Own 3"]), [Some(31), Some(32)], "past the highest");
}

#[test]
fn a_name_with_a_number_of_its_own_gets_it_where_it_is_free() {
    let names = ["Guide", "Normal", "Own 1", "Theme", "None", "Text Only"];
    assert_eq!(given(&[(0, "No Style")], &names), [Some(4), Some(3), Some(7), Some(6), Some(2), Some(1)]);
    assert_eq!(given(&[(0, "No Style"), (30, "Far")], &["normal"]), [Some(3)], "in any case of letters");
    // The number is another style's, or the name was given once already.
    assert_eq!(given(&[(0, "No Style"), (3, "Own 3")], &["Normal"]), [Some(7)]);
    assert_eq!(given(&[(0, "No Style"), (6, "Own 6")], &["Theme"]), [Some(7)]);
    assert_eq!(given(&[(0, "No Style")], &["Normal", "Normal"]), [Some(3), Some(7)]);
    // 0 is the root's alone.
    assert_eq!(given(&[], &["No Style"]), [Some(7)]);
}

#[test]
fn the_universal_name_says_which_style_it_is() {
    let mut numbers = StyleNumbers::beside([]);
    assert_eq!(numbers.take(Some("Normal"), Some("Standard")), Some(3));
    assert_eq!(numbers.take(Some("Own"), Some("None")), Some(7), "a style only shown as None");
    assert_eq!(numbers.take(None, Some("None")), Some(2), "a style with no universal name");
    assert_eq!(numbers.take(None, None), Some(8));
}

#[test]
fn no_number_is_given_past_the_last() {
    assert_eq!(given(&[(u32::MAX - 1, "Far")], &["Own 1", "Own 2", "Normal"]), [Some(u32::MAX), None, Some(3)]);
    assert_eq!(given(&[(u32::MAX, "Last"), (0, "No Style")], &["Own 1"]), [None]);
}

#[test]
fn a_number_under_five_is_anothers_but_for_the_name_it_belongs_to() {
    let told = |held: &[(u32, &str)]| held.iter().map(|held| StyleNumbers::is_anothers(&style(*held))).collect::<Vec<_>>();
    assert_eq!(told(&[(1, "Text Only"), (2, "none"), (3, "Normal"), (4, "Guide"), (6, "Theme")]), [false; 5]);
    assert_eq!(told(&[(0, "Own"), (5, "Own"), (6, "Own"), (7, "Normal"), (9, "Theme")]), [false; 5]);
    assert_eq!(told(&[(1, "Theme"), (1, "Normal"), (2, "Own"), (3, "Text Only"), (4, "Own")]), [true; 5]);
    assert!(StyleNumbers::is_anothers(&Style { id: 3, ..Style::default() }), "a style with no name");
    assert!(StyleNumbers::has_its_own(&style((9, "Theme"))) && !StyleNumbers::has_its_own(&style((3, "Own"))));
    assert_eq!([0, 1, 4, 5, 6, 7].map(StyleNumbers::is_of_a_name), [false, true, true, false, true, false]);
}
