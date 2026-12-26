//! Which of the values of a drawing a run has at each level, and what is said of those that nobody reads.

use diacraft_bpsim::Settings;
use diacraft_sim::{Distribution, How, Span, Timing, Trigger};
use diacraft_testkit::build::{DocBuilder, PageBuilder};

use super::*;
use crate::solutions::process::simulation::fixtures::{SEQUENCE, START, TASK, connector, element, graph};
use crate::solutions::process::simulation::model;
use crate::solutions::process::simulation::value::PageValues;

fn from_shape<T>(value: T) -> Option<Sourced<T>> {
    Some(Sourced { value, from: Source::Shape })
}

fn minutes(value: f64) -> Timing {
    Timing { draw: Distribution::Constant(value), unit: TimeUnit::Minute }
}

fn needs(of: &[(u32, u32)]) -> Needs {
    Needs { how: How::All, of: of.iter().map(|(resource, quantity)| Need { resource: ResourceId(*resource), quantity: *quantity }).collect() }
}

/// Every value that an element can have.
fn values() -> Values {
    Values {
        arrivals: from_shape(7),
        probability: from_shape(0.5),
        interval: from_shape(minutes(2.0)),
        time: from_shape(minutes(3.0)),
        cost: from_shape(4.0),
        needs: from_shape(needs(&[(30, 2)])),
        quantity: from_shape(5),
        unit_cost: from_shape(6.0),
    }
}

/// The number that a person sees and the name of each resource of the drawing.
fn resources() -> Vec<(u32, String)> {
    vec![(10, "Clerk".to_owned()), (30, "Van".to_owned())]
}

fn settings() -> Settings {
    let span = |value: f64| Some(Span { value, unit: TimeUnit::Hour });
    Settings {
        name: "Today".to_owned(),
        description: String::new(),
        author: String::new(),
        version: String::new(),
        level: Level::Resources,
        start: None,
        duration: span(8.0),
        time_unit: TimeUnit::Hour,
        currency: "USD".to_owned(),
        seed: -1,
        replications: 1,
        warm_up: span(1.0),
    }
}

/// The page 1 with a start event, a task and a flow between them, and every value of each.
fn all() -> (Vec<Page>, Resolved) {
    let on_page = graph(vec![element(1, START, "Order"), element(2, TASK, "Pack")], vec![connector(3, SEQUENCE, Some(0), Some(1))]);
    let page = PageValues { page: 1, takes: Vec::new(), elements: vec![values(), values()], flows: vec![from_shape(0.25)] };
    let resolved = Resolved {
        settings: Some(settings()),
        holds_results: false,
        pages: vec![page],
        resources: BTreeMap::from([(10, Values::default()), (30, values())]),
        unread: Vec::new(),
    };
    (vec![Page { graph: on_page, holds: vec![false; 2], content: vec![None; 2] }], resolved)
}

fn drawn(pages: &[Page]) -> Drawn {
    model::of(&DocBuilder::new().page(1, PageBuilder::new()).build(), pages).unwrap()
}

fn scenario(level: Level) -> Scenario {
    let (pages, resolved) = all();
    of(&resolved, &drawn(&pages), &resources(), level)
}

#[test]
fn at_the_first_level_a_run_has_arrivals_and_probabilities_and_nothing_else() {
    let scenario = scenario(Level::Validation);
    let node = NodeData { arrivals: Some(7), probability: Some(0.5), ..NodeData::default() };
    assert_eq!(scenario.nodes, [node.clone(), node]);
    assert_eq!(scenario.flows, [Some(0.25)]);
    assert_eq!((scenario.duration, scenario.warm_up), (None, None));
    assert!(scenario.resources.is_empty());
    assert_eq!((scenario.unit, scenario.seed), (TimeUnit::Hour, u64::MAX), "a seed below zero is its own 64 bits");
}

#[test]
fn at_the_second_level_the_times_are_there_too() {
    let scenario = scenario(Level::Time);
    let node = NodeData { arrivals: Some(7), probability: Some(0.5), interval: Some(minutes(2.0)), time: Some(minutes(3.0)), ..NodeData::default() };
    assert_eq!(scenario.nodes[1], node);
    let hours = |value: f64| Some(Span { value, unit: TimeUnit::Hour });
    assert_eq!((scenario.duration, scenario.warm_up), (hours(8.0), hours(1.0)));
    assert!(scenario.resources.is_empty());
}

#[test]
fn at_the_third_level_a_need_names_its_resource_by_the_place_in_the_list() {
    let scenario = scenario(Level::Resources);
    assert_eq!((scenario.nodes[1].fixed_cost, scenario.nodes[1].needs.clone()), (Some(4.0), Some(needs(&[(1, 2)]))));
    let resource = |name: &str, quantity: u32, fixed_cost: f64, unit_cost: f64| Resource { name: name.to_owned(), quantity, fixed_cost, unit_cost };
    assert_eq!(scenario.resources, [resource("Clerk", 1, 0.0, 0.0), resource("Van", 5, 4.0, 6.0)]);
}

