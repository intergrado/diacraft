//! Times, distributions and numbers read and written.

use diacraft_bpsim::{Name, Problem, Value, Why};
use diacraft_sim::{Distribution, Point, TimeUnit, Timing};

use crate::support::{entry, of_entries, reopened, text};

/// An entry of `p0.s2` with `inside` as its processing time.
fn timed(inside: &str) -> String {
    format!(
        r#"<bpsim:ElementParameters elementRef="p0.s2"><bpsim:TimeParameters><bpsim:ProcessingTime>{inside}</bpsim:ProcessingTime></bpsim:TimeParameters></bpsim:ElementParameters>"#
    )
}

fn milliseconds(timing: &Timing) -> f64 {
    let Distribution::Constant(value) = timing.draw else { panic!("{timing:?}") };
    value
        * match timing.unit {
            TimeUnit::Millisecond => 1.0,
            TimeUnit::Second => 1e3,
            TimeUnit::Minute => 6e4,
            TimeUnit::Hour => 3.6e6,
            TimeUnit::Day => 8.64e7,
            TimeUnit::Year => 3.1536e10,
        }
}

#[test]
fn a_distribution_is_written_in_one_form_and_read_as_it_was_given() {
    let given = |min: f64, deviation: f64, mean: f64| {
        Value::Time(Timing { draw: Distribution::TruncatedNormal { mean, deviation, min, max: 30.0 }, unit: TimeUnit::Minute })
    };
    let mut simulation = of_entries("hour", "");
    simulation.set("S1", "p0.s2", &given(5.0, 3.0, 12.5)).unwrap();
    let expected = r#"<bpsim:ProcessingTime><bpsim:TruncatedNormalDistribution timeUnit="min" mean="12.5" standardDeviation="3" min="5" max="30"/></bpsim:ProcessingTime>"#;
    assert!(text(&simulation).contains(expected), "{}", text(&simulation));
    assert_eq!(simulation.value("S1", "p0.s2", Name::Time).unwrap().value, given(5.0, 3.0, 12.5));

    let before = simulation.clone();
    let refused = simulation.set("S1", "p0.s2", &given(31.0, 3.0, 12.5)).unwrap_err();
    assert_eq!(refused.to_string(), "The lowest value is above the highest.");
    for value in [given(5.0, -1.0, 12.5), given(5.0, 3.0, f64::NAN)] {
        assert!(matches!(simulation.set("S1", "p0.s2", &value), Err(Problem::Distribution(_))), "{value:?}");
    }
    assert_eq!(simulation, before);
    let without_mean = of_entries("hour", &timed(r#"<bpsim:TruncatedNormalDistribution standardDeviation="3" min="5" max="30"/>"#));
    assert_eq!(without_mean.value("S1", "p0.s2", Name::Time), None);
    assert_eq!(without_mean.unread("S1")[0].why, Why::Number);
}

#[test]
fn every_constant_of_a_time_is_read_exactly_or_not_at_all() {
    let read = [
        (r#"NumericParameter value="2""#, 7_200_000.0),
        (r#"NumericParameter value="2" timeUnit="s""#, 2_000.0),
        (r#"FloatingParameter value="0.25""#, 900_000.0),
        (r#"FloatingParameter value="1.5e1" timeUnit="min""#, 900_000.0),
        (r#"NumericParameter value="1" timeUnit="year""#, 31_536_000_000.0),
        (r#"DurationParameter value="P1DT2H30M""#, 95_400_000.0),
        (r#"DurationParameter value="P1M""#, 2_592_000_000.0),
        (r#"DurationParameter value="PT0.25S""#, 250.0),
        (r#"NumericParameter value="36500" timeUnit="day""#, 3_153_600_000_000.0),
        (r#"NumericParameter value=" 2 ""#, 7_200_000.0),
        (r#"NumericParameter value="0.5""#, 1_800_000.0),
    ];
    for (constant, expected) in read {
        let simulation = of_entries("hour", &timed(&format!("<bpsim:{constant}/>")));
        let Some(Value::Time(timing)) = simulation.value("S1", "p0.s2", Name::Time).map(|found| found.value) else { panic!("{constant}") };
        assert_eq!(milliseconds(&timing), expected, "{constant}");
        assert_eq!(simulation.unread("S1"), [], "{constant}");
    }
    let unread = [
        r#"DurationParameter value="-PT5M""#,
        r#"DurationParameter value="P""#,
        r#"DurationParameter value="PT""#,
        r#"DurationParameter value="5 min""#,
        r#"FloatingParameter value="NaN""#,
        r#"FloatingParameter value="INF""#,
        r#"FloatingParameter value="-1""#,
        r#"FloatingParameter value="1e400""#,
        r#"FloatingParameter value="""#,
        "FloatingParameter",
        r#"NumericParameter value="36501" timeUnit="day""#,
        r#"NumericParameter value="5" timeUnit="week""#,
        r#"BooleanParameter value="true""#,
        r#"StringParameter value="5""#,
        r#"ExpressionParameter value="5""#,
        r#"UnknownParameter value="5""#,
    ];
    for constant in unread {
        let simulation = of_entries("hour", &timed(&format!("<bpsim:{constant}/>")));
        assert_eq!(simulation.value("S1", "p0.s2", Name::Time), None, "{constant}");
        let unread = simulation.unread("S1");
        assert_eq!((unread.len(), unread[0].parameter.as_str()), (1, "ProcessingTime"), "{constant}");
    }
}

#[test]
fn the_points_of_a_distribution_are_read_in_their_order() {
    let points = |middle: &str| {
        let point = |value: &str, share: &str| {
            format!(
                r#"<bpsim:UserDistributionDataPoint probability="{share}"><bpsim:NumericParameter value="{value}"/></bpsim:UserDistributionDataPoint>"#
            )
        };
        let points = [point("10", "0.2"), point("30", "0.3"), point("20", middle)].concat();
        of_entries("hour", &timed(&format!(r#"<bpsim:UserDistribution timeUnit="min">{points}</bpsim:UserDistribution>"#)))
    };
    let simulation = points("0.5");
    let expected = [(0.2, 10.0), (0.3, 30.0), (0.5, 20.0)].map(|(share, value)| Point { share, value }).to_vec();
    let draw = Distribution::Points { points: expected, between: true };
    assert_eq!(simulation.value("S1", "p0.s2", Name::Time).unwrap().value, Value::Time(Timing { draw, unit: TimeUnit::Minute }));
    let too_much = points("0.6");
    assert_eq!(too_much.value("S1", "p0.s2", Name::Time), None);
    assert!(matches!(too_much.unread("S1")[0].why, Why::Refused(Problem::Distribution(_))));
}

#[test]
fn every_distribution_is_written_and_read_again_as_the_same() {
    let point = |share, value| Point { share, value };
    let draws = [
        Distribution::Constant(1.0 / 3.0),
        Distribution::Constant(1e-300),
        Distribution::Uniform { min: 0.1, max: 2.0 },
        Distribution::Triangular { min: 1.0, mode: 1.0, max: 4.5 },
        Distribution::Normal { mean: 1e-7, deviation: 0.0 },
        Distribution::TruncatedNormal { mean: -3.0, deviation: 2.0, min: 0.0, max: 1e20 },
        Distribution::LogNormal { mean: 3.0, deviation: 0.5 },
        Distribution::Exponential { mean: 7.25 },
        Distribution::Erlang { mean: 7.0, k: 3 },
        Distribution::Gamma { shape: 2.0, scale: 3.5 },
        Distribution::Beta { shape: 0.5, scale: 0.5 },
        Distribution::Weibull { shape: 1.5, scale: 10.0 },
        Distribution::Poisson { mean: 4.0 },
        Distribution::Binomial { trials: 1_000_000, probability: 0.3 },
        Distribution::Points { points: vec![point(0.25, 1.5), point(0.75, 0.0)], between: true },
        Distribution::Points { points: vec![point(1.0, 3.0)], between: false },
    ];
    for unit in [TimeUnit::Millisecond, TimeUnit::Second, TimeUnit::Minute, TimeUnit::Hour, TimeUnit::Day, TimeUnit::Year] {
        for draw in &draws {
            let value = Value::Interval(Timing { draw: draw.clone(), unit });
            let mut simulation = of_entries("hour", "");
            simulation.set("S1", "p0.s1", &value).unwrap();
            assert_eq!(reopened(&simulation).value("S1", "p0.s1", Name::Interval).unwrap().value, value);
            assert!(!simulation.set("S1", "p0.s1", &value).unwrap(), "{value:?}");
        }
    }
}

#[test]
fn points_in_several_units_are_given_in_the_shortest() {
    let points = r#"
<bpsim:UserDistribution discrete="1">
  <bpsim:UserDistributionDataPoint probability="0.5"><bpsim:NumericParameter value="2"/></bpsim:UserDistributionDataPoint>
  <bpsim:UserDistributionDataPoint probability="0.5"><bpsim:NumericParameter value="90" timeUnit="s"/></bpsim:UserDistributionDataPoint>
</bpsim:UserDistribution>"#;
    let simulation = of_entries("min", &timed(points));
    let draw = Distribution::Points { points: vec![Point { share: 0.5, value: 120.0 }, Point { share: 0.5, value: 90.0 }], between: false };
    assert_eq!(simulation.value("S1", "p0.s2", Name::Time).unwrap().value, Value::Time(Timing { draw, unit: TimeUnit::Second }));
}

#[test]
fn a_number_is_within_its_bound_or_refused_in_words() {
    let mut simulation = of_entries("min", "");
    let refused = [
        (Value::Probability(1.5), "A probability is from 0 to 1."),
        (Value::Probability(f64::NAN), "A probability is from 0 to 1."),
        (Value::Arrivals(1_000_000_001), "Arrivals are a whole number from 0 to 1,000,000,000."),
        (Value::Quantity(1_000_001), "A quantity is a whole number from 0 to 1,000,000."),
        (Value::Cost(-1.0), "A cost is from 0 to 1,000,000,000,000,000."),
        (Value::UnitCost(2e15), "A cost is from 0 to 1,000,000,000,000,000."),
        (Value::Time(Timing { draw: Distribution::Constant(101.0), unit: TimeUnit::Year }), "A time is from 0 to 36,500 days."),
    ];
    for (value, words) in refused {
        assert_eq!(simulation.set("S1", "p0.s1", &value).unwrap_err().to_string(), words);
    }
    assert_eq!(simulation, of_entries("min", ""));
    for value in [Value::Probability(1.0), Value::Arrivals(1_000_000_000), Value::Quantity(1_000_000), Value::Cost(1e15), Value::UnitCost(0.0)] {
        assert!(simulation.set("S1", "p0.s1", &value).unwrap(), "{value:?}");
        assert_eq!(simulation.value("S1", "p0.s1", value.name()).unwrap().value, value);
    }
    assert_eq!(reopened(&simulation), simulation);
}

#[test]
fn a_count_in_a_file_is_a_whole_number_of_either_kind() {
    let count = |constant: &str| of_entries("min", &entry("p0.s1", "ControlParameters", "TriggerCount", &format!("<bpsim:{constant}/>")));
    for (constant, expected) in
        [(r#"NumericParameter value="7""#, 7), (r#"FloatingParameter value="7.0""#, 7), (r#"NumericParameter value="1e9""#, 1_000_000_000)]
    {
        assert_eq!(count(constant).value("S1", "p0.s1", Name::Arrivals).unwrap().value, Value::Arrivals(expected), "{constant}");
    }
    for constant in [
        r#"NumericParameter value="7.5""#,
        r#"NumericParameter value="-1""#,
        r#"NumericParameter value="1000000001""#,
        r#"DurationParameter value="PT5S""#,
    ] {
        assert_eq!(count(constant).value("S1", "p0.s1", Name::Arrivals), None, "{constant}");
        assert_eq!(count(constant).unread("S1").len(), 1, "{constant}");
    }
}

#[test]
fn what_no_run_uses_is_named_with_the_reason() {
    let expression = r#"<bpsim:ExpressionParameter value="bpsim:getProperty('x')"/>"#;
    let entries = [
        entry("p0.s1", "ControlParameters", "Condition", r#"<bpsim:BooleanParameter value="true"/>"#),
        entry("p0.s2", "TimeParameters", "WaitTime", r#"<bpsim:NumericParameter value="1"/>"#),
        entry("p0.s3", "TimeParameters", "ProcessingTime", expression),
        entry("p0.s4", "ControlParameters", "TriggerCount", r#"<bpsim:EnumParameter><bpsim:NumericParameter value="1"/></bpsim:EnumParameter>"#),
        entry("p0.s5", "ControlParameters", "TriggerCount", r#"<bpsim:NumericParameter value="1"/><bpsim:NumericParameter value="2"/>"#),
        entry("p0.s6", "ControlParameters", "TriggerCount", "<bpsim:ResultRequest>count</bpsim:ResultRequest>"),
        entry("p0.s7", "PropertyParameters", "Property", r#"<bpsim:NumericParameter value="1"/>"#),
        entry("r1", "ResourceParameters", "Role", r#"<bpsim:StringParameter value="Approver"/>"#),
        entry("r2", "ResourceParameters", "Availability", r#"<bpsim:BooleanParameter value="true"/>"#),
        entry("r3", "ResourceParameters", "Availability", r#"<bpsim:BooleanParameter value="true" validFor="night"/>"#),
    ];
    let simulation = of_entries("min", &entries.concat());
    let unread: Vec<(String, String, Why)> =
        simulation.unread("S1").into_iter().map(|unread| (unread.element, unread.parameter, unread.why)).collect();
    let expected = [
        ("p0.s1", "Condition", Why::Unused),
        ("p0.s2", "WaitTime", Why::Unused),
        ("p0.s3", "ProcessingTime", Why::Expression),
        ("p0.s4", "TriggerCount", Why::Enumeration),
        ("p0.s5", "TriggerCount", Why::Second),
        ("r1", "Role", Why::Unused),
        ("r3", "Availability", Why::Calendar),
    ];
    assert_eq!(unread, expected.map(|(element, parameter, why)| (element.to_owned(), parameter.to_owned(), why)));
    assert_eq!(simulation.value("S1", "p0.s5", Name::Arrivals).unwrap().value, Value::Arrivals(1));
    assert_eq!(simulation.kept("S1"), ["requests", "properties"]);
}

#[test]
fn a_resource_that_is_not_there_has_the_quantity_0_until_one_is_set() {
    let group = r#"<bpsim:Availability><bpsim:BooleanParameter value="false"/></bpsim:Availability><bpsim:Quantity><bpsim:NumericParameter value="3"/></bpsim:Quantity>"#;
    let entry =
        format!(r#"<bpsim:ElementParameters elementRef="r1"><bpsim:ResourceParameters>{group}</bpsim:ResourceParameters></bpsim:ElementParameters>"#);
    let mut simulation = of_entries("min", &entry);
    assert_eq!(simulation.value("S1", "r1", Name::Quantity).unwrap().value, Value::Quantity(0));
    assert!(!simulation.set("S1", "r1", &Value::Quantity(0)).unwrap());
    assert!(simulation.set("S1", "r1", &Value::Quantity(3)).unwrap());
    assert_eq!(simulation.value("S1", "r1", Name::Quantity).unwrap().value, Value::Quantity(3));
    assert!(!text(&simulation).contains("Availability"));
    let mut simulation = of_entries("min", &entry);
    assert!(simulation.clear("S1", "r1", Name::Quantity).unwrap());
    assert_eq!(text(&simulation), text(&of_entries("min", "")));
}
