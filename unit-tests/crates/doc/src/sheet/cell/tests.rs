use super::*;

fn constant(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

#[test]
fn a_number_is_a_constant_rounded_to_nine_places_with_no_unit() {
    assert_eq!(Cell::number(0.1 + 0.2), constant("0.3"));
    assert_eq!(Cell::number(f64::NAN), constant("0"));
}

#[test]
fn a_length_in_inches_has_the_unit_of_inches() {
    assert_eq!(Cell::inches(2.5), constant("2.5").with_unit("IN"));
}

#[test]
fn an_angle_in_radians_is_shown_in_degrees() {
    assert_eq!(Cell::angle(std::f64::consts::FRAC_PI_2), constant("1.570796327").with_unit("DEG"));
}

#[test]
fn a_text_is_a_constant_of_exactly_that_text() {
    assert_eq!(Cell::text_constant("#FF0000"), constant("#FF0000"));
    assert_eq!(Cell::text_constant(""), constant(""));
}

#[test]
fn the_constant_text_of_a_cell_is_its_value_or_a_formula_that_is_a_text_alone() {
    assert_eq!(constant("abc").constant_text(), Some("abc"));
    assert_eq!(constant("").constant_text(), Some(""));
    assert_eq!(Cell::with_formula(r#""abc""#, None).constant_text(), Some("abc"));
    assert_eq!(Cell::with_formula(r#""a"&"b""#, Some(Value::from_text("ab"))).constant_text(), None);
    assert_eq!(Cell::inherited(Some(Value::from_text("abc"))).constant_text(), None);
    assert_eq!(Cell::default().constant_text(), None);
}