#[test]
fn an_event_that_waits_has_its_interval_as_its_time() {
    let places = BTreeMap::new();
    for kind in [Kind::Catch(Trigger::Timer), Kind::Boundary { on: diacraft_sim::NodeId(0), trigger: Trigger::Timer, interrupts: true }] {
        let data = node_data(&kind, &values(), &places, Level::Time);
        assert_eq!((data.interval, data.time), (None, Some(minutes(2.0))), "{kind:?}");
        assert_eq!(node_data(&kind, &values(), &places, Level::Validation).time, None, "{kind:?}");
    }
}

#[test]
fn a_need_of_nothing_and_a_need_of_what_is_not_in_the_list_are_no_needs() {
    let places = BTreeMap::from([(10, ResourceId(0)), (30, ResourceId(1))]);
    assert_eq!(needed(&needs(&[(10, 0), (30, 2)]), &places), Some(needs(&[(1, 2)])));
    assert_eq!(needed(&needs(&[(10, 0)]), &places), None);
    assert_eq!(needed(&needs(&[(99, 1)]), &places), None);
    assert_eq!(needed(&needs(&[]), &places), None);
}

#[test]
fn a_value_that_only_its_default_gives_is_left_open() {
    assert_eq!(given(Some(&Sourced { value: 1, from: Source::Default })), None);
    for from in [Source::Scenario, Source::Inherited, Source::Shape] {
        assert_eq!(given(Some(&Sourced { value: 1, from })), Some(1), "{from:?}");
    }
    assert_eq!(given::<u32>(None), None);
}

#[test]
fn without_a_scenario_a_run_counts_minutes_from_the_first_seed_and_has_no_end_of_its_own() {
    let (pages, resolved) = all();
    let scenario = of(&Resolved { settings: None, ..resolved }, &drawn(&pages), &resources(), Level::Resources);
    assert_eq!((scenario.unit, scenario.seed, scenario.duration, scenario.warm_up), (TimeUnit::Minute, 1, None, None));
    assert_eq!(scenario.nodes[0].arrivals, Some(7), "the shapes have their values all the same");
}

fn unread(at: Place, parameter: &str) -> Unread {
    let (page, shape, resource) = match at {
        Place::Shape { page, id } => (Some(page), Some(id), None),
        Place::Resource(number) => (None, None, Some(number)),
    };
    Unread { page, shape, resource, parameter: parameter.to_owned(), what: "Not used.".to_owned() }
}

/// The words of the notes at `level` when `unread` is what nobody reads.
fn noted(unread: Vec<Unread>, level: Level) -> Vec<String> {
    let (pages, resolved) = all();
    let resolved = Resolved { unread, ..resolved };
    notes(&resolved, &drawn(&pages), &pages, &resources(), level).into_iter().map(|note| note.words).collect()
}

#[test]
fn a_value_that_nobody_reads_is_told_from_the_level_on_that_would_read_it() {
    let task = Place::Shape { page: 1, id: 2 };
    let all = || vec![unread(task, "Probability"), unread(task, "ProcessingTime"), unread(Place::Resource(30), "UnitCost")];
    let [chance, time, cost] =
        ["Pack, probability: Not used.", "Pack, processing time: Not used.", "Van, cost per time unit: Not used."].map(str::to_owned);
    assert_eq!(noted(all(), Level::Validation), std::slice::from_ref(&chance));
    assert_eq!(noted(all(), Level::Time), [chance.clone(), time.clone()]);
    assert_eq!(noted(all(), Level::Resources), [chance, time, cost]);
}

#[test]
fn a_note_is_told_once_and_one_of_what_is_not_in_the_run_not_at_all() {
    let (task, flow) = (Place::Shape { page: 1, id: 2 }, Place::Shape { page: 1, id: 3 });
    let elsewhere = [Place::Shape { page: 2, id: 2 }, Place::Shape { page: 1, id: 99 }, Place::Resource(99)];
    let mut all = vec![unread(task, "Probability"), unread(task, "Probability"), unread(flow, "Probability")];
    all.extend(elsewhere.map(|at| unread(at, "Probability")));
    let nowhere = Unread { page: None, ..unread(task, "Probability") };
    all.push(nowhere);
    assert_eq!(noted(all, Level::Resources), ["Pack, probability: Not used.", "A flow without a name, probability: Not used."]);
}

#[test]
fn there_are_at_most_a_thousand_notes() {
    let all = (0..3_000).map(|at| Unread { what: format!("Fault {at}."), ..unread(Place::Resource(10), "Quantity") }).collect();
    assert_eq!(noted(all, Level::Resources).len(), 1_000);
}

#[test]
fn each_parameter_belongs_to_a_level() {
    for (level, parameters) in [
        (Level::Validation, ["TriggerCount", "Probability", "SomethingElse"]),
        (Level::Time, ["InterTriggerTimer", "ProcessingTime", "WaitTime"]),
        (Level::Resources, ["Selection", "FixedCost", "UnitCost"]),
    ] {
        for parameter in parameters {
            assert_eq!(level_of(parameter), level, "{parameter}");
        }
    }
}
