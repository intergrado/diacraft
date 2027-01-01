use super::*;

fn basis(side: Side, percent: bool) -> Basis {
    Basis { side, percent }
}

fn number(text: &str) -> Option<TypedValue> {
    Some(TypedValue::Number(text.to_owned()))
}

#[test]
fn a_percentage_is_its_number_on_a_percent_field_and_a_hundredth_of_it_on_another_number_field() {
    assert_eq!(typed_value("50%", &basis(Side::Number, true)), number("50"));
    assert_eq!(typed_value("50%", &basis(Side::Number, false)), number("0.5"));
    assert_eq!(typed_value("50 %", &basis(Side::Number, true)), number("50"), "one space is allowed");
    assert_eq!(typed_value("50 %", &basis(Side::Number, false)), number("0.5"));
    assert_eq!(typed_value("-20%", &basis(Side::Number, false)), number("-0.2"));
    assert_eq!(typed_value("33.3%", &basis(Side::Number, false)), number("0.333"));
    assert_eq!(typed_value("50%", &basis(Side::Dynamic, false)), number("0.5"), "an expression's value is read as a plain number field's");
    assert_eq!(typed_value("50%", &basis(Side::Text, false)), None);
    assert_eq!(typed_value("50%", &basis(Side::Date, false)), None);
}

#[test]
fn another_unit_or_form_than_a_percentage_is_no_number() {
    for text in ["50  %", "50 percent", "%", " %", "x%", "50%%", "%50", "5 in", "1,5%"] {
        assert_eq!(typed_value(text, &basis(Side::Number, false)), None, "{text:?}");
        assert_eq!(typed_value(text, &basis(Side::Number, true)), None, "{text:?}");
    }
}

#[test]
fn a_date_is_a_day_on_a_date_field_alone() {
    // 46357 is 2026-12-01 counted from 30 December 1899.
    assert_eq!(typed_value("2026-12-01", &basis(Side::Date, false)), Some(TypedValue::Day(46357.0)));
    assert_eq!(typed_value("2026-12-01 16:30", &basis(Side::Date, false)), Some(TypedValue::Day(46357.0)), "a time after the date is left");
    for side in [Side::Number, Side::Text, Side::Dynamic] {
        assert_eq!(typed_value("2026-12-01", &basis(side, false)), None, "{side:?}");
    }
    assert_eq!(typed_value("2026-13-01", &basis(Side::Date, false)), None);
    assert_eq!(typed_value("tomorrow", &basis(Side::Date, false)), None);
}

#[test]
fn a_plain_number_stays_as_typed_on_every_field() {
    for side in [Side::Number, Side::Date, Side::Text, Side::Dynamic] {
        for percent in [false, true] {
            for text in ["1e2", "-3", "50", "40.0"] {
                assert_eq!(typed_value(text, &basis(side, percent)), number(text), "{text} on {side:?}");
            }
            for text in [" 5", "5 ", ""] {
                assert_eq!(typed_value(text, &basis(side, percent)), None, "{text:?} is no literal");
            }
        }
    }
}
