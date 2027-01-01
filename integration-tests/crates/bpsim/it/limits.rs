//! Data past a limit is not read, and data at it is.

use std::sync::Arc;

use diacraft_bpsim::{
    BPSIM_URN, Fate, MAX_CALENDAR_BYTES, MAX_DEPTH, MAX_ELEMENTS, MAX_ENTRIES, MAX_SCENARIOS, Name, Problem, Reading, Simulation, Unreadable, Value,
    read,
};
use diacraft_doc::{RawAttrs, RawElement, RawNode};

use crate::support::{of_entries, of_scenarios};

fn el(local: &str, attrs: &[(&str, &str)], children: Vec<RawNode>) -> RawNode {
    RawNode::Element(RawElement { name: Arc::from(format!("bpsim:{local}")), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children })
}

/// What a drawing with this content of its `BPSimData` is read as.
fn reading(children: Vec<RawNode>) -> Reading {
    let data = el("BPSimData", &[("xmlns:bpsim", BPSIM_URN)], children);
    let simulation = RawElement { name: Arc::from("dc:simulation"), attrs: RawAttrs::new(), children: vec![data] };
    read(&RawElement {
        name: Arc::from("dc:Data"),
        attrs: RawAttrs::from_pairs([("xmlns:dc", "urn:app.diacraft:extension")]),
        children: vec![RawNode::Element(simulation)],
    })
}

/// A scenario with these children.
fn scenario(children: Vec<RawNode>) -> RawNode {
    el("Scenario", &[("id", "S1")], children)
}

fn is_read(children: Vec<RawNode>) -> Simulation {
    match reading(children) {
        Reading::Data(simulation) => simulation,
        Reading::Nothing => panic!("nothing"),
        Reading::Unreadable(limit) => panic!("{limit}"),
    }
}

fn entries(count: usize) -> Vec<RawNode> {
    (0..count).map(|at| el("ElementParameters", &[("elementRef", &format!("p0.s{at}"))], Vec::new())).collect()
}

#[test]
fn sixty_four_scenarios_are_read_and_one_more_is_not() {
    let scenarios = |count: usize| (0..count).map(|_| scenario(Vec::new())).collect::<Vec<_>>();
    assert_eq!(is_read(scenarios(MAX_SCENARIOS)).scenarios().len(), 64);
    let Reading::Unreadable(limit) = reading(scenarios(MAX_SCENARIOS + 1)) else { panic!("65 scenarios are read") };
    assert_eq!((limit, limit.to_string().as_str()), (Unreadable::Scenarios, "The simulation has more than 64 scenarios."));
}

#[test]
fn a_hundred_thousand_entries_are_read_and_one_more_is_not() {
    assert_eq!(is_read(vec![scenario(entries(MAX_ENTRIES))]).scenarios()[0].entries, MAX_ENTRIES);
    let shared = vec![scenario(entries(MAX_ENTRIES)), scenario(entries(1))];
    assert_eq!(reading(shared), Reading::Unreadable(Unreadable::Entries), "all scenarios together");
}

#[test]
fn half_a_million_elements_are_read_and_one_more_is_not() {
    let strange = |count: usize| vec![scenario((1..count).map(|_| el("Strange", &[], Vec::new())).collect())];
    assert_eq!(is_read(strange(MAX_ELEMENTS)).scenarios().len(), 1);
    assert_eq!(reading(strange(MAX_ELEMENTS + 1)), Reading::Unreadable(Unreadable::Elements));
}

#[test]
fn sixty_four_levels_are_read_and_one_more_is_not() {
    let nested = |depth: usize| (0..depth).fold(Vec::new(), |inside, _| vec![el("VendorExtension", &[], inside)]);
    assert_eq!(is_read(nested(MAX_DEPTH)).scenarios(), []);
    assert_eq!(reading(nested(MAX_DEPTH + 1)), Reading::Unreadable(Unreadable::Depth));
}

#[test]
fn four_mebibytes_of_calendars_are_read_and_one_more_byte_is_not() {
    let calendar = |bytes: usize| el("Calendar", &[], vec![RawNode::Text(Arc::from("x".repeat(bytes)))]);
    is_read(vec![scenario(vec![calendar(MAX_CALENDAR_BYTES - 1), calendar(1)])]);
    let more = vec![scenario(vec![calendar(MAX_CALENDAR_BYTES)]), scenario(vec![calendar(1)])];
    assert_eq!(reading(more), Reading::Unreadable(Unreadable::Calendars));
}

