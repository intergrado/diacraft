//! Scenarios built, edited, copied and deleted.

use diacraft_bpsim::{Changes, Name, Need, Needs, Origin, Problem, Simulation, Value};
use diacraft_sim::{Distribution, How, Level, Span, TimeUnit, Timing};

use crate::support::{BPSIM, flat, of_scenarios, reopened, simulation, text};

/// The scenario.
const TODAY: &str = r#"
<bpsim:Scenario id="S1" name="Today" vendor="DiaCraft">
  <bpsim:ScenarioParameters seed="1" baseTimeUnit="min" baseCurrencyUnit="USD"/>
  <bpsim:ElementParameters elementRef="p0.s1">
    <bpsim:ControlParameters>
      <bpsim:InterTriggerTimer><bpsim:NumericParameter value="1" timeUnit="min"/></bpsim:InterTriggerTimer>
      <bpsim:TriggerCount><bpsim:NumericParameter value="2"/></bpsim:TriggerCount>
    </bpsim:ControlParameters>
  </bpsim:ElementParameters>
  <bpsim:ElementParameters elementRef="p0.s2">
    <bpsim:TimeParameters>
      <bpsim:ProcessingTime><bpsim:NumericParameter value="60" timeUnit="min"/></bpsim:ProcessingTime>
    </bpsim:TimeParameters>
    <bpsim:CostParameters>
      <bpsim:FixedCost><bpsim:NumericParameter value="3"/></bpsim:FixedCost>
    </bpsim:CostParameters>
  </bpsim:ElementParameters>
  <bpsim:ElementParameters elementRef="r1">
    <bpsim:ResourceParameters>
      <bpsim:Quantity><bpsim:NumericParameter value="1"/></bpsim:Quantity>
    </bpsim:ResourceParameters>
    <bpsim:CostParameters>
      <bpsim:FixedCost><bpsim:NumericParameter value="10"/></bpsim:FixedCost>
      <bpsim:UnitCost><bpsim:FloatingParameter value="0.1"/></bpsim:UnitCost>
    </bpsim:CostParameters>
  </bpsim:ElementParameters>
  <bpsim:VendorExtension name="app.diacraft"><dc:scenario level="3"/></bpsim:VendorExtension>
</bpsim:Scenario>"#;

/// The simulation data of the file, as the drawing holds it.
const BASE: &str = r#"
<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0" xmlns:acme="urn:example:acme">
  <bpsim:Scenario id="base" name="Base" modified="2026-01-05T08:00:00Z">
    <bpsim:ScenarioParameters baseTimeUnit="hour">
      <bpsim:Duration><bpsim:DurationParameter value="P5D"/></bpsim:Duration>
      <bpsim:Warmup><bpsim:DurationParameter value="PT4H"/></bpsim:Warmup>
    </bpsim:ScenarioParameters>
    <bpsim:ElementParameters elementRef="p0.s2">
      <bpsim:TimeParameters>
        <bpsim:ProcessingTime>
          <bpsim:ResultRequest>mean</bpsim:ResultRequest>
          <bpsim:FloatingParameter value="0.5"/>
          <bpsim:FloatingParameter value="0.75" validFor="night"/>
        </bpsim:ProcessingTime>
      </bpsim:TimeParameters>
      <bpsim:PriorityParameters>
        <bpsim:Priority><bpsim:NumericParameter value="2"/></bpsim:Priority>
      </bpsim:PriorityParameters>
    </bpsim:ElementParameters>
    <bpsim:Calendar id="night" name="Night">BEGIN:VCALENDAR&#10;VERSION:2.0&#10;END:VCALENDAR</bpsim:Calendar>
    <bpsim:VendorExtension name="acme"><acme:colour rgb="112233"/></bpsim:VendorExtension>
  </bpsim:Scenario>
</bpsim:BPSimData>"#;

/// [`BASE`] as it is written: a line feed in a text needs no reference.
fn base() -> String {
    flat(BASE).replace("&#10;", "\n")
}

fn time(value: f64, unit: TimeUnit) -> Timing {
    Timing { draw: Distribution::Constant(value), unit }
}

