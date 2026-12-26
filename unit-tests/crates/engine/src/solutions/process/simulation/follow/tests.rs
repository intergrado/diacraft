use std::sync::Arc;

use super::super::fixtures::{cost, data, drawing, role, simulation, text, with, with_entries};
use super::*;

/// Three of resource 2.
const FINANCE: &str = "bpsim:getResource('r2',3)";

/// The entries.
fn vector() -> Vec<String> {
    vec![cost("p0.s1"), cost("p0.s2"), cost("r1"), role("p0.s2.r2", FINANCE)]
}

/// The document that `edit` makes of one with the entries `before` holds `after`, and the edit says that it was made.
fn becomes(before: &[String], edit: impl FnOnce(&mut Document) -> Result<(), Problem>, after: &[String]) {
    let mut doc = with_entries(before);
    assert_eq!(edit(&mut doc), Ok(()));
    assert_eq!(text(&doc), text(&with_entries(after)));
}

/// `edit` leaves the data of a drawing with the entries of the vector the very element it was.
fn leaves(edit: impl FnOnce(&mut Document) -> Result<(), Problem>) {
    let mut doc = with_entries(&vector());
    let before = Arc::clone(doc.diacraft.as_ref().unwrap());
    assert_eq!(edit(&mut doc), Ok(()));
    assert!(Arc::ptr_eq(&before, doc.diacraft.as_ref().unwrap()));
}

fn ids(pairs: &[(u32, u32)]) -> HashMap<u32, u32> {
    pairs.iter().copied().collect()
}

#[test]
fn a_shape_that_goes_takes_its_entries_and_its_roles_of_every_scenario_with_it() {
    becomes(&vector(), |doc| forget_shapes(doc, 0, &BTreeSet::from([2, 9])), &[cost("p0.s1"), cost("r1")]);
    leaves(|doc| forget_shapes(doc, 5, &BTreeSet::from([2])));
    leaves(|doc| forget_shapes(doc, 0, &BTreeSet::from([4])));
    let mut doc = with(drawing(), &data("1", &simulation(&[cost("p0.s1"), [cost("p0.s2"), cost("p0.s1")].concat(), cost("p5.s2")])));
    forget_shapes(&mut doc, 0, &BTreeSet::from([1])).unwrap();
    let left = with(drawing(), &data("1", &simulation(&[String::new(), cost("p0.s2"), cost("p5.s2")])));
    assert_eq!(text(&doc), text(&left));
}

#[test]
fn shapes_with_other_numbers_keep_their_entries_where_they_stand() {
    let after = [cost("p0.s2"), cost("p0.s7"), cost("r1"), role("p0.s7.r2", FINANCE)];
    becomes(&vector(), |doc| renumber_shapes(doc, 0, &ids(&[(2, 7), (1, 2), (3, 8)])), &after);
    leaves(|doc| renumber_shapes(doc, 5, &ids(&[(2, 7)])));
}

#[test]
fn a_copy_has_what_its_shape_has_after_all_the_others_in_the_order_of_the_copies() {
    let copied = |page: u32, id: u32| [cost(&format!("p{page}.s{id}")), role(&format!("p{page}.s{id}.r2"), FINANCE)].concat();
    becomes(&vector(), |doc| copy_shapes(doc, 0, 0, &[ids(&[(2, 6), (4, 7)])]), &[vector(), vec![copied(0, 6)]].concat());
    let three = [ids(&[(2, 6)]), ids(&[(2, 7)]), ids(&[(2, 8)])];
    becomes(&vector(), |doc| copy_shapes(doc, 0, 0, &three), &[vector(), vec![copied(0, 6), copied(0, 7), copied(0, 8)]].concat());
    becomes(&vector(), |doc| copy_shapes(doc, 0, 5, &[ids(&[(2, 3)])]), &[vector(), vec![copied(5, 3)]].concat());
    leaves(|doc| copy_shapes(doc, 0, 0, &[ids(&[(4, 7)])]));
    leaves(|doc| copy_shapes(doc, 5, 0, &[ids(&[(2, 7)])]));
    leaves(|doc| copy_shapes(doc, 0, 0, &[]));
}

