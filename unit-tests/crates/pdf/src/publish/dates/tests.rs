use std::sync::Arc;

use super::*;

fn day(year: u16, month: u8, day: u8) -> FileDate {
    FileDate::new(year).month(month).day(day).hour(0).minute(0).second(0).utc_offset_hour(0).utc_offset_minute(0)
}

fn props(created: Option<&str>, modified: Option<&str>) -> DocProps {
    DocProps { created: created.map(Arc::from), modified: modified.map(Arc::from), ..DocProps::default() }
}

#[test]
fn a_date_is_read_as_a_time_in_utc_a_time_or_a_day() {
    let at = day(2031, 3, 7).hour(20).minute(5).second(9);
    assert_eq!(date_of("2031-03-07T20:05:09Z"), Some(at));
    assert_eq!(date_of(" 2031-03-07T22:05:09+02:00 "), Some(at), "in UTC");
    assert_eq!(date_of("2031-03-07T20:05:09"), Some(at));
    assert_eq!(date_of("2031-03-07"), Some(day(2031, 3, 7)));
    for text in ["", "yesterday", "2031-13-07", "-000004-03-07"] {
        assert_eq!(date_of(text), None, "{text}");
    }
}

#[test]
fn one_date_of_the_drawing_stands_for_the_other() {
    let (first, last) = (Some(day(2030, 1, 2)), Some(day(2031, 3, 7)));
    assert_eq!(dates(&props(Some("2030-01-02"), Some("2031-03-07"))), (first, last));
    assert_eq!(dates(&props(Some("2030-01-02"), None)), (first, first));
    assert_eq!(dates(&props(None, Some("2031-03-07"))), (last, last));
}

#[test]
fn a_drawing_with_no_date_is_dated_now() {
    let (created, modified) = dates(&props(None, Some("never")));
    assert!(created.is_some());
    assert_eq!(created, modified);
}
