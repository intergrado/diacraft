use super::*;
use crate::write::tests::make::{key, text};

const PROCESS: Scope = Scope::Drawn(Some(3));
const FILE: Scope = Scope::Drawn(None);

fn target(id: &str) -> Target {
    Target { id: text(id), inner: None }
}

/// The id that the reference `id` to an activity leads to.
fn found(references: &mut References<'_>, id: &str, is_new: bool, places: &[(u8, Scope)]) -> Option<String> {
    references.find(&Asked { id, kind: Kind::Activity, is_new, places }).map(|target| target.id.to_string())
}

#[test]
fn the_first_place_with_an_element_that_fits_decides() {
    let mut references = References::default();
    references.add(("task", "A"), target("far"), false, &[FILE]);
    references.add(("task", "A"), target("near"), true, &[FILE, PROCESS]);
    let places = [(1, Scope::Entry(Entry::Root(0))), (2, PROCESS), (3, FILE)];
    assert_eq!(found(&mut references, "A", false, &places).as_deref(), Some("near"));
    assert_eq!(found(&mut references, "A", false, &[(3, FILE)]).as_deref(), Some("far"));
    assert_eq!(found(&mut references, "A", true, &[(3, FILE)]).as_deref(), Some("near"));
    // One of another kind fits nowhere, and neither does one of another id.
    references.add(("exclusiveGateway", "G"), target("G"), false, &[FILE, PROCESS]);
    assert_eq!([found(&mut references, "G", false, &places), found(&mut references, "B", false, &places)], [None, None]);
    let any = Asked { id: "G", kind: Kind::Any, is_new: false, places: &places };
    assert_eq!(references.find(&any), Some(&target("G")));
}

/// The table: how many kept their id and how many got a new one, whether the holder got one, and what is found.
#[test]
fn of_several_the_only_one_that_fared_as_the_holder_did_is_meant() {
    for (kept, new, is_new, expected) in [
        (1, 0, true, Some("kept_0")),
        (0, 1, false, Some("new_0")),
        (1, 1, false, Some("kept_0")),
        (1, 1, true, Some("new_0")),
        (1, 2, false, Some("kept_0")),
        (1, 2, true, None),
        (0, 2, true, None),
        (0, 2, false, None),
        (2, 1, true, Some("new_0")),
        (2, 1, false, None),
        (0, 0, false, None),
    ] {
        let mut references = References::default();
        (0..kept).for_each(|number| references.add(("task", "A"), target(&format!("kept_{number}")), false, &[FILE]));
        (0..new).for_each(|number| references.add(("subProcess", "A"), target(&format!("new_{number}")), true, &[FILE]));
        assert_eq!(found(&mut references, "A", is_new, &[(1, FILE)]).as_deref(), expected, "{kept} kept, {new} new, the holder new: {is_new}");
    }
}

#[test]
fn a_place_in_which_several_fit_and_none_is_meant_ends_the_search() {
    let mut references = References::default();
    references.add(("task", "A"), target("A_1"), true, &[PROCESS, FILE]);
    references.add(("task", "A"), target("A_2"), true, &[PROCESS, FILE]);
    references.add(("task", "A"), target("A"), false, &[FILE]);
    assert_eq!(found(&mut references, "A", false, &[(1, PROCESS), (2, FILE)]), None);
}

#[test]
fn the_scopes_of_one_place_count_together() {
    let mut references = References::default();
    let (one, other) = (Scope::Own(key(1)), Scope::Own(key(2)));
    references.add(("dataObject", "D"), target("D"), false, &[one]);
    references.add(("dataInput", "D"), target("D_1"), false, &[other]);
    let ask = |references: &mut References<'_>, places: &[(u8, Scope)]| {
        references.find(&Asked { id: "D", kind: Kind::Data, is_new: false, places }).map(|target| target.id.to_string())
    };
    assert_eq!(ask(&mut references, &[(2, one), (2, other)]), None);
    assert_eq!(ask(&mut references, &[(2, one), (3, other)]).as_deref(), Some("D"));
}

/// How many steps `count` references over half as many elements take, a tenth of them to nothing, and of each 200 elements 50 have the id of another.
fn steps(count: usize) -> u64 {
    let ids: Vec<String> = (0..count / 2).map(|number| format!("T{}", if number % 200 < 150 { number } else { number - 50 })).collect();
    let mut references = References::default();
    for (number, id) in ids.iter().enumerate() {
        references.add(("task", id), target(id), number % 2 == 0, &[FILE, PROCESS]);
    }
    let places = [(1, Scope::Entry(Entry::Holder(key(1)))), (3, PROCESS), (4, FILE), (6, Scope::Details(None))];
    let mut led = 0_usize;
    for number in 0..count {
        let id = if number % 10 == 0 { "none".to_owned() } else { format!("T{}", number % ids.len()) };
        led += usize::from(found(&mut references, &id, number % 2 == 0, &places).is_some());
    }
    assert!(led > 0 && led < count);
    references.steps
}

#[test]
fn twice_the_references_take_twice_the_work() {
    let (few, many) = (steps(5_000), steps(10_000));
    assert!(many * 10 <= few * 22, "{few} and {many} steps");
}
