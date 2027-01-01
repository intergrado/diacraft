use diacraft_engine::simulation::{Cell, TimeUnit};

use super::*;

#[test]
fn a_time_is_told_in_the_two_longest_units_it_holds() {
    let told = |time, unit| shown(&Cell::Time(time), unit);
    assert_eq!(told(90.0, TimeUnit::Minute), "1 h 30 min");
    assert_eq!(told(29.5, TimeUnit::Minute), "29 min 30 s");
    assert_eq!(told(59.0, TimeUnit::Minute), "59 min");
    assert_eq!(told(25.0, TimeUnit::Hour), "1 d 1 h");
    assert_eq!(told(0.0, TimeUnit::Minute), "0 min");
    assert_eq!(told(0.5, TimeUnit::Second), "500 ms");
    assert_eq!(told(3_599_994.0, TimeUnit::Millisecond), "1 h", "rounding makes one of the longer unit");
    assert_eq!(told(-1.0, TimeUnit::Minute), "-1 min", "a number that is no length of time stays a number");
}

#[test]
fn money_has_two_decimals_and_a_share_is_a_percentage() {
    let told = |cell| shown(&cell, TimeUnit::Minute);
    assert_eq!(told(Cell::Money(12.0)), "12.00");
    assert_eq!(told(Cell::Money(1_234_567.5)), "1,234,567.50");
    assert_eq!(told(Cell::Money(-2.5)), "-2.50");
    assert_eq!(told(Cell::Money(-0.001)), "0.00");
    assert_eq!(told(Cell::Share(1.0)), "100.0 %");
    assert_eq!(told(Cell::Share(0.295)), "29.5 %");
    assert_eq!(told(Cell::Count(12_345)), "12,345");
    assert_eq!(told(Cell::None), "");
}

#[test]
fn the_exact_number_of_a_time_or_an_amount_has_its_unit() {
    let told = |cell| exact(&cell, TimeUnit::Minute, "USD");
    assert_eq!(told(Cell::Time(29.5)).as_deref(), Some("29.5 min"));
    assert_eq!(told(Cell::Money(6.0)).as_deref(), Some("6 USD"));
    assert_eq!(told(Cell::Share(0.5)), None);
    assert_eq!(number(0.1 + 0.2), "0.3");
    assert_eq!(number(1234.5), "1234.5");
}
