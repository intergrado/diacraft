//! Values that a scenario takes from another.

use diacraft_bpsim::{Changes, Found, Name, Origin, Simulation, Value};
use diacraft_sim::{Distribution, Level, TimeUnit, Timing};

use crate::support::{of_scenarios, reopened, text};

/// Two scenarios, the second of which counts in hours and inherits a cost for a minute, a plain time and a resource that is not there.
const MIXED: &str = r#"
<bpsim:Scenario id="S1" name="One" created="2026-01-05T08:00:00Z">
  <bpsim:ScenarioParameters seed="9" baseTimeUnit="min" baseCurrencyUnit="EUR"><bpsim:Duration><bpsim:NumericParameter value="90"/></bpsim:Duration></bpsim:ScenarioParameters>
  <bpsim:ElementParameters elementRef="r1">
    <bpsim:ResourceParameters><bpsim:Availability><bpsim:BooleanParameter value="false"/></bpsim:Availability></bpsim:ResourceParameters>
    <bpsim:CostParameters><bpsim:UnitCost><bpsim:FloatingParameter value="0.1"/></bpsim:UnitCost></bpsim:CostParameters>
  </bpsim:ElementParameters>
  <bpsim:ElementParameters elementRef="p0.s2">
    <bpsim:TimeParameters><bpsim:ProcessingTime><bpsim:NumericParameter value="8"/><bpsim:NumericParameter value="9" validFor="night"/></bpsim:ProcessingTime></bpsim:TimeParameters>
  </bpsim:ElementParameters>
  <bpsim:Calendar id="night" name="Night">text</bpsim:Calendar>
</bpsim:Scenario>
<bpsim:Scenario id="S2" name="Two" inherits="S1">
  <bpsim:ScenarioParameters baseTimeUnit="hour"/>
  <bpsim:ElementParameters elementRef="r1">
    <bpsim:ResourceParameters><bpsim:Quantity><bpsim:NumericParameter value="4"/></bpsim:Quantity></bpsim:ResourceParameters>
  </bpsim:ElementParameters>
</bpsim:Scenario>"#;

/// An entry of `p0.s2` with a time of so many minutes.
fn minutes(value: u32) -> String {
    format!(
        r#"<bpsim:ElementParameters elementRef="p0.s2"><bpsim:TimeParameters><bpsim:ProcessingTime><bpsim:NumericParameter value="{value}" timeUnit="min"/></bpsim:ProcessingTime></bpsim:TimeParameters></bpsim:ElementParameters>"#
    )
}

fn found(value: u32, from: Origin) -> Option<Found> {
    let draw = Distribution::Constant(f64::from(value));
    Some(Found { value: Value::Time(Timing { draw, unit: TimeUnit::Minute }), from })
}

fn time(simulation: &Simulation, scenario: &str) -> Option<Found> {
    simulation.value(scenario, "p0.s2", Name::Time)
}

