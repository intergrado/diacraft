//! What two names are compared by, and the groups of those that are one.

use super::*;

/// The groups of `texts`, which all stand in one scope.
fn groups(texts: &[&str]) -> Vec<Vec<usize>> {
    doubles(texts.iter().map(|text| ((), Name::of(text))))
}

#[test]
fn the_blanks_at_the_ends_and_the_letter_case_do_not_count_and_a_text_of_blanks_is_no_name() {
    assert_eq!(groups(&["Sales", "Buy", " sales\n", "SALES"]), [[0, 2, 3]]);
    assert_eq!(groups(&["b", "a", "A", "B"]), [[0, 3], [1, 2]], "the group that begins first comes first");
    assert_eq!(groups(&["", " ", "\t\n", ""]), Vec::<Vec<usize>>::new());
    assert_eq!(groups(&["Sales team", "Salesteam", "Sales  team"]), Vec::<Vec<usize>>::new(), "a blank between two words counts");
}

/// Two names are one exactly where two page names are.
#[test]
fn the_letter_case_does_not_count_where_it_does_not_between_two_pages() {
    for (one, other) in [("Straße", "STRASSE"), ("Straße", "STRAßE"), ("ÉTÉ", "été"), ("ΣΑΣ", "σας"), ("İ", "i")] {
        assert_eq!(Name::of(one) == Name::of(other), page_name_key(one) == page_name_key(other), "{one} and {other}");
    }
    assert_ne!(Name::of("Straße"), Name::of("STRASSE"), "ß is no two letters s");
}

/// Every four names of a few, in two scopes: each name that another has is in one group, with all that have it in its scope, and no group holds one alone.
#[test]
fn of_four_names_each_that_is_doubled_is_in_one_group_and_no_group_holds_one() {
    let choices: Vec<(u8, &str)> = [1, 2].iter().flat_map(|scope| ["", " ", "a", "A ", "b"].map(|text| (*scope, text))).collect();
    for number in 0..choices.len().pow(4) {
        let items: Vec<(u8, &str)> = (0..4_u32).map(|at| choices[number / choices.len().pow(at) % choices.len()]).collect();
        let groups = doubles(items.iter().map(|(scope, text)| (*scope, Name::of(text))));
        for (item, (scope, text)) in items.iter().enumerate() {
            let is_same = |other: &usize| Name::of(text).is_some() && (*scope, Name::of(text)) == (items[*other].0, Name::of(items[*other].1));
            let same: Vec<usize> = (0..items.len()).filter(is_same).collect();
            let holding: Vec<&Vec<usize>> = groups.iter().filter(|group| group.contains(&item)).collect();
            assert_eq!(holding, if same.len() > 1 { vec![&same] } else { Vec::new() }, "{item} of {items:?}");
        }
        assert!(groups.iter().all(|group| group.len() > 1), "{items:?} gives {groups:?}");
    }
}

#[test]
fn one_name_on_5000_things_is_one_group_and_5000_scopes_give_none() {
    let name = Name::of("Check");
    assert_eq!(doubles((0..5_000).map(|_| ((), name.clone()))), [(0..5_000).collect::<Vec<usize>>()]);
    assert!(doubles((0..5_000).map(|scope| (scope, name.clone()))).is_empty());
}
