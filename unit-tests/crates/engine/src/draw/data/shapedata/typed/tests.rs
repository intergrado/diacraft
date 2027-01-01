use super::*;

#[test]
fn dates_are_read_in_the_forms_a_person_types() {
    assert_eq!(date_text("2026-03-04").as_deref(), Some("2026-03-04T00:00:00"));
    assert_eq!(date_text("2026-03-04 14:30").as_deref(), Some("2026-03-04T14:30:00"));
    assert_eq!(date_text("2026-03-04T14:30:15").as_deref(), Some("2026-03-04T14:30:15"));
    assert_eq!(date_text("3/4/2026").as_deref(), Some("2026-03-04T00:00:00"));
    assert_eq!(date_text("3/4/2026 2:30 pm").as_deref(), Some("2026-03-04T14:30:00"));
    assert_eq!(date_text("3/4/2026 12:05 AM").as_deref(), Some("2026-03-04T00:05:00"));
    assert_eq!(date_text("3/4/2026 12:05 PM").as_deref(), Some("2026-03-04T12:05:00"));
    for bad in
        ["", "3/4/26", "2026-3", "2026-03-04-05", "3/4/2026 25:00", "3/4/2026 13:00 pm", "3/4/2026 1:61", "a/b/cccc", "2026/03/04 x", "99999-01-01"]
    {
        assert_eq!(date_text(bad), None, "{bad}");
    }
    // The calendar says whether the day is one.
    assert!(iso_to_serial(&date_text("2026-02-30").unwrap()).is_none());
    assert!(iso_to_serial(&date_text("2/29/2028").unwrap()).is_some(), "2028 is a leap year");
    assert!(iso_to_serial(&date_text("2/29/2027").unwrap()).is_none());
}

#[test]
fn a_time_typed_into_a_time_alone_field_keeps_the_day_of_a_date_stored_as_a_number() {
    let got = coerce_in(Kind::Date, "{{HH:mm}}", "14:30", Some("DATE"), "46085.5", &[]).unwrap();
    assert_eq!(got, Stored::of("2026-03-04T14:30:00", Some("DATE")));
}

#[test]
fn durations_and_currencies_are_read_with_their_words() {
    let days = |t: &str| duration_of(t).map(|q| q.stored);
    assert_eq!(days("2"), Some(2.0));
    assert_eq!(days("1 week"), Some(7.0));
    assert_eq!(days("48 h"), Some(2.0));
    assert_eq!(duration_of("3 fortnights"), None);
    assert_eq!(duration_of("x"), None);
    assert_eq!(duration_of(""), None);
    assert_eq!(currency_of("$1,234.5", &[]).map(|c| c.0), Some(1234.5));
    assert_eq!(currency_of("12.50 EUR", &[]).and_then(|c| c.1).map(|c| c.code), Some("EUR"));
    assert_eq!(currency_of("12.50 ZZZ", &[]), None, "a code nobody lists");
    assert_eq!(currency_of("lots", &[]), None);
    assert_eq!(currency_of("-5", &[]).map(|c| c.0), Some(-5.0));
}

/// An amount typed or sent as the engine reads it: a comma is a mark of thousands where one can stand, and any other comma refuses the text.
#[test]
fn a_comma_in_an_amount_counts_only_where_a_mark_of_thousands_can_stand() {
    let amount = |text: &str| currency_of(text, &[]).map(|read| read.0);
    for (text, expected) in [
        ("12.50", 12.5),
        ("1,234", 1234.0),
        ("1.234", 1.234),
        ("0.234", 0.234),
        ("1,234.50", 1234.5),
        ("1,234,567", 1_234_567.0),
        ("12,345,678.9 EUR", 12_345_678.9),
        ("$-1,234.50", -1234.5),
        ("-999,999", -999_999.0),
        ("001,234", 1234.0),
    ] {
        assert_eq!(amount(text), Some(expected), "{text}");
    }
    for refused in [
        "12,50",
        "12,50 EUR",
        "$12,50",
        "0,234",
        "000,123",
        "1.234,50",
        "12,34.50",
        "12.34,50",
        "1234,567",
        "1,2345",
        "1,23,456",
        ",500",
        "1,",
        ",",
        "1,,234",
        "1,234.5,0",
        "1,234e3",
    ] {
        assert_eq!(currency_of(refused, &[]), None, "{refused}");
    }
}

#[test]
fn the_sign_of_a_currency_stands_before_the_amount_or_behind_it() {
    let code = |text: &str| currency_of(text, &[]).map(|(amount, currency)| (amount, currency.map(|c| c.code)));
    // With no system and no drawing, a sign that several currencies share stands for the one the specs name.
    for (text, of) in [
        ("$12.50", "USD"),
        ("$ 12.50", "USD"),
        ("12.50 $", "USD"),
        ("12.50\u{20ac}", "EUR"),
        ("12.50 \u{20ac}", "EUR"),
        ("12.50\u{a0}\u{20ac}", "EUR"),
        ("12.50\u{202f}\u{a3}", "GBP"),
        ("\u{a5}12.50", "JPY"),
    ] {
        assert_eq!(code(text), Some((12.5, Some(of))), "{text:?}");
    }
    assert_eq!(code("12.50 \u{20ac} EUR"), Some((12.5, Some("EUR"))), "a linked column puts its code behind the sign");
    for refused in ["$", "\u{20ac}", "12 $ 50", "12.50 %"] {
        assert_eq!(currency_of(refused, &[]), None, "{refused}");
    }
}

#[test]
fn the_window_refuses_an_amount_in_the_words_of_the_command() {
    let refused = coerce(Kind::Currency, "12,50", None, "", &[], None).unwrap_err();
    assert_eq!(refused, "\"12,50\" is not a currency amount ($1,234.50, 12.5, 12.50 EUR)");
    assert_eq!(crate::draw::shapedata::amount_refusal("Cost", "12,50"), format!("the value of \"Cost\": {refused}"));
}