#[test]
fn a_circle_of_scenarios_ends_and_the_file_is_kept() {
    let circle = of_scenarios(r#"<bpsim:Scenario id="A" inherits="B"/><bpsim:Scenario id="B" inherits="A"/><bpsim:Scenario id="C" inherits="C"/>"#);
    for scenario in ["A", "B", "C"] {
        assert_eq!(time(&circle, scenario), None);
    }
    let inherits: Vec<_> = circle.scenarios().iter().map(|head| head.inherits.as_deref()).collect();
    assert_eq!(inherits, [Some("B"), Some("A"), Some("C")]);
    let circle =
        of_scenarios(&format!(r#"<bpsim:Scenario id="A" inherits="B"/><bpsim:Scenario id="B" inherits="A">{}</bpsim:Scenario>"#, minutes(5)));
    assert_eq!((time(&circle, "A"), time(&circle, "B")), (found(5, Origin::Inherited), found(5, Origin::Own)));
}

#[test]
fn a_chain_of_64_scenarios_gives_all_of_them_the_value_of_the_last() {
    let scenarios: String = (0..64)
        .map(|at| match at {
            63 => format!(r#"<bpsim:Scenario id="s63">{}</bpsim:Scenario>"#, minutes(7)),
            _ => format!(r#"<bpsim:Scenario id="s{at}" inherits="s{}"/>"#, at + 1),
        })
        .collect();
    let simulation = of_scenarios(&scenarios);
    for at in 0..63 {
        assert_eq!(time(&simulation, &format!("s{at}")), found(7, Origin::Inherited), "{at}");
    }
    assert_eq!(time(&simulation, "s63"), found(7, Origin::Own));
}

#[test]
fn a_scenario_that_is_not_there_is_inherited_from_by_none() {
    let simulation = of_scenarios(&format!(r#"<bpsim:Scenario id="A" inherits="gone">{}</bpsim:Scenario>"#, minutes(3)));
    assert_eq!(simulation.scenarios()[0].inherits, None);
    assert_eq!(time(&simulation, "A"), found(3, Origin::Own));
    assert_eq!(simulation.value("A", "p0.s2", Name::Cost), None);
}

#[test]
fn two_entries_for_one_element_are_joined_value_by_value() {
    let entry = |time: u32, cost: &str| {
        format!(
            r#"<bpsim:ElementParameters elementRef="t2"><bpsim:TimeParameters><bpsim:ProcessingTime><bpsim:NumericParameter value="{time}" timeUnit="min"/></bpsim:ProcessingTime></bpsim:TimeParameters>{cost}</bpsim:ElementParameters>"#
        )
    };
    let cost = r#"<bpsim:CostParameters><bpsim:FixedCost><bpsim:NumericParameter value="1"/></bpsim:FixedCost></bpsim:CostParameters>"#;
    let mut simulation = of_scenarios(&format!(r#"<bpsim:Scenario id="A">{}{}</bpsim:Scenario>"#, entry(5, cost), entry(7, "")));
    assert_eq!(simulation.value("A", "t2", Name::Time), found(7, Origin::Own));
    assert_eq!(simulation.value("A", "t2", Name::Cost).unwrap().value, Value::Cost(1.0));
    assert_eq!(simulation.scenarios()[0].entries, 1);
    let nine = found(9, Origin::Own).unwrap().value;
    assert!(simulation.set("A", "t2", &nine).unwrap());
    assert_eq!(simulation.value("A", "t2", Name::Time), found(9, Origin::Own));
    assert!(simulation.clear("A", "t2", Name::Time).unwrap());
    assert_eq!(simulation.value("A", "t2", Name::Time), None, "no earlier value comes back");
    assert_eq!(reopened(&simulation), simulation);
}

#[test]
fn a_scenarios_own_value_goes_before_the_one_it_inherits() {
    let mut simulation = of_scenarios(&format!(
        r#"<bpsim:Scenario id="S1"><bpsim:ScenarioParameters baseTimeUnit="s"/></bpsim:Scenario><bpsim:Scenario id="S2" inherits="S1">{}</bpsim:Scenario>"#,
        minutes(20)
    ));
    let half = Value::Time(Timing { draw: Distribution::Constant(30.0), unit: TimeUnit::Second });
    simulation.set("S1", "p0.s2", &half).unwrap();
    assert_eq!(time(&simulation, "S2"), found(20, Origin::Own));
    simulation.clear("S2", "p0.s2", Name::Time).unwrap();
    assert_eq!(time(&simulation, "S2"), Some(Found { value: half, from: Origin::Inherited }));
}

/// Every value of the elements of [`MIXED`] in `scenario`.
fn all_values(simulation: &Simulation, scenario: &str) -> Vec<Option<Value>> {
    let ask = |element| Name::ALL.map(|name| simulation.value(scenario, element, name).map(|found| found.value));
    [ask("r1"), ask("p0.s2")].concat()
}

#[test]
fn an_inherited_value_means_what_it_means_where_it_stands() {
    let mut simulation = of_scenarios(MIXED);
    assert_eq!(simulation.value("S2", "r1", Name::UnitCost).unwrap().value, Value::UnitCost(6.0));
    assert_eq!(time(&simulation, "S2"), found(8, Origin::Inherited));
    assert_eq!(simulation.value("S1", "r1", Name::Quantity).unwrap().value, Value::Quantity(0));
    assert_eq!(simulation.value("S2", "r1", Name::Quantity).unwrap().value, Value::Quantity(4));
    let before = all_values(&simulation, "S2");
    simulation.set_settings("S1", &Changes { time_unit: Some(TimeUnit::Day), ..Changes::default() }).unwrap();
    assert_eq!(all_values(&simulation, "S2"), before);
}

#[test]
fn a_change_of_the_unit_reaches_the_scenarios_that_take_theirs_from_it() {
    let mut simulation = of_scenarios(&format!(
        r#"<bpsim:Scenario id="A" modified="2026-01-05T08:00:00Z"/><bpsim:Scenario id="B" inherits="A" modified="2026-01-05T08:00:00Z">{}</bpsim:Scenario><bpsim:Scenario id="C" modified="2026-01-05T08:00:00Z"/>"#,
        minutes(6).replace(r#" timeUnit="min""#, "")
    ));
    assert_eq!(time(&simulation, "B"), found(6, Origin::Own));
    simulation.set_settings("A", &Changes { time_unit: Some(TimeUnit::Hour), ..Changes::default() }).unwrap();
    assert_eq!(time(&simulation, "B"), found(6, Origin::Own));
    assert_eq!(simulation.settings("B").unwrap().time_unit, TimeUnit::Hour);
    let written = text(&simulation);
    assert!(written.contains(&minutes(6)));
    assert_eq!(written.matches("modified=").count(), 1, "the third scenario was not edited: {written}");
}

#[test]
fn a_copy_of_a_scenario_that_inherits_gives_the_same_and_inherits_from_none() {
    let mut simulation = of_scenarios(MIXED);
    let copy = simulation.add_scenario(Some("Three"), Some("S2")).unwrap();
    assert_eq!(copy, "S3");
    let written = text(&simulation);
    let (_, written) = written.split_once(r#"id="S3""#).unwrap();
    assert!(!written.contains("inherits") && !written.contains("created"), "{written}");
    assert_eq!(all_values(&simulation, "S3"), all_values(&simulation, "S2"));
    let (mut copied, source) = (simulation.settings("S3").unwrap(), simulation.settings("S2").unwrap());
    assert_eq!((copied.seed, copied.currency.as_str(), copied.time_unit, copied.level), (9, "EUR", TimeUnit::Hour, Level::Resources));
    copied.name.clone_from(&source.name);
    assert_eq!(copied, source);
    assert!(written.contains(r#"<bpsim:Calendar id="night_1" name="Night">"#) && written.contains(r#"validFor="night_1""#), "{written}");
    // It stands on its own: the one it was made from may change and go.
    let before = all_values(&simulation, "S3");
    simulation.clear("S1", "p0.s2", Name::Time).unwrap();
    simulation.delete_scenario("S2").unwrap();
    simulation.delete_scenario("S1").unwrap();
    assert_eq!(all_values(&simulation, "S3"), before);
    assert_eq!(reopened(&simulation), simulation);
}

#[test]
fn a_copy_takes_over_only_what_no_entry_of_the_source_says() {
    let entry = |inside: &str| format!(r#"<bpsim:ElementParameters elementRef="e">{inside}</bpsim:ElementParameters>"#);
    let time = |value: u32| {
        format!(
            r#"<bpsim:TimeParameters><bpsim:ProcessingTime><bpsim:NumericParameter value="{value}"/></bpsim:ProcessingTime></bpsim:TimeParameters>"#
        )
    };
    let cost = |value: &str| format!(r#"<bpsim:CostParameters><bpsim:FixedCost>{value}</bpsim:FixedCost></bpsim:CostParameters>"#);
    let roles = r#"<bpsim:ResourceParameters><bpsim:Role><bpsim:StringParameter value="a"/></bpsim:Role><bpsim:Role><bpsim:StringParameter value="b"/></bpsim:Role></bpsim:ResourceParameters>"#;
    let priority = r#"<bpsim:PriorityParameters><bpsim:Priority><bpsim:NumericParameter value="2"/></bpsim:Priority></bpsim:PriorityParameters>"#;
    let expression = r#"<bpsim:ExpressionParameter value="x"/>"#;
    let nine = r#"<bpsim:NumericParameter value="9"/>"#;
    let mut simulation = of_scenarios(&format!(
        r#"<bpsim:Scenario id="S1">{}</bpsim:Scenario><bpsim:Scenario id="S2" inherits="S1">{}{}</bpsim:Scenario>"#,
        entry(&[time(1).as_str(), roles, priority, &cost(nine)].concat()),
        entry(&time(5)),
        entry(&cost(expression)),
    ));
    let copy = simulation.add_scenario(None, Some("S2")).unwrap();
    for (name, value) in [(Name::Time, found(5, Origin::Own).unwrap().value), (Name::Cost, Value::Cost(9.0))] {
        assert_eq!(simulation.value("S2", "e", name).unwrap().value, value);
        assert_eq!(simulation.value(&copy, "e", name).unwrap().value, value);
    }
    let written = text(&simulation);
    let (_, written) = written.split_once(r#"id="S3""#).unwrap();
    assert!(written.contains(roles) && written.contains(priority), "{written}");
    assert!(written.contains(&format!("{nine}{expression}")), "what is not read stays behind what is: {written}");
    assert_eq!(reopened(&simulation), simulation);
}
