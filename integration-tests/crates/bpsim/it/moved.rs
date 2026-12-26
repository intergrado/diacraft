//! The data of a file in the names of the drawing.

use diacraft_bpsim::{Activity, Asker, Fate, Need, Needs, Origin, Simulation, Why};
use diacraft_sim::How;

use super::support::{BPSIM, of_scenarios, reopened, text};

/// The task `t` of a file whose performer `perf` is Clerk. It is the shape 2 of the page 1, and `more` stands beside the performer.
fn task(more: &[(Asker, &str)]) -> Activity {
    let own = [(Asker::Activity, "t"), (Asker::Role(Some(1)), "perf")];
    let askers = own.iter().chain(more).map(|(asker, name)| (*asker, vec![(*name).to_owned()])).collect();
    Activity { shapes: vec![(1, 2)], responsible: vec![1], askers }
}

/// The resources of the file: `c` Clerk and `f` Finance, which a selection may name by either.
fn resource(name: &str) -> Option<u32> {
    match name {
        "c" | "Clerk" => Some(1),
        "f" | "Finance" => Some(2),
        _ => None,
    }
}

/// The drawing's name of an element of the file.
fn key(element: &str) -> Fate {
    match element {
        "t" => Fate::To(vec!["p1.s2".to_owned()]),
        "perf" => Fate::To(vec!["p1.s2.r1".to_owned()]),
        "other" => Fate::To(vec!["p1.s2.r2".to_owned()]),
        _ => Fate::Drop,
    }
}

/// The simulation with `scenarios` once its names are those of the drawing.
fn moved(scenarios: &str, activity: &Activity) -> Simulation {
    let mut simulation = of_scenarios(scenarios);
    let strange = simulation.move_in(std::slice::from_ref(activity), &resource, key).unwrap();
    assert!(strange.is_empty(), "{strange:?}");
    assert_eq!(reopened(&simulation), simulation, "the drawing that is saved opens with it");
    simulation
}

/// The entry of `element` that asks for `selection`.
fn asks(element: &str, selection: &str) -> String {
    format!(
        r#"<bpsim:ElementParameters elementRef="{element}"><bpsim:ResourceParameters><bpsim:Selection><bpsim:ExpressionParameter value="{selection}"/></bpsim:Selection></bpsim:ResourceParameters></bpsim:ElementParameters>"#
    )
}

