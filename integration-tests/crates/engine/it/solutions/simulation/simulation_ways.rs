//! What a shape takes, as `simulation.values` names it, and the ways out of a gateway as the window lists them.

use diacraft_engine::simulation::{Gateway, Level, Way, WayTo, gateway_ways};
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::run;
use crate::support::simulation_drawing::{join, process, values_of};

#[test]
fn each_answer_names_the_values_that_the_shape_takes_in_their_order() {
    let mut p = process();
    let takes = |s: &mut diacraft_engine::Session, id: u32| values_of(s, "S1", id)["takes"].clone();
    run(&mut p.s, "simulation.scenario_add", json!({}));
    assert_eq!(takes(&mut p.s, p.start), json!(["arrivals", "interval"]));
    assert_eq!(takes(&mut p.s, p.task), json!(["time", "cost", "needs"]));
    assert_eq!(takes(&mut p.s, p.out), json!(["probability"]));
    assert_eq!(takes(&mut p.s, p.end), json!([]));
    let resources = run(&mut p.s, "simulation.values", json!({"scenario": "S1", "resource": 1}))["values"][0]["takes"].clone();
    assert_eq!(resources, json!(["cost", "quantity", "unit_cost"]));
}

#[test]
fn a_gateway_lists_its_ways_with_the_flows_words_and_where_they_lead() {
    let mut p = process();
    let split = drop_shape(&mut p.s, "bpmn.gateway", 3.5, 3.0);
    let other = drop_shape(&mut p.s, "bpmn.task", 6.0, 3.0);
    join(&mut p.s, p.task, split);
    let (first, second) = (join(&mut p.s, split, other), join(&mut p.s, split, p.end));
    run(&mut p.s, "shape.set_text", json!({"id": first, "text": "Yes"}));
    run(&mut p.s, "shape.set_text", json!({"id": other, "text": "Check"}));
    let found = gateway_ways(doc(&p.s), 1, split, None, Level::Validation).unwrap();
    assert_eq!(found.gateway, Gateway::Exclusive);
    assert!(!found.races);
    let way = |flow: u32, label: &str, to: &str, to_kind: WayTo| Way { flow, label: label.to_owned(), to: to.to_owned(), to_kind };
    assert_eq!(found.ways, [way(first, "Yes", "Check", WayTo::Task), way(second, "", "", WayTo::Event)]);
    assert!(gateway_ways(doc(&p.s), 1, p.task, None, Level::Validation).is_none(), "a task is no gateway");
}

#[test]
fn the_events_after_an_event_gateway_race_from_the_second_level_when_each_has_a_time() {
    let mut p = process();
    let split = drop_shape(&mut p.s, "bpmn.gateway", 3.5, 3.0);
    run(&mut p.s, "shapedata.set", json!({"id": split, "row": "BpmnExclusiveType", "value": "Event"}));
    join(&mut p.s, p.task, split);
    let events: Vec<u32> = [5.0, 7.0]
        .into_iter()
        .map(|x| {
            let event = drop_shape(&mut p.s, "bpmn.intermediate-event", x, 2.0);
            run(&mut p.s, "shapedata.set", json!({"id": event, "row": "BpmnTriggerOrResult", "value": "Timer"}));
            join(&mut p.s, split, event);
            join(&mut p.s, event, p.end);
            event
        })
        .collect();
    let raced = |s: &diacraft_engine::Session, level: Level| gateway_ways(doc(s), 1, split, Some("S1"), level).unwrap().races;
    run(&mut p.s, "simulation.scenario_add", json!({}));
    assert!(!raced(&p.s, Level::Time), "neither event has a time");
    let time: Json = json!({"constant": 5.0, "unit": "min"});
    run(&mut p.s, "simulation.set", json!({"ids": events, "interval": time}));
    assert!(raced(&p.s, Level::Time));
    assert!(!raced(&p.s, Level::Validation), "the first level never has a race");
}