fn all(of: &[(u32, u32)]) -> Needs {
    Needs { how: How::All, of: of.iter().map(|(resource, quantity)| Need { resource: *resource, quantity: *quantity }).collect() }
}

/// The scenario, built as the vector says.
fn today() -> Simulation {
    let mut simulation = Simulation::new("dc");
    assert_eq!(simulation.add_scenario(Some("Today"), None).unwrap(), "S1");
    assert!(simulation.set_settings("S1", &Changes { level: Some(Level::Resources), ..Changes::default() }).unwrap());
    let edits = [
        ("p0.s1", Value::Arrivals(2)),
        ("p0.s1", Value::Interval(time(1.0, TimeUnit::Minute))),
        ("p0.s2", Value::Time(time(60.0, TimeUnit::Minute))),
        ("p0.s2", Value::Cost(3.0)),
    ];
    for (element, value) in edits {
        assert!(simulation.set("S1", element, &value).unwrap(), "{value:?}");
    }
    assert!(!simulation.set_needs("S1", (0, 2), Some(&all(&[(1, 1)])), &[1]).unwrap());
    for value in [Value::Quantity(1), Value::Cost(10.0), Value::UnitCost(0.1)] {
        assert!(simulation.set("S1", "r1", &value).unwrap(), "{value:?}");
    }
    simulation
}

#[test]
fn the_first_value_of_a_drawing_gives_the_data_of_the_vector() {
    let mut simulation = Simulation::new("dc");
    assert!(simulation.clone().into_nodes().is_empty());
    let scenario = simulation.add_scenario(None, None).unwrap();
    simulation.set(&scenario, "p0.s1", &Value::Arrivals(1000)).unwrap();
    let expected = r#"
<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0">
  <bpsim:Scenario id="S1" name="Scenario 1" vendor="DiaCraft">
    <bpsim:ScenarioParameters seed="1" baseTimeUnit="min" baseCurrencyUnit="USD"/>
    <bpsim:ElementParameters elementRef="p0.s1">
      <bpsim:ControlParameters>
        <bpsim:TriggerCount><bpsim:NumericParameter value="1000"/></bpsim:TriggerCount>
      </bpsim:ControlParameters>
    </bpsim:ElementParameters>
    <bpsim:VendorExtension name="app.diacraft"><dc:scenario level="1"/></bpsim:VendorExtension>
  </bpsim:Scenario>
</bpsim:BPSimData>"#;
    assert_eq!(text(&simulation), flat(expected));
}

#[test]
fn a_scenario_built_by_edits_holds_the_vectors_data_byte_for_byte() {
    let simulation = today();
    assert_eq!(text(&simulation), flat(&format!("<bpsim:BPSimData {BPSIM}>{TODAY}</bpsim:BPSimData>")));
    let head = &simulation.scenarios()[0];
    assert_eq!((head.id.as_str(), head.name.as_str(), head.level, head.entries), ("S1", "Today", Level::Resources, 3));
    assert_eq!(reopened(&simulation), simulation);
}