#[test]
fn an_edit_never_makes_data_that_is_not_read_again() {
    let mut full = is_read(vec![scenario(entries(MAX_ENTRIES))]);
    let refused = full.set("S1", "p1.s1", &Value::Arrivals(1)).unwrap_err();
    assert_eq!((&refused, refused.to_string().as_str()), (&Problem::TooLarge, "The simulation would be larger than DiaCraft reads."));
    let copied = full.rewrite(|_| Fate::Also(vec!["p2.s2".into()]), |name| Some(name.into()));
    assert_eq!(copied, Err(Problem::TooLarge));
    assert_eq!(full.add_scenario(None, Some("S1")), Err(Problem::TooLarge));
    assert_eq!(full.scenarios()[0].entries, MAX_ENTRIES);
    assert!(full.set("S1", "p0.s1", &Value::Arrivals(1)).unwrap(), "an entry that is there takes a value");
    assert!(full.rewrite(|name| if name == "p0.s1" { Fate::Drop } else { Fate::Keep }, |name| Some(name.into())).unwrap());
    assert!(full.set("S1", "p1.s1", &Value::Arrivals(1)).unwrap(), "there is room again");
}

#[test]
fn a_copy_never_makes_more_calendars_than_are_read() {
    let calendar = |bytes: usize| el("Calendar", &[("id", "night")], vec![RawNode::Text(Arc::from("x".repeat(bytes)))]);
    let mut half = is_read(vec![scenario(vec![calendar(MAX_CALENDAR_BYTES / 2)])]);
    assert_eq!(half.add_scenario(None, Some("S1")).unwrap(), "S2");
    assert_eq!(half.add_scenario(None, Some("S1")), Err(Problem::TooLarge));
    assert_eq!(half.scenarios().len(), 2);
}

#[test]
fn a_selection_of_brackets_and_a_number_without_end_are_kept_unread() {
    let selection = |text: &str| {
        format!(
            r#"<bpsim:ElementParameters elementRef="p0.s2.r1"><bpsim:ResourceParameters><bpsim:Selection><bpsim:ExpressionParameter value="{text}"/></bpsim:Selection></bpsim:ResourceParameters></bpsim:ElementParameters>"#
        )
    };
    for text in ["(".repeat(100_000), format!("orResource({}", "[".repeat(4_000)), format!("getResource('r1',{})", "9".repeat(4_000))] {
        let simulation = of_entries("min", &selection(&text));
        assert_eq!(simulation.unread("S1").len(), 1);
        assert_eq!(simulation.needs("S1", (0, 2), &[]).needs.of, []);
    }
    let alternatives = |count: usize| {
        let one = vec!["getResource('r1',1)"; count].join(",");
        of_entries("min", &selection(&format!("orResource([{one}])"))).unread("S1").len()
    };
    assert_eq!((alternatives(32), alternatives(33)), (0, 1));

    let digits = "9".repeat(200_000);
    for value in [format!(r#"DurationParameter value="P{digits}D""#), format!(r#"NumericParameter value="{digits}""#)] {
        let entry = format!(
            r#"<bpsim:ElementParameters elementRef="e"><bpsim:TimeParameters><bpsim:ProcessingTime><bpsim:{value}/></bpsim:ProcessingTime></bpsim:TimeParameters></bpsim:ElementParameters>"#
        );
        let simulation = of_entries("min", &entry);
        assert_eq!((simulation.value("S1", "e", Name::Time), simulation.unread("S1").len()), (None, 1));
    }
}

#[test]
fn a_thousand_points_are_read_and_one_more_is_not() {
    let points = |count: usize| {
        let share = 1.0 / f64::from(u32::try_from(count).unwrap());
        let point = format!(
            r#"<bpsim:UserDistributionDataPoint probability="{share}"><bpsim:NumericParameter value="1"/></bpsim:UserDistributionDataPoint>"#
        );
        let entry = format!(
            r#"<bpsim:ElementParameters elementRef="e"><bpsim:TimeParameters><bpsim:ProcessingTime><bpsim:UserDistribution>{}</bpsim:UserDistribution></bpsim:ProcessingTime></bpsim:TimeParameters></bpsim:ElementParameters>"#,
            point.repeat(count)
        );
        of_entries("min", &entry).value("S1", "e", Name::Time).is_some()
    };
    assert_eq!((points(0), points(1), points(1_000), points(1_001)), (false, true, true, false));
}

#[test]
fn a_time_of_36500_days_is_the_longest() {
    let duration = |text: &str| {
        of_scenarios(&format!(
            r#"<bpsim:Scenario id="S1"><bpsim:ScenarioParameters><bpsim:Duration><bpsim:DurationParameter value="{text}"/></bpsim:Duration></bpsim:ScenarioParameters></bpsim:Scenario>"#
        ))
        .settings("S1")
        .unwrap()
        .duration
        .is_some()
    };
    assert!(duration("P36500D") && duration("P100Y") && duration("PT3153600000S"));
    assert!(!duration("P36501D") && !duration("P100YT0.001S") && !duration("P99999999999999999999Y"));
}
