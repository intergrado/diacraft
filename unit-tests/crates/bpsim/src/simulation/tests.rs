use std::sync::Arc;

use diacraft_doc::{RawAttrs, RawElement};

use super::*;
use crate::names::BPSIM_URN;
use crate::read::{Reading, read};
use crate::work::counted;

/// A drawing with 64 scenarios, each of which inherits from the next, the last from the first, and `each` entries in every one. The entries of the first half of a scenario are of elements
/// that every scenario has, those of the other half of its own.
fn drawing(each: usize) -> RawElement {
    let el = |name: &str, attrs: &[(&str, &str)], children| RawElement {
        name: Arc::from(name),
        attrs: RawAttrs::from_pairs(attrs.iter().copied()),
        children,
    };
    let node = |name: &str, attrs: &[(&str, &str)], children| RawNode::Element(el(name, attrs, children));
    let scenario = |at: usize| {
        let entry = |entry: usize| {
            let element = if entry < each / 2 { format!("p0.s{entry}") } else { format!("p{at}.s{entry}") };
            let cost = node("b:CostParameters", &[], vec![node("b:FixedCost", &[], vec![node("b:NumericParameter", &[("value", "1")], Vec::new())])]);
            node("b:ElementParameters", &[("elementRef", &element)], vec![cost])
        };
        node("b:Scenario", &[("id", &format!("s{at}")), ("inherits", &format!("s{}", (at + 1) % 64))], (0..each).map(entry).collect())
    };
    let data = node("b:BPSimData", &[("xmlns:b", BPSIM_URN)], (0..64).map(scenario).collect());
    el("dc:Data", &[], vec![node("dc:simulation", &[], vec![data])])
}

/// How many steps it takes to ask every scenario of [`drawing`] for `names` of every element it has an entry for, and how many values that gives.
fn asked(each: usize, names: &[Name]) -> (u64, usize) {
    let data = drawing(each);
    counted(|| {
        let Reading::Data(simulation) = read(&data) else { panic!("the drawing is read") };
        let count = |id: &str, element: &str| names.iter().filter(|name| simulation.value(id, element, **name).is_some()).count();
        let values = |head: &Head| simulation.elements_of(&head.id).map(|element| count(&head.id, element)).sum::<usize>();
        simulation.scenarios().iter().map(values).sum()
    })
}

#[test]
fn reading_all_values_of_100000_entries_takes_steps_that_grow_with_the_entries() {
    let ((few, small), (many, large)) = (asked(156, &[Name::Cost]), asked(1_562, &[Name::Cost]));
    assert_eq!((small, large), (156 * 64, 1_562 * 64));
    assert!(many <= 1_562 * 64 * 8, "{many} steps");
    assert!(many <= few * 11, "{few} steps for a tenth of the entries, {many} for all");
}

#[test]
fn a_value_that_no_scenario_has_asks_each_of_them_once() {
    let ((few, none), (many, _)) = (asked(20, &Name::ALL), asked(200, &Name::ALL));
    assert_eq!(none, 20 * 64);
    assert!(many <= 200 * 64 * 8 * 64 * 4, "{many} steps");
    assert!(many <= few * 11, "{few} steps for a tenth of the entries, {many} for all");
}

#[test]
fn an_edit_looks_at_its_own_entry_alone() {
    let Reading::Data(mut simulation) = read(&drawing(1_000)) else { panic!("the drawing is read") };
    let (few, _) = counted(|| simulation.set("s0", "p0.s999", &Value::Cost(2.0)).unwrap());
    let (more, _) = counted(|| simulation.clear("s0", "p0.s3", Name::Cost).unwrap());
    assert!(few < 20 && more < 20, "{few} and {more} steps");
}
