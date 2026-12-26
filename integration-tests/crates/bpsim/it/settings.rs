//! What a scenario takes for itself.

use diacraft_bpsim::{Changes, Problem, Settings, Simulation};
use diacraft_sim::{Level, Span, TimeUnit};
use jiff::civil::date;

use crate::support::{of_scenarios, reopened, text};

fn days(value: f64) -> Span {
    Span { value, unit: TimeUnit::Day }
}

#[test]
fn a_new_scenario_has_the_defaults() {
    let mut simulation = Simulation::new("dc");
    simulation.add_scenario(None, None).unwrap();
    let expected = Settings {
        name: "Scenario 1".into(),
        description: String::new(),
        author: String::new(),
        version: String::new(),
        level: Level::Validation,
        start: None,
        duration: None,
        time_unit: TimeUnit::Minute,
        currency: "USD".into(),
        seed: 1,
        replications: 1,
        warm_up: None,
    };
    assert_eq!(simulation.settings("S1"), Some(expected.clone()));
    assert_eq!(simulation.settings("S2"), None);
    let bare = of_scenarios(r#"<bpsim:Scenario id="S1" name="Scenario 1"/>"#);
    assert_eq!(bare.settings("S1"), Some(expected));
}

#[test]
fn every_setting_is_written_and_read_again() {
    let mut simulation = Simulation::new("dc");
    simulation.add_scenario(None, None).unwrap();
    let changes = Changes {
        name: Some("Two clerks".into()),
        description: Some("A < B\n& C".into()),
        author: Some("A person".into()),
        version: Some("2".into()),
        level: Some(Level::Time),
        start: Some(Some(date(2026, 1, 5).at(8, 0, 0, 0))),
        duration: Some(Some(Span { value: 1.5, unit: TimeUnit::Day })),
        time_unit: Some(TimeUnit::Hour),
        currency: Some("EUR".into()),
        seed: Some(i64::MIN),
        replications: Some(1_000),
        warm_up: Some(Some(Span { value: 0.25, unit: TimeUnit::Second })),
    };
    assert!(simulation.set_settings("S1", &changes).unwrap());
    let own = r#"<bpsim:ScenarioParameters seed="-9223372036854775808" baseTimeUnit="hour" baseCurrencyUnit="EUR" replication="1000"><bpsim:Start><bpsim:DateTimeParameter value="2026-01-05T08:00:00Z"/></bpsim:Start><bpsim:Duration><bpsim:DurationParameter value="P1DT12H"/></bpsim:Duration><bpsim:Warmup><bpsim:DurationParameter value="PT0.25S"/></bpsim:Warmup></bpsim:ScenarioParameters>"#;
    assert!(text(&simulation).contains(own), "{}", text(&simulation));
    let settings = reopened(&simulation).settings("S1").unwrap();
    assert_eq!((settings.name.as_str(), settings.description.as_str()), ("Two clerks", "A < B\n& C"));
    assert_eq!((settings.seed, settings.replications, settings.currency.as_str(), settings.level), (i64::MIN, 1_000, "EUR", Level::Time));
    assert_eq!(settings.start, Some(date(2026, 1, 5).at(8, 0, 0, 0)));
    assert_eq!(settings.duration, Some(Span { value: 36.0, unit: TimeUnit::Hour }));
    assert_eq!(settings.warm_up, Some(Span { value: 250.0, unit: TimeUnit::Millisecond }));

    let cleared = Changes { description: Some(String::new()), start: Some(None), duration: Some(None), warm_up: Some(None), ..Changes::default() };
    assert!(simulation.set_settings("S1", &cleared).unwrap());
    let settings = simulation.settings("S1").unwrap();
    assert_eq!((settings.description.as_str(), settings.start, settings.duration, settings.warm_up), ("", None, None, None));
    assert_eq!(reopened(&simulation), simulation);
}

#[test]
fn a_setting_that_breaks_a_rule_is_refused_in_words() {
    let mut simulation = of_scenarios(r#"<bpsim:Scenario id="S1" name="Today"/><bpsim:Scenario id="S2" name="Tomorrow"/>"#);
    let before = simulation.clone();
    let none = Changes::default;
    let refused = [
        (Changes { name: Some("tomorrow".into()), ..none() }, "Another scenario is named Tomorrow."),
        (Changes { name: Some(String::new()), ..none() }, "A scenario's name has 1 to 255 characters."),
        (Changes { name: Some("n".repeat(256)), ..none() }, "A scenario's name has 1 to 255 characters."),
        (Changes { description: Some("n".repeat(4_097)), ..none() }, "A description has at most 4,096 characters."),
        (Changes { author: Some("n".repeat(256)), ..none() }, "An author has at most 255 characters."),
        (Changes { version: Some("n".repeat(256)), ..none() }, "A version has at most 255 characters."),
        (Changes { name: Some("a\u{0}b".into()), ..none() }, "The text holds a character that a file cannot keep."),
        (Changes { currency: Some("usd".into()), ..none() }, "A currency is three letters from A to Z."),
        (Changes { replications: Some(0), ..none() }, "Replications are a whole number from 1 to 1,000."),
        (Changes { replications: Some(1_001), ..none() }, "Replications are a whole number from 1 to 1,000."),
        (Changes { duration: Some(Some(days(0.0))), ..none() }, "A duration is above 0 and at most 36,500 days."),
        (Changes { duration: Some(Some(days(1e-300))), ..none() }, "A duration is above 0 and at most 36,500 days."),
        (Changes { duration: Some(Some(days(36_501.0))), ..none() }, "A duration is above 0 and at most 36,500 days."),
        (Changes { warm_up: Some(Some(days(-1.0))), ..none() }, "A time is from 0 to 36,500 days."),
        (
            Changes { duration: Some(Some(days(1.0))), warm_up: Some(Some(Span { value: 24.0, unit: TimeUnit::Hour })), ..none() },
            "The warm-up is as long as the run.",
        ),
    ];
    for (changes, words) in refused {
        assert_eq!(simulation.set_settings("S1", &changes).unwrap_err().to_string(), words);
    }
    assert_eq!(simulation, before);
    assert!(simulation.set_settings("S1", &Changes { name: Some("TODAY".into()), ..none() }).unwrap(), "its own name in other letters");
    assert_eq!(simulation.set_settings("S9", &none()), Err(Problem::NoScenario("S9".into())));
}

#[test]
fn a_file_with_a_warm_up_as_long_as_the_run_is_kept_and_can_be_edited() {
    let mut simulation = of_scenarios(
        r#"<bpsim:Scenario id="S1"><bpsim:ScenarioParameters><bpsim:Duration><bpsim:DurationParameter value="P1D"/></bpsim:Duration><bpsim:Warmup><bpsim:DurationParameter value="P1M"/></bpsim:Warmup></bpsim:ScenarioParameters></bpsim:Scenario>"#,
    );
    assert_eq!(simulation.settings("S1").unwrap().warm_up, Some(days(30.0)));
    assert!(simulation.set_settings("S1", &Changes { seed: Some(7), ..Changes::default() }).unwrap());
    assert!(!simulation.set_settings("S1", &Changes { warm_up: Some(Some(days(30.0))), ..Changes::default() }).unwrap());
    assert!(text(&simulation).contains(r#"value="P1M""#), "the text stays until the value is edited");
}

#[test]
fn a_scenario_without_a_level_has_one_by_what_it_holds() {
    let entry = |group: &str, parameter: &str, value: &str| {
        format!(
            r#"<bpsim:ElementParameters elementRef="p0.s1"><bpsim:{group}><bpsim:{parameter}><bpsim:NumericParameter value="{value}"/></bpsim:{parameter}></bpsim:{group}></bpsim:ElementParameters>"#
        )
    };
    let extension = |level: &str| format!(r#"<bpsim:VendorExtension name="app.diacraft"><dc:scenario level="{level}"/></bpsim:VendorExtension>"#);
    let time = entry("TimeParameters", "ProcessingTime", "1");
    let rows = [
        (String::new(), Level::Validation),
        (entry("ControlParameters", "TriggerCount", "5"), Level::Validation),
        (entry("ControlParameters", "InterTriggerTimer", "0"), Level::Validation),
        (entry("ControlParameters", "InterTriggerTimer", "1"), Level::Time),
        (time.clone(), Level::Time),
        (entry("ResourceParameters", "Quantity", "1"), Level::Resources),
        (entry("CostParameters", "FixedCost", "1"), Level::Resources),
        (format!("{time}{}", extension("1")), Level::Validation),
        (format!("{time}{}", extension("4")), Level::Time),
        (format!(r#"{time}<bpsim:VendorExtension name="app.diacraft"/>{}{}"#, extension("3"), extension("1")), Level::Resources),
    ];
    for (inside, level) in rows {
        let simulation = of_scenarios(&format!(r#"<bpsim:Scenario id="S1">{inside}</bpsim:Scenario>"#));
        assert_eq!(simulation.scenarios()[0].level, level, "{inside}");
    }
}

#[test]
fn the_level_is_stated_in_the_extension_that_is_read() {
    let extensions = r#"<bpsim:VendorExtension name="app.diacraft"/><bpsim:VendorExtension name="app.diacraft"><dc:scenario level="3"/></bpsim:VendorExtension><bpsim:VendorExtension name="app.diacraft"><dc:scenario level="1"/></bpsim:VendorExtension>"#;
    let mut simulation = of_scenarios(&format!(r#"<bpsim:Scenario id="S1">{extensions}</bpsim:Scenario>"#));
    assert!(simulation.set_settings("S1", &Changes { level: Some(Level::Time), ..Changes::default() }).unwrap());
    assert!(text(&simulation).contains(&extensions.replace(r#"level="3""#, r#"level="2""#)));
    assert_eq!(reopened(&simulation), simulation);
}