#[test]
fn another_time_unit_moves_no_meaning_and_back_gives_the_old_bytes() {
    let mut simulation = today();
    let before = text(&simulation);
    let to = |unit| Changes { time_unit: Some(unit), ..Changes::default() };
    assert!(simulation.set_settings("S1", &to(TimeUnit::Hour)).unwrap());
    let expected = before
        .replace(r#"baseTimeUnit="min""#, r#"baseTimeUnit="hour""#)
        .replace(r#"<bpsim:FloatingParameter value="0.1"/>"#, r#"<bpsim:NumericParameter value="6"/>"#);
    assert_eq!(text(&simulation), expected);
    assert!(!simulation.set_settings("S1", &to(TimeUnit::Hour)).unwrap());
    assert!(simulation.set_settings("S1", &to(TimeUnit::Minute)).unwrap());
    assert_eq!(text(&simulation), before);
}

#[test]
fn an_edit_changes_one_value_and_takes_the_date_of_the_last_change_out() {
    let mut simulation = simulation(BASE);
    assert_eq!(text(&simulation), base(), "an unedited drawing keeps the element node for node");
    let head = &simulation.scenarios()[0];
    assert_eq!((head.name.as_str(), head.level), ("Base", Level::Time));
    let settings = simulation.settings("base").unwrap();
    assert_eq!(settings.duration, Some(Span { value: 5.0, unit: TimeUnit::Day }));
    assert_eq!(settings.warm_up, Some(Span { value: 4.0, unit: TimeUnit::Hour }));
    let found = simulation.value("base", "p0.s2", Name::Time).unwrap();
    assert_eq!((found.value, found.from), (Value::Time(time(0.5, TimeUnit::Hour)), Origin::Own));
    let unread: Vec<String> = simulation.unread("base").into_iter().map(|unread| format!("{}: {}", unread.element, unread.parameter)).collect();
    assert_eq!(unread, ["p0.s2: ProcessingTime", "p0.s2: Priority"]);
    assert_eq!(simulation.kept("base"), ["calendars", "requests", "extensions"]);

    assert!(simulation.set("base", "p0.s2", &Value::Time(time(45.0, TimeUnit::Minute))).unwrap());
    let expected = base()
        .replace(r#" modified="2026-01-05T08:00:00Z""#, "")
        .replace(r#"<bpsim:FloatingParameter value="0.5"/>"#, r#"<bpsim:NumericParameter value="45" timeUnit="min"/>"#);
    assert_eq!(text(&simulation), expected);
}

#[test]
fn a_call_that_changes_nothing_says_so_and_keeps_the_date() {
    let mut simulation = simulation(BASE);
    let before = simulation.clone();
    assert!(!simulation.set("base", "p0.s2", &Value::Time(time(0.5, TimeUnit::Hour))).unwrap());
    assert!(!simulation.clear("base", "p0.s2", Name::Cost).unwrap());
    assert!(!simulation.clear("base", "p9.s9", Name::Time).unwrap());
    assert!(!simulation.set_settings("base", &Changes::default()).unwrap());
    assert!(
        !simulation.set_settings("base", &Changes { duration: Some(Some(Span { value: 5.0, unit: TimeUnit::Day })), ..Changes::default() }).unwrap()
    );
    assert_eq!(simulation, before);
}

#[test]
fn clearing_the_last_value_of_an_entry_takes_the_entry_out() {
    let mut simulation = today();
    assert!(simulation.clear("S1", "p0.s2", Name::Time).unwrap());
    assert!(text(&simulation).contains(r#"<bpsim:ElementParameters elementRef="p0.s2"><bpsim:CostParameters>"#));
    assert!(simulation.clear("S1", "p0.s2", Name::Cost).unwrap());
    assert!(!text(&simulation).contains("p0.s2"));
    assert_eq!(simulation.scenarios()[0].entries, 2);
    assert_eq!(reopened(&simulation), simulation);
}

#[test]
fn clearing_a_value_keeps_the_requests_and_the_values_of_a_calendar() {
    let mut simulation = simulation(BASE);
    assert!(simulation.clear("base", "p0.s2", Name::Time).unwrap());
    assert_eq!(simulation.value("base", "p0.s2", Name::Time), None);
    let left = r#"<bpsim:ProcessingTime><bpsim:ResultRequest>mean</bpsim:ResultRequest><bpsim:FloatingParameter value="0.75" validFor="night"/></bpsim:ProcessingTime>"#;
    assert!(text(&simulation).contains(left));
    simulation.set("base", "p0.s2", &Value::Time(time(1.0, TimeUnit::Hour))).unwrap();
    let put = left.replace("<bpsim:FloatingParameter", r#"<bpsim:NumericParameter value="1" timeUnit="hour"/><bpsim:FloatingParameter"#);
    assert!(text(&simulation).contains(&put), "a new value stands before those of a calendar");
}

#[test]
fn new_scenarios_get_the_first_free_id_and_name() {
    let mut simulation = of_scenarios(
        r#"<bpsim:Scenario id="S1" name="scenario 2"><bpsim:ElementParameters id="S3" elementRef="p0"/><bpsim:Calendar id="S2" name="Night"/></bpsim:Scenario>"#,
    );
    assert_eq!(simulation.add_scenario(None, None).unwrap(), "S4");
    assert_eq!(simulation.scenarios()[1].name, "Scenario 1");
    assert_eq!(simulation.add_scenario(None, None).unwrap(), "S5");
    assert_eq!(simulation.scenarios()[2].name, "Scenario 3");
    let refused = simulation.add_scenario(Some("SCENARIO 1"), None).unwrap_err();
    assert_eq!(refused, Problem::NameTaken("Scenario 1".into()));
    assert_eq!(refused.to_string(), "Another scenario is named Scenario 1.");
}

#[test]
fn the_65th_scenario_is_refused() {
    let mut simulation = Simulation::new("dc");
    for _ in 0..64 {
        simulation.add_scenario(None, None).unwrap();
    }
    assert_eq!(simulation.scenarios().len(), 64);
    let refused = simulation.add_scenario(None, None).unwrap_err();
    assert_eq!(refused.to_string(), "A drawing holds at most 64 scenarios.");
    assert_eq!(reopened(&simulation), simulation);
}

#[test]
fn deleting_the_last_scenario_leaves_no_data() {
    let mut simulation = today();
    assert!(simulation.delete_scenario("S1").unwrap());
    assert!(simulation.clone().into_nodes().is_empty());
    assert_eq!(simulation, Simulation::new("dc"));
    assert_eq!(simulation.delete_scenario("S1").unwrap_err().to_string(), "The drawing has no scenario S1.");
}

#[test]
fn a_scenario_goes_with_the_results_of_its_runs_and_not_while_another_needs_it() {
    let mut simulation = of_scenarios(
        r#"<!--one--><bpsim:Scenario id="S1" name="Today"/><!--two--><bpsim:Scenario id="S2" name="Two clerks" inherits="S1"/><bpsim:Scenario id="S3" name="Results of Today" result="S1"/><!--end-->"#,
    );
    let refused = simulation.delete_scenario("S1").unwrap_err();
    assert_eq!(refused.to_string(), "Two clerks takes values from Today. Delete Two clerks first.");
    let refused = simulation.set("S3", "p0.s1", &Value::Arrivals(1)).unwrap_err();
    assert_eq!(refused.to_string(), "Results of Today holds the results of a run. Choose another scenario.");
    simulation.delete_scenario("S2").unwrap();
    assert_eq!(text(&simulation).matches("<!--").count(), 3, "comments stay");
    simulation.delete_scenario("S1").unwrap();
    assert_eq!(text(&simulation), "");
}

#[test]
fn two_scenarios_that_inherit_from_each_other_can_be_deleted() {
    let mut simulation =
        of_scenarios(r#"<bpsim:Scenario id="A" inherits="B"/><bpsim:Scenario id="B" inherits="A"/><bpsim:Scenario id="C" inherits="A"/>"#);
    assert!(matches!(simulation.delete_scenario("A"), Err(Problem::Inherited { by, .. }) if by == "C"));
    simulation.delete_scenario("C").unwrap();
    simulation.delete_scenario("A").unwrap();
    assert_eq!(simulation.scenarios()[0].inherits, None);
}

#[test]
fn a_new_element_takes_the_prefix_of_the_data_it_stands_in() {
    let mut simulation = simulation(r#"<BPSimData xmlns="http://www.bpsim.org/schemas/2.0"><Scenario id="a"/></BPSimData>"#);
    simulation.set("a", "p0.s1", &Value::Arrivals(3)).unwrap();
    simulation.set_settings("a", &Changes { level: Some(Level::Time), ..Changes::default() }).unwrap();
    let expected = r#"
<BPSimData xmlns="http://www.bpsim.org/schemas/2.0">
  <Scenario id="a">
    <ElementParameters elementRef="p0.s1">
      <ControlParameters>
        <TriggerCount><NumericParameter value="3"/></TriggerCount>
      </ControlParameters>
    </ElementParameters>
    <VendorExtension name="app.diacraft"><dc:scenario level="2"/></VendorExtension>
  </Scenario>
</BPSimData>"#;
    assert_eq!(text(&simulation), flat(expected));
    assert_eq!(reopened(&simulation), simulation);
}
