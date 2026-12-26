//! The entries that go to a clipboard with their shapes and come into another drawing.

use std::collections::BTreeSet;

use diacraft_bpsim::{Problem, Simulation};

use crate::support::{of_scenarios, reopened, text};

/// An entry of `element` with a time of `value` in no unit of its own.
fn timed(element: &str, value: &str) -> String {
    format!(
        r#"<bpsim:ElementParameters elementRef="{element}"><bpsim:TimeParameters><bpsim:ProcessingTime><bpsim:NumericParameter value="{value}"/></bpsim:ProcessingTime></bpsim:TimeParameters></bpsim:ElementParameters>"#
    )
}

/// An entry of the role `element` with a selection.
fn role(element: &str, expression: &str) -> String {
    format!(
        r#"<bpsim:ElementParameters elementRef="{element}"><bpsim:ResourceParameters><bpsim:Selection><bpsim:ExpressionParameter value="{expression}"/></bpsim:Selection></bpsim:ResourceParameters></bpsim:ElementParameters>"#
    )
}

fn scenario(id: &str, unit: &str, entries: &[String]) -> String {
    format!(
        r#"<bpsim:Scenario id="{id}" name="{id}"><bpsim:ScenarioParameters seed="7" baseTimeUnit="{unit}"/>{}</bpsim:Scenario>"#,
        entries.concat()
    )
}

/// The shapes `ids` of page 0.
fn shapes(ids: &[u32]) -> BTreeSet<(u32, u32)> {
    ids.iter().map(|id| (0, *id)).collect()
}

/// A scenario `S1` that counts in minutes, with the shapes 2 and 4 of page 0, and an `S2` that holds only shape 4.
fn source() -> Simulation {
    let first = [timed("p0.s2", "60"), role("p0.s2.r1", "bpsim:getResource('r1',2)"), timed("p0.s4", "5"), timed("r1", "1")];
    of_scenarios(&(scenario("S1", "min", &first) + &scenario("S2", "hour", &[timed("p0.s4", "1")])))
}

#[test]
fn what_goes_holds_the_entries_of_the_shapes_alone_with_their_unit_and_no_setting_of_a_scenario() {
    let carried = source().of_shapes(&shapes(&[2]), "dc");
    let out = text(&carried);
    assert_eq!(carried.scenarios().len(), 1, "a scenario with no entry of the shapes is left out: {out}");
    assert_eq!(carried.elements_of("S1").collect::<Vec<_>>(), ["p0.s2", "p0.s2.r1"], "{out}");
    assert!(out.contains(r#"value="60" timeUnit="min""#), "{out}");
    assert!(out.contains(r#"<bpsim:ScenarioParameters baseTimeUnit="min"/>"#) && !out.contains("seed"), "{out}");
    assert_eq!(carried.resources_named().into_iter().collect::<Vec<_>>(), [1]);
    assert_eq!(source().of_shapes(&shapes(&[9]), "dc").scenarios().len(), 0);
    assert_eq!(text(&reopened(&carried)), out, "what goes is read again as it is");
}

#[test]
fn what_arrives_keeps_its_time_in_the_unit_of_the_scenario_it_goes_to() {
    let carried = source().of_shapes(&shapes(&[2]), "dc");
    let mut there = of_scenarios(&scenario("T", "hour", &[timed("p0.s9", "1")]));
    let to = |page, id| (page == 0 && id == 2).then_some((3, 8));
    let taken = there.take_in("T", &carried, "S1", &to, &|resource| (resource == 1).then_some(4)).unwrap();
    assert!(taken.changed && taken.left_out.is_empty(), "{taken:?}");
    let out = text(&there);
    assert_eq!(there.elements_of("T").collect::<Vec<_>>(), ["p0.s9", "p3.s8", "p3.s8.r4"], "{out}");
    assert!(out.contains(r#"value="60" timeUnit="min""#), "60 min stays 60 min: {out}");
    assert!(out.contains("bpsim:getResource('r4',2)"), "{out}");
    assert!(out.find("p0.s9").unwrap() < out.find("p3.s8").unwrap(), "after the last entry: {out}");
}

#[test]
fn an_any_need_loses_the_alternative_that_is_not_there_and_moves_to_the_first_that_is_left() {
    let entries = [role("p0.s2.r1", "bpsim:orResource([bpsim:getResource('r1',1),bpsim:getResource('r2',1)])")];
    let carried = of_scenarios(&scenario("S1", "min", &entries)).of_shapes(&shapes(&[2]), "dc");
    assert_eq!(carried.resources_named().into_iter().collect::<Vec<_>>(), [1, 2]);
    let same = |page, id| Some((page, id));
    let mut there = of_scenarios(&scenario("S1", "min", &[]));
    let taken = there.take_in("S1", &carried, "S1", &same, &|resource| (resource == 2).then_some(5)).unwrap();
    assert_eq!(taken.left_out.into_iter().collect::<Vec<_>>(), [1]);
    assert_eq!(there.elements_of("S1").collect::<Vec<_>>(), ["p0.s2.r5"]);
    assert!(text(&there).contains("bpsim:orResource([bpsim:getResource('r5',1)])"), "{}", text(&there));

    let mut none = of_scenarios(&scenario("S1", "min", &[]));
    let taken = none.take_in("S1", &carried, "S1", &same, &|_| None).unwrap();
    assert!(!taken.changed, "a need with no alternative left goes");
    assert_eq!(taken.left_out.into_iter().collect::<Vec<_>>(), [1, 2]);
    assert_eq!(none.elements_of("S1").count(), 0);
}

#[test]
fn an_entry_of_no_shape_that_came_is_dropped_and_a_scenario_that_is_not_there_refused() {
    let entries = [timed("p0.s2", "1"), timed("p0.s999", "1")];
    let carried = of_scenarios(&scenario("S1", "min", &entries));
    let mut there = of_scenarios(&scenario("S1", "min", &[]));
    there.take_in("S1", &carried, "S1", &|_, id| (id == 2).then_some((0, 7)), &|_| None).unwrap();
    assert_eq!(there.elements_of("S1").collect::<Vec<_>>(), ["p0.s7"]);
    let error = there.take_in("nobody", &carried, "S1", &|page, id| Some((page, id)), &|_| None).unwrap_err();
    assert!(matches!(error, Problem::NoScenario(_)), "{error}");
}