#[test]
fn copies_that_would_make_the_simulation_too_large_are_refused_in_words() {
    let mut doc = with_entries(&vec![cost("p0.s1"); 1_000]);
    let before = Arc::clone(doc.diacraft.as_ref().unwrap());
    let copies: Vec<HashMap<u32, u32>> = (0..100).map(|n| ids(&[(1, 10 + n)])).collect();
    let refusal = copy_shapes(&mut doc, 0, 0, &copies).unwrap_err();
    assert_eq!(refusal, Problem::failed("The simulation would be larger than DiaCraft reads."));
    assert!(Arc::ptr_eq(&before, doc.diacraft.as_ref().unwrap()));
}

#[test]
fn a_page_that_goes_takes_what_it_and_its_shapes_have_and_a_copy_of_it_gets_the_same() {
    let entries = [cost("p0"), cost("p0.s2"), cost("p5"), cost("p5.s2.r1"), cost("r1")];
    becomes(&entries, |doc| forget_page(doc, 0), &entries[2..]);
    leaves(|doc| forget_page(doc, 5));
    let copies = [cost("p7"), cost("p7.s2"), cost("p8"), cost("p8.s2.r1")];
    becomes(&entries, |doc| copy_pages(doc, &[(0, 7), (5, 8)]), &[entries.to_vec(), copies.to_vec()].concat());
    leaves(|doc| copy_pages(doc, &[(5, 7)]));
}

#[test]
fn a_resource_that_goes_takes_its_entry_its_roles_and_its_place_in_every_selection() {
    let any = |choices: &str| role("p0.s2.r1", &format!("bpsim:orResource([{choices}])"));
    let both = any("bpsim:getResource('r1',1),bpsim:getResource('r2',1)");
    let entries = [cost("r1"), cost("r2"), both, role("p0.s4.r2", FINANCE), role("p0.s1.r1", FINANCE), cost("p0.s1")];
    let mut doc = with_entries(&entries);
    // The entry of the resource, its role on shape 4, and the two selections on the role of the other that name it, the second of which held no other.
    assert_eq!(forget_resource(&mut doc, 2), Ok(4));
    assert_eq!(text(&doc), text(&with_entries(&[cost("r1"), any("bpsim:getResource('r1',1)"), cost("p0.s1")])));
    let before = Arc::clone(doc.diacraft.as_ref().unwrap());
    assert_eq!(forget_resource(&mut doc, 2), Ok(0));
    assert!(Arc::ptr_eq(&before, doc.diacraft.as_ref().unwrap()));
    assert_eq!(forget_resource(&mut drawing(), 2), Ok(0));
}

#[test]
fn bpsim_v11_an_entry_that_names_nothing_of_the_drawing_is_dropped_when_it_is_opened() {
    let named = ["p0.s2", "p0.s99", "p5.s1", "p0.s2.r9", "p0.s02", "r8", "x"].map(cost);
    let mut doc = with_entries(&named);
    assert!(settle_opened(&mut doc));
    assert_eq!(text(&doc), text(&with_entries(&named[..1])));
    assert!(!settle_opened(&mut doc));
    let mut sound = with_entries(&[cost("p0"), cost("p0.s4"), cost("p5.s2.r2"), cost("r2")]);
    let before = Arc::clone(sound.diacraft.as_ref().unwrap());
    assert!(!settle_opened(&mut sound));
    assert!(Arc::ptr_eq(&before, sound.diacraft.as_ref().unwrap()));
}

#[test]
fn a_drawing_without_a_simulation_gets_none_and_one_that_is_not_read_is_left_as_it_is() {
    let every = |doc: &mut Document| {
        forget_shapes(doc, 0, &BTreeSet::from([2])).unwrap();
        renumber_shapes(doc, 0, &ids(&[(1, 9)])).unwrap();
        copy_shapes(doc, 0, 0, &[ids(&[(1, 8)])]).unwrap();
        copy_pages(doc, &[(0, 7)]).unwrap();
        forget_page(doc, 0).unwrap();
        assert_eq!(forget_resource(doc, 1), Ok(0));
        assert!(!settle_opened(doc));
    };
    let mut doc = drawing();
    every(&mut doc);
    assert!(doc.diacraft.is_none());
    let newer = data("2", &simulation(&[vector().concat()]));
    let past_a_limit = data("1", &simulation(&vec![vector().concat(); 65]));
    for kept in [newer, past_a_limit] {
        let mut doc = with(drawing(), &kept);
        every(&mut doc);
        assert_eq!(text(&doc), kept);
    }
}
