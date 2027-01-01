//! What another program wrote stays when a value is edited, a unit changes or a scenario is copied.
//!
//! An element in a parameter that is none of BPSim's values is no value of DiaCraft's: a vendor extension, or what a later version of BPSim adds.

use diacraft_bpsim::{Changes, Fate, Name, Need, Needs, Simulation, Value, Why};
use diacraft_sim::{Distribution, How, Level, Span, TimeUnit, Timing};
use proptest::prelude::*;

use crate::support::{BPSIM, entry, of_entries, reopened, simulation, text};

/// Another program's extension with two comments in it.
const EXTENSION: &str = r#"<bpsim:VendorExtension name="acme"><!--why--><!--who--></bpsim:VendorExtension>"#;

/// How many places of [`drawing`] another program may have written into.
const PLACES: usize = 28;

/// How many edits [`make`] chooses from.
const EDITS: usize = 28;

/// The scenario `S1` in minutes, with the entry of `element` whose parameter holds `inside`.
fn one(element: &str, group: &str, parameter: &str, inside: &str) -> Simulation {
    of_entries("min", &entry(element, group, parameter, inside))
}

#[test]
fn a_value_that_is_set_leaves_the_extension_in_its_parameter() {
    let mut simulation = one("p0.s1", "ControlParameters", "TriggerCount", EXTENSION);
    assert_eq!(simulation.set("S1", "p0.s1", &Value::Arrivals(4)), Ok(true));
    let after = format!(r#"{EXTENSION}<bpsim:NumericParameter value="4"/>"#);
    assert_eq!(text(&simulation), text(&one("p0.s1", "ControlParameters", "TriggerCount", &after)));
    assert_eq!(simulation.value("S1", "p0.s1", Name::Arrivals).unwrap().value, Value::Arrivals(4));
    assert_eq!(reopened(&simulation), simulation);
}

#[test]
fn a_value_that_is_cleared_leaves_what_is_no_value_beside_it() {
    let with = format!(r#"{EXTENSION}<bpsim:NumericParameter value="4"/>"#);
    let mut simulation = one("p0.s1", "ControlParameters", "TriggerCount", &with);
    assert_eq!(simulation.clear("S1", "p0.s1", Name::Arrivals), Ok(true));
    assert_eq!(text(&simulation), text(&one("p0.s1", "ControlParameters", "TriggerCount", EXTENSION)));
    // With nothing but the extension there is no value to take out.
    let mut simulation = one("p0.s1", "ControlParameters", "TriggerCount", EXTENSION);
    let before = text(&simulation);
    assert_eq!(simulation.clear("S1", "p0.s1", Name::Arrivals), Ok(false));
    assert_eq!(text(&simulation), before);
}

#[test]
fn needs_that_are_set_leave_what_is_no_value_in_the_selection() {
    let mut simulation = one("p0.s2.r1", "ResourceParameters", "Selection", EXTENSION);
    let needs = Needs { how: How::All, of: vec![Need { resource: 1, quantity: 2 }] };
    assert_eq!(simulation.set_needs("S1", (0, 2), Some(&needs), &[1]), Ok(true));
    assert!(text(&simulation).contains(EXTENSION), "{}", text(&simulation));
    assert_eq!(simulation.needs("S1", (0, 2), &[1]).needs, needs);
}

#[test]
fn a_time_of_the_scenario_that_is_set_or_taken_out_leaves_what_is_no_value() {
    let parameters = |inside: &str| {
        format!(r#"<bpsim:ScenarioParameters baseTimeUnit="min"><bpsim:Duration>{inside}</bpsim:Duration></bpsim:ScenarioParameters>"#)
    };
    let scenario = |inside: &str| {
        simulation(&format!(r#"<bpsim:BPSimData {BPSIM}><bpsim:Scenario id="S1">{}</bpsim:Scenario></bpsim:BPSimData>"#, parameters(inside)))
    };
    let hour = Span { value: 1.0, unit: TimeUnit::Hour };
    let mut edited = scenario(EXTENSION);
    edited.set_settings("S1", &Changes { duration: Some(Some(hour)), ..Changes::default() }).unwrap();
    assert!(text(&edited).contains(EXTENSION), "{}", text(&edited));
    assert_eq!(edited.settings("S1").unwrap().duration, Some(hour));
    edited.set_settings("S1", &Changes { duration: Some(None), ..Changes::default() }).unwrap();
    assert!(text(&edited).contains(EXTENSION), "{}", text(&edited));
    assert_eq!(edited.settings("S1").unwrap().duration, None);
}

#[test]
fn a_new_unit_changes_no_number_in_what_is_no_value() {
    let later = r#"<bpsim:Later><bpsim:NumericParameter value="6"/></bpsim:Later>"#;
    let mut simulation = one("r1", "CostParameters", "UnitCost", &format!(r#"{later}<bpsim:NumericParameter value="6"/>"#));
    simulation.set_settings("S1", &Changes { time_unit: Some(TimeUnit::Hour), ..Changes::default() }).unwrap();
    let written = text(&simulation);
    assert!(written.contains(later), "{written}");
    assert_eq!(simulation.value("S1", "r1", Name::UnitCost).unwrap().value, Value::UnitCost(360.0));
}

/// Data in the default namespace, where the prefix `bpsim` stands for another one: what an edit adds stands in the scenario, in the namespace of the data.
#[test]
fn a_value_set_in_data_of_the_default_namespace_stands_in_its_scenario() {
    let data = |more: &str| {
        simulation(&format!(
            r#"<BPSimData xmlns="http://www.bpsim.org/schemas/2.0" xmlns:bpsim="urn:other"><Scenario id="S1"><ElementParameters elementRef="p0.s2.r1"><ResourceParameters><Selection><ExpressionParameter value="getResource('r1',1)"/></Selection></ResourceParameters></ElementParameters>{more}</Scenario></BPSimData>"#
        ))
    };
    let mut edited = data("");
    assert_eq!(edited.set("S1", "p0.s1", &Value::Arrivals(0)), Ok(true));
    let entry = r#"<ElementParameters elementRef="p0.s1"><ControlParameters><TriggerCount><NumericParameter value="0"/></TriggerCount></ControlParameters></ElementParameters>"#;
    assert_eq!(text(&edited), text(&data(entry)));
    assert_eq!(reopened(&edited), edited);
}

/// A later version's element before a value does not stand in its place. It is named as kept and not read.
#[test]
fn an_element_of_a_later_version_does_not_hide_the_value_after_it() {
    let simulation = one("p0.s2", "TimeParameters", "ProcessingTime", r#"<bpsim:Later/><bpsim:NumericParameter value="5"/>"#);
    let timing = Timing { draw: Distribution::Constant(5.0), unit: TimeUnit::Minute };
    assert_eq!(simulation.value("S1", "p0.s2", Name::Time).map(|found| found.value), Some(Value::Time(timing)));
    let unread: Vec<(String, Why)> = simulation.unread("S1").into_iter().map(|unread| (unread.parameter, unread.why)).collect();
    assert_eq!(unread, [("ProcessingTime".to_owned(), Why::Kind)]);
}

/// What another program writes at the place `at`, and the word in it that must stay. A choice of 0 is nothing.
fn written(choice: usize, at: usize) -> (String, Option<String>) {
    let word = format!("zz{at:02}zz");
    let markup = match choice {
        1 => format!("<!--{word}-->"),
        2 => format!(r#"<a:{word} xmlns:a="urn:acme"/>"#),
        3 => format!("<bpsim:{word}/>"),
        4 => format!(r#"<bpsim:VendorExtension name="acme"><!--{word}--></bpsim:VendorExtension>"#),
        5 => format!(r#"<bpsim:{word}><bpsim:NumericParameter value="6"/></bpsim:{word}>"#),
        _ => return (String::new(), None),
    };
    (markup, Some(word))
}

/// A drawing with two scenarios and an entry of each kind, with what another program wrote at every place, and the words of that.
fn drawing(choices: &[usize]) -> (Simulation, Vec<String>) {
    let mut words = Vec::new();
    let mut place = 0;
    let mut here = || {
        let (markup, word) = written(choices.get(place).copied().unwrap_or(0), place);
        words.extend(word);
        place += 1;
        markup
    };
    let parameters = format!(
        r#"<bpsim:ScenarioParameters baseTimeUnit="min">{}<bpsim:Duration>{}<bpsim:NumericParameter value="90"/>{}</bpsim:Duration>{}</bpsim:ScenarioParameters>"#,
        here(),
        here(),
        here(),
        here()
    );
    let start = format!(
        r#"<bpsim:ElementParameters elementRef="p0.s1">{}<bpsim:ControlParameters>{}<bpsim:TriggerCount>{}<bpsim:NumericParameter value="2"/>{}</bpsim:TriggerCount>{}<bpsim:InterTriggerTimer>{}</bpsim:InterTriggerTimer></bpsim:ControlParameters>{}</bpsim:ElementParameters>"#,
        here(),
        here(),
        here(),
        here(),
        here(),
        here(),
        here()
    );
    let task = format!(
        r#"<bpsim:ElementParameters elementRef="p0.s2"><bpsim:TimeParameters>{}<bpsim:ProcessingTime>{}</bpsim:ProcessingTime></bpsim:TimeParameters><bpsim:CostParameters>{}<bpsim:FixedCost>{}<bpsim:NumericParameter value="3"/></bpsim:FixedCost></bpsim:CostParameters></bpsim:ElementParameters>"#,
        here(),
        here(),
        here(),
        here()
    );
    let resource = format!(
        r#"<bpsim:ElementParameters elementRef="r1"><bpsim:ResourceParameters><bpsim:Availability><bpsim:BooleanParameter value="false"/>{}</bpsim:Availability><bpsim:Quantity>{}<bpsim:NumericParameter value="1"/></bpsim:Quantity></bpsim:ResourceParameters><bpsim:CostParameters><bpsim:UnitCost>{}<bpsim:FloatingParameter value="0.5"/></bpsim:UnitCost></bpsim:CostParameters></bpsim:ElementParameters>"#,
        here(),
        here(),
        here()
    );
    let role = format!(
        r#"<bpsim:ElementParameters elementRef="p0.s2.r1"><bpsim:ResourceParameters><bpsim:Selection>{}<bpsim:ExpressionParameter value="getResource('r1',1)"/></bpsim:Selection></bpsim:ResourceParameters></bpsim:ElementParameters>"#,
        here()
    );
    let first = format!(r#"<bpsim:Scenario id="S1">{}{parameters}{}{start}{task}{resource}{role}{}</bpsim:Scenario>"#, here(), here(), here());
    let inside = format!(
        r#"{}<bpsim:BPSimData {BPSIM}>{}{first}{}<bpsim:Scenario id="S2" inherits="S1">{}</bpsim:Scenario>{}</bpsim:BPSimData>{}"#,
        here(),
        here(),
        here(),
        here(),
        here(),
        here()
    );
    assert!(place <= PLACES, "{place} places");
    (simulation(&inside), words)
}

/// One of the edits, chosen by `edit`. A refused one changes nothing.
fn make(simulation: &mut Simulation, edit: usize) {
    match edit {
        0..=6 => set_one(simulation, edit),
        7..=14 => clear_one(simulation, edit - 7),
        15..=19 => settings_one(simulation, edit - 15),
        20..=22 => needs_one(simulation, edit - 20),
        23 => {
            // A copy of the scenario that inherits, which then goes again: what stands in the two it was made from stays.
            if let Ok(copy) = simulation.add_scenario(None, Some("S2")) {
                simulation.delete_scenario(&copy).ok();
            }
        }
        24 => drop(simulation.add_scenario(None, Some("S1"))),
        25 => {
            let fate = |name: &str| if name == "p0.s2" { Fate::Also(vec!["p0.s9".into()]) } else { Fate::Keep };
            simulation.rewrite(fate, |name| Some(name.to_owned())).ok();
        }
        _ => {
            let fate = |name: &str| if name == "p0.s2" { Fate::To(vec!["p0.s8".into()]) } else { Fate::Keep };
            simulation.rewrite(fate, |name| Some(if name == "r1" { "r7".to_owned() } else { name.to_owned() })).ok();
        }
    }
}

fn set_one(simulation: &mut Simulation, choice: usize) {
    let minutes = Timing { draw: Distribution::Constant(4.0), unit: TimeUnit::Minute };
    let values = [
        ("p0.s1", Value::Arrivals(7)),
        ("p0.s1", Value::Interval(minutes.clone())),
        ("p0.s2", Value::Time(minutes)),
        ("p0.s2", Value::Cost(8.0)),
        ("p7", Value::Probability(0.5)),
        ("r1", Value::Quantity(3)),
        ("r1", Value::UnitCost(2.0)),
    ];
    if let Some((element, value)) = values.get(choice) {
        simulation.set("S1", element, value).ok();
    }
}

fn clear_one(simulation: &mut Simulation, choice: usize) {
    let elements = ["p0.s1", "p0.s1", "p0.s1", "p0.s2", "p0.s2", "p0.s2.r1", "r1", "r1"];
    if let (Some(element), Some(name)) = (elements.get(choice), Name::ALL.get(choice)) {
        simulation.clear("S1", element, *name).ok();
    }
}

fn settings_one(simulation: &mut Simulation, choice: usize) {
    let hour = Span { value: 1.0, unit: TimeUnit::Hour };
    let settings = [
        Changes { time_unit: Some(TimeUnit::Hour), ..Changes::default() },
        Changes { time_unit: Some(TimeUnit::Day), ..Changes::default() },
        Changes { duration: Some(Some(hour)), warm_up: Some(None), ..Changes::default() },
        Changes { duration: Some(None), warm_up: Some(Some(hour)), ..Changes::default() },
        Changes { name: Some("New".into()), level: Some(Level::Time), ..Changes::default() },
    ];
    if let Some(changes) = settings.get(choice) {
        simulation.set_settings("S1", changes).ok();
    }
}

fn needs_one(simulation: &mut Simulation, choice: usize) {
    let needs = |how, of: &[(u32, u32)]| {
        Some(Needs { how, of: of.iter().map(|(resource, quantity)| Need { resource: *resource, quantity: *quantity }).collect() })
    };
    let wanted = [needs(How::All, &[(1, 2)]), needs(How::Any, &[(2, 1), (3, 1)]), None];
    if let Some(wanted) = wanted.get(choice) {
        simulation.set_needs("S1", (0, 2), wanted.as_ref(), &[1]).ok();
    }
}

proptest! {
    #[test]
    fn what_no_edit_names_stays(
        choices in proptest::collection::vec(0_usize..6, PLACES),
        edits in proptest::collection::vec(0_usize..EDITS, 1..10),
    ) {
        let (mut simulation, words) = drawing(&choices);
        for edit in edits {
            make(&mut simulation, edit);
            let written = text(&simulation);
            for word in &words {
                prop_assert!(written.contains(word.as_str()), "{word} went with edit {edit}: {written}");
            }
            prop_assert_eq!(&reopened(&simulation), &simulation);
        }
    }
}
