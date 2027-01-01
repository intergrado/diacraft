//! Which page a run starts from when none is named, and the words of a run that there is not.

use diacraft_sim::{Finding, FindingKind, Model, NodeData, Place, Scenario, TimeUnit};

use super::*;

/// A finding with the words `Fault <number>.`
fn finding(weight: Weight, number: usize) -> Finding {
    Finding { weight, at: Place::Model, kind: FindingKind::NoStart, words: format!("Fault {number}.") }
}

/// The refusal of a run that `count` findings stop, with one before them that only warns.
fn refused(count: usize) -> String {
    let stops = (1..=count).map(|number| finding(Weight::Stops, number));
    not_run(NotRun::Stopped([finding(Weight::Warns, 0)].into_iter().chain(stops).collect())).to_string()
}

#[test]
fn a_run_that_is_stopped_says_the_first_three_faults_and_how_many_more_there_are() {
    assert!(refused(1).ends_with("Fault 1."), "{}", refused(1));
    assert!(refused(3).ends_with("Fault 1. Fault 2. Fault 3."), "{}", refused(3));
    assert!(refused(5).ends_with("Fault 1. Fault 2. Fault 3. And 2 more: simulation.check lists them all."), "{}", refused(5));
    assert!(!refused(1).contains("Fault 0."), "what only warns stops nothing");
}

#[test]
fn a_model_that_is_refused_says_why() {
    let scenario = Scenario {
        unit: TimeUnit::Minute,
        duration: None,
        warm_up: None,
        seed: 1,
        nodes: vec![NodeData::default()],
        flows: Vec::new(),
        resources: Vec::new(),
    };
    let why = Run::new(Model::default(), scenario, Level::Validation).unwrap_err();
    let NotRun::Refused(refusal) = &why else { panic!("{why:?}") };
    let words = refusal.to_string();
    assert!(!words.is_empty() && not_run(why.clone()).to_string().ends_with(&words));
}

#[test]
fn a_run_starts_from_the_first_page_with_a_start_event() {
    let mut s = Session::isolated();
    let mut run = |command: &str, params: Value| s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"));
    run("file.new", json!({}));
    for name in ["Pack", "Order"] {
        run("page.add", json!({"name": name}));
    }
    let pages: Vec<u32> = s.document().unwrap().numbered_pages().map(|page| page.id).collect();
    assert_eq!(first_with_start(s.document().unwrap()), None);
    for (page, master) in [(pages[0], "bpmn.task"), (pages[2], "bpmn.start-event")] {
        s.execute("shape.drop", &json!({"master": master, "stencil": "bpmn", "page": page, "x": 3.0, "y": 3.0})).unwrap();
    }
    assert_eq!(first_with_start(s.document().unwrap()), Some(pages[2]));
    s.execute("shape.drop", &json!({"master": "bpmn.start-event", "stencil": "bpmn", "page": pages[1], "x": 3.0, "y": 3.0})).unwrap();
    assert_eq!(first_with_start(s.document().unwrap()), Some(pages[1]));
}
