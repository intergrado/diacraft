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
fn durations_and_currencies_are_read_with_their_words() {
    let days = |t: &str| duration_of(t).map(|q| q.stored);
    assert_eq!(days("2"), Some(2.0));
    assert_eq!(days("1 week"), Some(7.0));
    assert_eq!(days("48 h"), Some(2.0));
    assert_eq!(duration_of("3 fortnights"), None);
    assert_eq!(duration_of("x"), None);
    assert_eq!(duration_of(""), None);
    assert_eq!(currency_of("$1,234.5").map(|c| c.0), Some(1234.5));
    assert_eq!(currency_of("12.50 EUR").and_then(|c| c.1).map(|c| c.code), Some("EUR"));
    assert_eq!(currency_of("12.50 ZZZ"), None, "a code nobody lists");
    assert_eq!(currency_of("lots"), None);
    assert_eq!(currency_of("-5").map(|c| c.0), Some(-5.0));
}
