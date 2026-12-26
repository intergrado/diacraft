use super::*;

use diacraft_units::Unit;

use crate::panes::measure::parse_length;

#[test]
fn it_opens_with_an_inch_across_and_half_an_inch_up_and_the_same_offset_as_a_distance_and_an_angle() {
    let d = Draft::starting(false, Unit::Inch, 1.0, 0.5);
    assert_eq!(
        (d.x.as_str(), d.y.as_str(), d.distance.as_str(), d.angle.as_str(), d.polar, d.duplicate),
        ("1 in", "0.5 in", "1.11803 in", "26.56505 deg", false, false)
    );
}

#[test]
fn a_metric_page_opens_at_25_mm_and_12_5_mm_on_the_direction_kept() {
    let d = Draft::starting(true, Unit::Millimetre, 25.0 / 25.4, 12.5 / 25.4);
    assert_eq!(
        (d.x.as_str(), d.y.as_str(), d.distance.as_str(), d.angle.as_str(), d.polar),
        ("25 mm", "12.5 mm", "27.95085 mm", "26.56505 deg", true)
    );
}

#[test]
fn the_offer_in_feet_and_inches_reads_back_as_the_same_offset() {
    let d = Draft::starting(false, Unit::FeetInches, 1.0, 0.5);
    let across = parse_length(&d.x, Unit::FeetInches).unwrap();
    let distance = parse_length(&d.distance, Unit::FeetInches).unwrap();
    assert!((across - 1.0).abs() < 1.0e-9 && (distance - 1.118).abs() < 1.0e-3, "{} / {}", d.x, d.distance);
}

#[test]
fn the_offer_is_the_width_across_and_the_height_up_and_the_same_offset() {
    for (width, height, want) in [
        (2.0, 0.75, ["2 in", "0.75 in", "2.136 in", "20.55605 deg"]),
        (2.0, 3.0, ["2 in", "3 in", "3.60555 in", "56.30993 deg"]),
        (2.0, 0.0, ["2 in", "0 in", "2 in", "0 deg"]),
    ] {
        let d = Draft::starting(false, Unit::Inch, width, height);
        assert_eq!([d.x.as_str(), d.y.as_str(), d.distance.as_str(), d.angle.as_str()], want, "{width} by {height}");
    }
}
