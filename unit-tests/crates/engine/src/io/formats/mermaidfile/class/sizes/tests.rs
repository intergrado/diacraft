use super::{Lengths, MEMBER_HEIGHT, width};
use crate::stencil::Units;

const MM: f64 = 1.0 / 25.4;

fn assert_near(got: f64, want: f64) {
    assert!((got - want).abs() < 1.0e-9, "{got} is not {want}");
}

/// The class: three members and the separator between the attribute and the methods, under a name with no keyword.
fn height_of_v2(units: Units) -> f64 {
    let lengths = Lengths::of("uml-class.class", units);
    lengths.height(lengths.header(false, 0.0), 3.0 * MEMBER_HEIGHT + lengths.separator)
}

#[test]
fn a_class_is_as_tall_as_its_list_lays_it_out_on_both_units() {
    assert_near(height_of_v2(Units::Metric), 33.1285 * MM);
    assert_near(height_of_v2(Units::Us), 1.28125);
}

#[test]
fn an_empty_class_is_its_header_and_two_margins() {
    let metric = Lengths::of("uml-class.class", Units::Metric);
    assert_near(metric.height(metric.header(false, 0.0), 0.0), 13.0785 * MM);
}

#[test]
fn only_the_us_class_has_lengths_of_its_own() {
    assert!(Lengths::of("uml-class.class", Units::Us).is_us_class);
    assert!(!Lengths::of("uml-class.interface", Units::Us).is_us_class);
    assert_near(Lengths::of("uml-class.enumeration", Units::Us).margin, MM);
}

#[test]
fn a_keyword_line_and_a_name_of_two_lines_grow_the_header() {
    let lengths = Lengths::of("uml-class.class", Units::Metric);
    assert_near(lengths.header(true, 0.0), 15.1368 * MM);
    assert_near(lengths.header(false, 17.0 * MM), 17.0 * MM);
    assert_near(lengths.header(true, 17.0 * MM), 22.6457 * MM);
}

#[test]
fn a_class_is_as_wide_as_its_widest_text_between_its_master_and_six_inches() {
    assert_near(width(2.5, 1.0), 2.5);
    assert_near(width(2.5, 3.0), 3.25);
    assert_near(width(2.5, 9.0), 6.0);
}