/// The scenario `id` with `attributes` and `entries`.
fn scenario(id: &str, attributes: &str, entries: &str) -> String {
    format!(r#"<bpsim:Scenario id="{id}"{attributes}>{entries}</bpsim:Scenario>"#)
}

/// What the drawing holds with these scenarios.
fn drawn(scenarios: &str) -> String {
    format!("<bpsim:BPSimData {BPSIM}>{scenarios}</bpsim:BPSimData>")
}

/// What the task needs in the scenario `id`, where all of it is read.
fn needs(simulation: &Simulation, id: &str) -> Needs {
    let needed = simulation.needs(id, (1, 2), &[1]);
    assert_eq!(needed.unread, None);
    needed.needs
}

fn all(of: &[(u32, u32)]) -> Needs {
    Needs { how: How::All, of: of.iter().map(|(resource, quantity)| Need { resource: *resource, quantity: *quantity }).collect() }
}

#[test]
fn a_role_that_asks_for_another_resource_no_longer_asks_for_its_own() {
    let simulation = moved(&scenario("S", r#" modified="2026-01-05T08:00:00Z""#, &asks("perf", "bpsim:getResource('Finance',2)")), &task(&[]));
    let entries = format!("{}{}", asks("p1.s2.r2", "bpsim:getResource('r2',2)"), asks("p1.s2.r1", "bpsim:getResource('r1',0)"));
    // It says the same as the file, so the date of the last change is still true.
    assert_eq!(text(&simulation), drawn(&scenario("S", r#" modified="2026-01-05T08:00:00Z""#, &entries)));
    assert_eq!(needs(&simulation, "S"), all(&[(2, 2)]));
}

#[test]
fn a_selection_that_says_what_responsible_does_is_not_written() {
    let simulation = moved(&scenario("S", "", &asks("perf", "bpsim:getResource('c',1)")), &task(&[]));
    assert_eq!(text(&simulation), drawn(r#"<bpsim:Scenario id="S"/>"#));
    assert_eq!(needs(&simulation, "S"), all(&[(1, 1)]));
}

#[test]
fn a_selection_on_the_activity_itself_stands_for_all_that_responsible_asks_for() {
    let simulation = moved(&scenario("S", "", &asks("t", "bpsim:getResource('c',3)")), &task(&[]));
    assert_eq!(needs(&simulation, "S"), all(&[(1, 3)]));
    // The other values of the activity stay where they are.
    let time = "<bpsim:TimeParameters><bpsim:ProcessingTime><bpsim:NumericParameter value=\"5\"/></bpsim:ProcessingTime></bpsim:TimeParameters>";
    let entry = asks("t", "getResource('f',1)").replace("<bpsim:ResourceParameters>", &format!("{time}<bpsim:ResourceParameters>"));
    let simulation = moved(&scenario("S", "", &entry), &task(&[]));
    let kept = format!(r#"<bpsim:ElementParameters elementRef="p1.s2">{time}</bpsim:ElementParameters>"#);
    let entries = format!("{kept}{}{}", asks("p1.s2.r2", "bpsim:getResource('r2',1)"), asks("p1.s2.r1", "bpsim:getResource('r1',0)"));
    assert_eq!(text(&simulation), drawn(&scenario("S", "", &entries)));
}

#[test]
fn what_several_roles_ask_for_is_asked_for_together() {
    let entries = format!("{}{}", asks("perf", "bpsim:getResource('c',2)"), asks("free", "bpsim:getResource('c',1)"));
    let simulation = moved(&scenario("S", "", &entries), &task(&[(Asker::Role(None), "free")]));
    assert_eq!(needs(&simulation, "S"), all(&[(1, 3)]));
    // The other role says nothing of Clerk, so Clerk is needed as Responsible says.
    let simulation = moved(&scenario("S", "", &asks("other", "bpsim:getResource('f',2)")), &task(&[(Asker::Role(Some(2)), "other")]));
    assert_eq!(needs(&simulation, "S"), all(&[(1, 1), (2, 2)]));
}

#[test]
fn alternatives_stand_on_the_first_of_them() {
    let simulation =
        moved(&scenario("S", "", &asks("perf", "bpsim:orResource([bpsim:getResource('f',1),bpsim:getResource('Clerk',2)])")), &task(&[]));
    let entries = format!(
        "{}{}",
        asks("p1.s2.r2", "bpsim:orResource([bpsim:getResource('r2',1),bpsim:getResource('r1',2)])"),
        asks("p1.s2.r1", "bpsim:getResource('r1',0)")
    );
    assert_eq!(text(&simulation), drawn(&scenario("S", "", &entries)));
    let of = vec![Need { resource: 2, quantity: 1 }, Need { resource: 1, quantity: 2 }];
    assert_eq!(needs(&simulation, "S"), Needs { how: How::Any, of });
}

#[test]
fn a_mixture_and_an_expression_of_another_form_stay_and_are_not_read() {
    let any = "bpsim:orResource([bpsim:getResource('c',1),bpsim:getResource('f',1)])";
    let entries = format!("{}{}", asks("perf", any), asks("other", "bpsim:getResource('f',2)"));
    let simulation = moved(&scenario("S", "", &entries), &task(&[(Asker::Role(Some(2)), "other")]));
    let kept = format!("{}{}", asks("p1.s2.r1", &any.replace("'c'", "'r1'").replace("'f'", "'r2'")), asks("p1.s2.r2", "bpsim:getResource('r2',2)"));
    assert_eq!(text(&simulation), drawn(&scenario("S", "", &kept)));
    let unread: Vec<(String, Why)> = simulation.unread("S").into_iter().map(|unread| (unread.element, unread.why)).collect();
    assert_eq!(unread, [("p1.s2.r1".to_owned(), Why::Mixed), ("p1.s2.r2".to_owned(), Why::Mixed)]);
    for selection in ["bpsim:getResourceByRoles('clerk')", "bpsim:getResource('Nobody',1)"] {
        let simulation = moved(&scenario("S", "", &asks("perf", selection)), &task(&[]));
        assert_eq!(text(&simulation), drawn(&scenario("S", "", &asks("p1.s2.r1", selection))));
        assert_eq!(simulation.unread("S").len(), 1, "{selection}");
    }
}

#[test]
fn a_scenario_says_how_its_needs_differ_from_those_it_inherits() {
    let child = scenario("B", r#" inherits="A""#, &asks("other", "bpsim:getResource('f',1)"));
    let parent = scenario("A", "", &asks("perf", "bpsim:getResource('c',2)"));
    // The one that inherits stands first in the file.
    let simulation = moved(&format!("{child}{parent}"), &task(&[(Asker::Role(Some(2)), "other")]));
    assert_eq!(needs(&simulation, "A"), all(&[(1, 2)]));
    assert_eq!(needs(&simulation, "B"), all(&[(1, 2), (2, 1)]));
    assert_eq!(simulation.elements_of("B").collect::<Vec<_>>(), ["p1.s2.r2"]);
    assert_eq!(simulation.needs("B", (1, 2), &[1]).from, Some(Origin::Own));
}

#[test]
fn an_activity_on_two_pages_needs_the_same_on_both() {
    let activity = Activity { shapes: vec![(1, 2), (2, 8)], ..task(&[]) };
    let simulation = moved(&scenario("S", "", &asks("perf", "bpsim:getResource('c',2)")), &activity);
    let entries = format!("{}{}", asks("p1.s2.r1", "bpsim:getResource('r1',2)"), asks("p2.s8.r1", "bpsim:getResource('r1',2)"));
    assert_eq!(text(&simulation), drawn(&scenario("S", "", &entries)));
}

/// `r5` names no resource of the file. In the drawing it would be the fifth resource.
#[test]
fn a_name_that_would_be_another_resource_of_the_drawing_goes() {
    let mut simulation = of_scenarios(&scenario("S", "", &asks("perf", "bpsim:orResource([bpsim:getResource('r5',1),bpsim:getResource('c',2)])")));
    let strange = simulation.move_in(&[task(&[])], &resource, key).unwrap();
    assert_eq!(strange.into_iter().collect::<Vec<_>>(), ["r5"]);
    assert_eq!(text(&simulation), drawn(&scenario("S", "", &asks("p1.s2.r1", "bpsim:orResource([bpsim:getResource('r1',2)])"))));
}

#[test]
fn the_results_of_a_run_stay_as_they_are_under_their_new_names() {
    let results = |element: &str, name: &str| scenario("R", r#" result="S""#, &asks(element, &format!("bpsim:getResource('{name}',2)")));
    let simulation = moved(&results("perf", "f"), &task(&[]));
    assert_eq!(text(&simulation), drawn(&results("p1.s2.r1", "r2")));
}

#[test]
fn an_entry_of_what_is_not_drawn_goes() {
    let entries = format!("{}{}", asks("perf", "bpsim:getResource('c',2)"), asks("gone", "bpsim:getResource('c',2)"));
    let mut simulation = of_scenarios(&scenario("S", "", &entries));
    let mut asked = Vec::new();
    let activity = Activity { shapes: Vec::new(), ..task(&[]) };
    let fate = |element: &str| {
        asked.push(element.to_owned());
        Fate::Drop
    };
    simulation.move_in(&[activity], &resource, fate).unwrap();
    assert_eq!(asked, ["perf", "gone"], "the caller hears of every entry that goes");
    assert_eq!(text(&simulation), drawn(r#"<bpsim:Scenario id="S"/>"#));
}
