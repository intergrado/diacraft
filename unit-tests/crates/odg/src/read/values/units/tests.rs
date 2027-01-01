use super::*;

#[test]
fn lengths_read_strictly() {
    assert_eq!(length("29.7cm").map(|l| l.inches), Some(29.7 / 2.54));
    assert_eq!(length("-0.8cm").map(|l| l.inches), Some(-0.8 / 2.54));
    assert_eq!(length(".5in").map(|l| l.inches), Some(0.5));
    assert_eq!(length("12pt").map(|l| (l.inches, l.unit)), Some((12.0 / 72.0, LenUnit::Pt)));
    assert_eq!(length("1pc").map(|l| l.inches), Some(1.0 / 6.0));
    assert_eq!(length("96px").map(|l| l.inches), Some(1.0));
    for bad in ["1", "1e2cm", "+1cm", " 1cm", "1 cm", "cm", "-cm", ".cm", "1.2.3cm", "1CM", "nancm", "infcm", "1.5e3cm", "x.5cm", "1.e2cm"] {
        assert_eq!(length(bad), None, "{bad}");
    }
}

#[test]
fn percents_colours_and_angles() {
    assert_eq!(percent("60%"), Some(60.0));
    assert_eq!(percent("-25.0%"), Some(-25.0));
    assert_eq!(percent("60"), None);
    assert_eq!(colour("#e0ecf8").as_deref(), Some("#E0ECF8"));
    assert_eq!(colour("#e0ecf"), None);
    assert_eq!(colour("e0ecf8"), None);
    assert_eq!(rgb("#ff8001"), Some([255, 128, 1]));
    assert_eq!(angle_degrees("60"), Some(60.0));
    assert_eq!(angle_degrees("90deg"), Some(90.0));
    assert_eq!(angle_degrees("100grad"), Some(90.0));
    assert!((angle_degrees("3.141592653589793rad").unwrap_or(0.0) - 180.0).abs() < 1e-9);
    assert_eq!(number_any("-1.5e3"), Some(-1500.0));
    assert_eq!(number_any("12"), Some(12.0));
    assert_eq!(number_any("1e+5"), Some(100_000.0));
    assert_eq!(number_any("2E-1"), Some(0.2));
    assert_eq!(boolean("false"), Some(false));
    assert_eq!(boolean("true"), Some(true));
    assert_eq!(boolean("1"), None);
    assert_eq!(number_any("1e"), None);
    assert_eq!(number_any("."), None);
    assert_eq!(number_any(".5"), Some(0.5), "a fraction with no whole part");
    assert_eq!(number_any("-.25e1"), Some(-2.5));
    assert_eq!(integer("-12"), Some(-12));
    assert_eq!(integer("+12"), Some(12));
    for bad in ["1.0", "", "-", "+", "1a", "--1", "+-1", " 1"] {
        assert_eq!(integer(bad), None, "{bad}");
    }
}

#[test]
fn a_date_and_a_time_value_read_strictly() {
    for (text, time, want) in [
        ("2026-03-04", false, "2026-03-04T00:00:00"),
        ("2024-02-29", false, "2024-02-29T00:00:00"),
        ("0000-01-01", false, "0000-01-01T00:00:00"),
        ("9999-12-31T23:59:59.999999999Z", false, "9999-12-31T23:59:59"),
        ("2026-03-04-05:00", false, "2026-03-04T00:00:00"),
        ("2026-03-04T10:20:30+14:00", true, "2026-03-04T10:20:30"),
        ("00:00:00", true, "1899-12-30T00:00:00"),
    ] {
        let canonical = date_time(text, time).unwrap();
        assert_eq!(canonical, want, "{text}");
        assert_eq!(date_time(&canonical, false).as_deref(), Some(want));
    }
    let bad = [
        "",
        "Z",
        "+01:00",
        "2026",
        "2026-03",
        "2026-03-04T",
        "T10:20:30",
        "2026-3-04",
        "26-03-04",
        "-2026-03-04",
        "12026-03-04",
        "2026-02-29",
        "2026-00-10",
        "2026-13-01",
        "2026-03-32",
        "2026-03-04 10:20:30",
        "2026-03-04T10:20",
        "2026-03-04T10:20:30.",
        "2026-03-04T10:20:30.5x",
        "2026-03-04T24:00:00",
        "2026-03-04T10:60:00",
        "2026-03-04T10:20:60",
        "2026-03-04T10:20:30+0100",
        "2026-03-04T10:20:30ZZ",
        "２０２６-03-04",
        "2026-03-04é",
        "é",
        "éééééé",
    ];
    for text in bad {
        assert_eq!(date_time(text, false), None, "{text:?}");
        assert_eq!(date_time(text, true), None, "{text:?} as a time");
    }
    // A time of day alone is a time's value and no date's.
    assert_eq!(date_time("10:20:30", false), None);
    // A value that is a megabyte long is no date, and costs one pass.
    assert_eq!(date_time(&"1".repeat(1 << 20), false), None);
    assert_eq!(date_time(&format!("2026-03-04T10:20:30.{}", "1".repeat(1 << 20)), false).as_deref(), Some("2026-03-04T10:20:30"));
}

/// A cell holds a day and whole seconds, so a value with a zone or a fraction says more than what is read of it.
#[test]
fn a_date_and_a_time_value_are_read_whole_without_a_zone_and_a_fraction() {
    for (text, time) in [
        ("2026-03-04", false),
        ("2026-03-04T00:00:00", false),
        ("2026-03-04T10:20:30", false),
        ("15:28:00", true),
        ("00:00:00", true),
        ("1899-12-30T15:28:00", true),
    ] {
        assert!(is_date_time_read_whole(text, time), "{text}");
    }
    for (text, time) in [
        ("", false),
        ("2026-02-30", false),
        ("15:28:00", false),
        ("2026-03-04", true),
        ("2026-03-04Z", false),
        ("2026-03-04-05:00", false),
        ("2026-03-04T10:20:30.0", false),
        ("2026-03-04T10:20:30+14:00", true),
        ("15:28:00Z", true),
        ("15:28:00.25", true),
    ] {
        assert!(!is_date_time_read_whole(text, time), "{text}");
    }
}
