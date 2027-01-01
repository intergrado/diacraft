//! The two lists of the Rounding presets, and the unit that picks one.

use super::*;

#[test]
fn the_metric_presets_are_eight_named_lengths_in_millimetres() {
    let millimetres = [0.0, 2.0, 3.0, 4.0, 5.0, 8.0, 10.0, 12.0];
    assert_eq!(METRIC.len(), millimetres.len(), "eight presets on a metric page");
    for (preset, mm) in METRIC.iter().zip(millimetres) {
        assert_eq!(micro(preset.inches), micro((mm / 25.4_f64 * 1.0e6).round() / 1.0e6), "{}", preset.label);
    }
    assert_eq!(micro(METRIC[1].inches), 78_740, "2 mm is 0.078740 in");
}

#[test]
fn the_imperial_presets_are_eight_sixteenths_of_an_inch_on_paper() {
    let sixteenths = [0, 1, 2, 3, 4, 5, 6, 7];
    assert_eq!(IMPERIAL.len(), sixteenths.len(), "eight presets on a page in inches or feet");
    for (preset, sixteenths) in IMPERIAL.iter().zip(sixteenths) {
        assert_eq!(micro(preset.inches), micro(f64::from(sixteenths) / 16.0), "{}", preset.label);
    }
}

#[test]
fn the_presets_have_their_eight_names_in_order() {
    let names = [
        "No rounding",
        "Least rounding",
        "Very small rounding",
        "Small rounding",
        "Medium rounding",
        "Large rounding",
        "Very large rounding",
        "Most rounding",
    ];
    let imperial: Vec<&str> = IMPERIAL.iter().map(|preset| preset.label).collect();
    assert_eq!(imperial.as_slice(), names.as_slice(), "the names on a page in inches or feet");
    let metric: Vec<&str> = METRIC.iter().map(|preset| preset.label).collect();
    assert_eq!(metric.as_slice(), names.as_slice(), "the names on a metric page");
}

#[test]
fn a_page_in_inches_or_feet_offers_inches_and_a_metric_one_millimetres() {
    for unit in [Unit::Inch, Unit::Foot, Unit::InchFine] {
        assert_eq!(presets_for(unit)[1].label, "Least rounding", "{unit:?}");
    }
    for unit in [Unit::Millimetre, Unit::Centimetre, Unit::Metre] {
        assert_eq!(presets_for(unit)[1].label, "Least rounding", "{unit:?}");
    }
}

#[test]
fn a_length_that_is_not_a_number_compares_as_nothing() {
    assert_eq!(micro(f64::NAN), 0);
    assert_eq!(micro(0.125), 125_000);
}
