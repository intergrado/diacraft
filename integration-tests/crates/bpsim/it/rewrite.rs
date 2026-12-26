//! Entries that go, move and are copied with the shapes they belong to.

use diacraft_bpsim::{Fate, Key, Problem, Simulation};
use proptest::prelude::*;

use crate::support::{of_scenarios, reopened, text};

/// An entry of `element` with a cost.
fn cost(element: &str) -> String {
    format!(
        r#"<bpsim:ElementParameters elementRef="{element}"><bpsim:CostParameters><bpsim:FixedCost><bpsim:NumericParameter value="1"/></bpsim:FixedCost></bpsim:CostParameters></bpsim:ElementParameters>"#
    )
}

/// An entry of the role `element` with a selection.
fn role(element: &str, expression: &str) -> String {
    format!(
        r#"<bpsim:ElementParameters elementRef="{element}"><bpsim:ResourceParameters><bpsim:Selection><bpsim:ExpressionParameter value="{expression}"/></bpsim:Selection></bpsim:ResourceParameters></bpsim:ElementParameters>"#
    )
}

fn drawing(entries: &[String]) -> Simulation {
    of_scenarios(&format!(r#"<bpsim:Scenario id="S1" modified="2026-01-05T08:00:00Z">{}<bpsim:Strange/></bpsim:Scenario>"#, entries.concat()))
}

fn edited(entries: &[String]) -> String {
    text(&drawing(entries)).replace(r#" modified="2026-01-05T08:00:00Z""#, "")
}

fn same(name: &str) -> Option<String> {
    Some(name.to_owned())
}

/// What becomes of an entry when the shape 2 of page 0 has the copies `to`, each a page and a shape.
fn copied(name: &str, to: &[(u32, u32)]) -> Fate {
    match Key::read(name) {
        Some(Key::Shape { page: 0, id: 2 }) => Fate::Also(to.iter().map(|(page, id)| Key::Shape { page: *page, id: *id }.to_string()).collect()),
        Some(Key::Role { page: 0, id: 2, resource }) => {
            Fate::Also(to.iter().map(|(page, id)| Key::Role { page: *page, id: *id, resource }.to_string()).collect())
        }
        _ => Fate::Keep,
    }
}

/// The entries.
fn vector() -> Vec<String> {
    vec![cost("p0.s1"), cost("p0.s2"), cost("r1"), role("p0.s2.r2", "bpsim:getResource('r2',3)")]
}

#[test]
fn a_copy_of_a_shape_gets_copies_of_its_entries_after_the_last() {
    let mut simulation = drawing(&vector());
    assert!(simulation.rewrite(|name| copied(name, &[(0, 6)]), same).unwrap());
    let expected = [vector(), vec![cost("p0.s6"), role("p0.s6.r2", "bpsim:getResource('r2',3)")]].concat();
    assert_eq!(text(&simulation), edited(&expected));
    assert_eq!(simulation.scenarios()[0].entries, 6);
    // Several copies stand one after the other, each with its roles.
    let mut simulation = drawing(&vector());
    simulation.rewrite(|name| copied(name, &[(0, 6), (0, 7)]), same).unwrap();
    let more = [6, 7].map(|id| [cost(&format!("p0.s{id}")), role(&format!("p0.s{id}.r2"), "bpsim:getResource('r2',3)")]);
    assert_eq!(text(&simulation), edited(&[vector(), more.concat()].concat()));
    assert_eq!(reopened(&simulation), simulation);
}

#[test]
fn the_entries_of_a_deleted_shape_go_and_the_others_stay_where_they_are() {
    let mut simulation = drawing(&vector());
    let gone = |name: &str| if matches!(Key::read(name), Some(Key::Shape { id: 2, .. } | Key::Role { id: 2, .. })) { Fate::Drop } else { Fate::Keep };
    assert!(simulation.rewrite(gone, same).unwrap());
    assert_eq!(text(&simulation), edited(&[cost("p0.s1"), cost("r1")]));
    assert!(!simulation.rewrite(gone, same).unwrap());
    assert_eq!(reopened(&simulation), simulation);
}

#[test]
fn a_deleted_resource_goes_from_every_selection() {
    let any = "bpsim:orResource([bpsim:getResource('r1',1),bpsim:getResource('r2',1)])";
    let unread = role("p0.s4.r1", "bpsim:getResourceByRoles(['r2'],1)");
    let mut simulation = drawing(&[role("p0.s2.r1", any), role("p0.s3.r1", "bpsim:getResource('r2',1)"), unread.clone()]);
    assert!(simulation.rewrite(|_| Fate::Keep, |name| (name != "r2").then(|| name.to_owned())).unwrap());
    assert_eq!(text(&simulation), edited(&[role("p0.s2.r1", "bpsim:orResource([bpsim:getResource('r1',1)])"), unread]));
    assert_eq!(simulation.scenarios()[0].entries, 2);
    assert_eq!(reopened(&simulation), simulation);
}

#[test]
fn copies_past_the_limit_are_refused_at_the_entry_that_passes_it_and_no_name_after_it_is_made() {
    let entries: Vec<String> = (0..1_000).map(|_| cost("p0.s2")).collect();
    let mut simulation = drawing(&entries);
    let before = simulation.clone();
    let mut asked = 0;
    let copies = |_: &str| {
        asked += 1;
        Fate::Also((0..1_000).map(|id| Key::Shape { page: 1, id }.to_string()).collect())
    };
    let refused = simulation.rewrite(copies, |name| panic!("{name} was asked for"));
    assert_eq!(refused, Err(Problem::TooLarge));
    assert_eq!(simulation, before);
    // 1,000 entries have room for 99,000 more.
    assert_eq!(asked, 100);
}

#[test]
fn an_entry_that_moves_stays_in_its_place_with_the_new_name() {
    let mut simulation = drawing(&vector());
    let moved = |name: &str| if name == "p0.s2" { Fate::To(vec!["p3.s9".into()]) } else { Fate::Keep };
    assert!(simulation.rewrite(moved, same).unwrap());
    let mut expected = vector();
    expected[1] = cost("p3.s9");
    // The scenario says the same as before, so the date of its last change stays.
    assert_eq!(text(&simulation), text(&drawing(&expected)));
    let swapped = |name: &str| match name {
        "p3.s9" => Fate::To(vec!["p0.s1".into()]),
        "p0.s1" => Fate::To(vec!["p3.s9".into()]),
        _ => Fate::To(vec![name.to_owned()]),
    };
    assert!(simulation.rewrite(swapped, same).unwrap());
    expected.swap(0, 1);
    expected[0] = cost("p3.s9");
    expected[1] = cost("p0.s1");
    assert_eq!(text(&simulation), text(&drawing(&expected)));
    assert_eq!(reopened(&simulation), simulation);
}

#[test]
fn ids_of_a_file_become_keys_and_keys_ids() {
    let file = [cost("t2").replace("elementRef", r#"id="x1" elementRef"#), cost("lane"), role("perf", "bpsim:getResource('res 1',2)")];
    let mut simulation = drawing(&file);
    let keys = |name: &str| match name {
        "t2" => Fate::To(vec!["p0.s2".into(), "p1.s8".into()]),
        "perf" => Fate::To(vec!["p0.s2.r1".into()]),
        _ => Fate::To(Vec::new()),
    };
    assert!(simulation.rewrite(keys, |name| (name == "res 1").then(|| "r1".to_owned())).unwrap());
    let first = cost("p0.s2").replace("elementRef", r#"id="x1" elementRef"#);
    assert_eq!(text(&simulation), edited(&[first, role("p0.s2.r1", "bpsim:getResource('r1',2)"), cost("p1.s8")]));
}

#[test]
fn an_element_that_nothing_happens_to_leaves_every_byte() {
    let mut simulation = drawing(&vector());
    let before = simulation.clone();
    assert!(!simulation.rewrite(|_| Fate::Keep, same).unwrap());
    assert!(!simulation.rewrite(|name| Fate::To(vec![name.to_owned()]), same).unwrap());
    assert!(!simulation.rewrite(|_| Fate::Also(Vec::new()), same).unwrap());
    assert_eq!(simulation, before);
}

proptest! {
    #[test]
    fn a_row_of_renames_leaves_what_a_read_of_the_text_gives(steps in proptest::collection::vec((0_u32..5, 0_u32..5, 0_u8..4), 1..12)) {
        let mut simulation = drawing(&vector());
        for (from, to, kind) in steps {
            let shape = |id: u32| Key::Shape { page: 0, id }.to_string();
            let fate = |name: &str| match kind {
                _ if name != shape(from) => Fate::Keep,
                0 => Fate::Drop,
                1 => Fate::To(vec![shape(to)]),
                2 => Fate::Also(vec![shape(to + 5), shape(to + 10)]),
                _ => Fate::Keep,
            };
            simulation.rewrite(fate, same).unwrap();
            prop_assert_eq!(&reopened(&simulation), &simulation);
        }
    }
}
