//! What a formula in a box for a number comes to.

use diacraft_units::Unit;

use super::{is_formula, worked_out};
use crate::panes::measure::{parse_angle, parse_length, read_number};

#[test]
fn a_formula_comes_to_a_number_with_a_unit_that_a_person_could_type() {
    for (formula, number, unit) in [
        ("=MAX(1,2)", 2.0, ""),
        (" = 10 / 4", 2.5, ""),
        ("=SQRT(16)", 4.0, ""),
        ("=MAX(1 in, 2 cm)", 1.0, "in"),
        ("=2.5 in + 2.54 cm", 3.5, "in"),
        ("=MIN(90 deg, 1.5707963267949 rad)", 90.0, "deg"),
        ("=-0.0000001", -0.000_000_1, ""),
    ] {
        let text = worked_out(formula).unwrap_or_else(|words| panic!("{formula}: {words}"));
        let (read, read_unit) = text.split_once(' ').unwrap_or((&text, ""));
        let read: f64 = read.parse().unwrap_or_else(|_| panic!("{formula}: {text}"));
        assert!((read - number).abs() < 1.0e-9 && read_unit == unit, "{formula}: {text}");
    }
}

#[test]
fn a_formula_that_comes_to_no_number_is_refused_in_words() {
    for (formula, words) in [
        ("=", "The formula cannot be read: "),
        ("=MAX(1,", "The formula cannot be read: "),
        ("=1.2.3", "The formula cannot be read: "),
        ("=1/0", "The formula gives #DIV/0!."),
        ("=Height*2", "A formula in this box takes numbers and functions, and no name of a cell."),
        ("=MAX(1 in, Sheet.5!Width)", "A formula in this box takes numbers"),
        ("=User.Rate", "A formula in this box takes numbers"),
        ("=\"ten\"", "The formula gives no number."),
        ("=NOSUCHFUNCTION(1)", "DiaCraft cannot work out this formula."),
    ] {
        let refused = worked_out(formula).expect_err(formula);
        assert!(refused.starts_with(words) && refused.ends_with('.'), "{formula}: {refused}");
    }
}

/// The readers of the boxes take a formula, a number without a unit in the unit of the box.
#[test]
fn each_reader_of_a_box_takes_a_formula() {
    assert!(is_formula(" =1") && !is_formula("1=1") && !is_formula(""));
    let near = |read: f64, wanted: f64| (read - wanted).abs() < 1.0e-9;
    assert!(near(parse_length("=MAX(1, 2)", Unit::Centimetre).unwrap(), 2.0 / 2.54));
    assert!(near(parse_length("=MAX(1 in, 2 in)", Unit::Millimetre).unwrap(), 2.0));
    assert!(near(parse_angle("=45 * 2").unwrap(), 90.0));
    assert!(near(read_number(" =10/4 ").unwrap(), 2.5));
    assert_eq!(read_number("=2 in"), None, "a box that takes no unit");
    assert!(parse_length("=90 deg", Unit::Inch).is_err(), "an angle is no length");
    assert!(parse_length("MAX(1, 2)", Unit::Inch).is_err(), "no equals sign, no formula");
}
