use super::*;

fn of(kind: ColumnType, text: &str) -> KeyValue {
    KeyValue::of(kind, &Some(text.into()))
}

#[test]
fn numbers_compare_as_numbers_and_texts_with_case() {
    assert_eq!(of(ColumnType::Number, "7"), of(ColumnType::Number, " 7.0"));
    assert_eq!(of(ColumnType::Number, "-0"), of(ColumnType::Number, "0"));
    assert_eq!(of(ColumnType::Number, "1E+20"), of(ColumnType::Number, "100000000000000000000"));
    assert_eq!(of(ColumnType::Number, "10000000000000000"), of(ColumnType::Number, "1e16"));
    assert_ne!(of(ColumnType::String, "7"), of(ColumnType::String, "7.0"));
    assert_ne!(of(ColumnType::String, "a"), of(ColumnType::String, "A"));
    assert_eq!(KeyValue::of(ColumnType::Number, &None), KeyValue::Blank);
}

/// Two identifiers that one float stands for are two keys, in each type of number.
#[test]
fn long_identifiers_that_share_a_float_are_keys_of_their_own() {
    for kind in [ColumnType::Number, ColumnType::Currency, ColumnType::Duration] {
        for [one, other] in [
            ["9007199254740992", "9007199254740993"],
            ["-9007199254740992", "-9007199254740993"],
            ["12345678901234567", "12345678901234568"],
            ["18446744073709551615", "18446744073709551616"],
        ] {
            assert_eq!(one.parse::<f64>(), other.parse::<f64>());
            assert_ne!(of(kind, one), of(kind, other), "{one} and {other}");
            assert_eq!(of(kind, one), of(kind, one));
        }
    }
}
