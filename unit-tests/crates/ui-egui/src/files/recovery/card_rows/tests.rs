use super::*;

/// A copy's time is told as the list of recent drawings tells one: the time of day for today, Yesterday, the date before; details whose time cannot be read show it cut short.
#[test]
fn a_copy_s_time_is_told_as_the_recent_list_tells_one() {
    let now: Timestamp = "2026-12-12T12:00:00Z".parse().unwrap();
    let zone = TimeZone::UTC;
    assert_eq!(saved_words("2026-12-12T09:05:00Z", now, &zone), "09:05");
    assert_eq!(saved_words("2026-12-11T23:59:00Z", now, &zone), "Yesterday");
    assert_eq!(saved_words("2026-11-30T08:00:00Z", now, &zone), "2026-11-30");
    assert_eq!(saved_words("not a time", now, &zone), "not a time");
}

/// A kept version says when it was closed and the last day it is kept: seven days on.
#[test]
fn a_kept_version_says_when_it_was_closed_and_until_when_it_is_kept() {
    let zone = TimeZone::UTC;
    let closed: Timestamp = "2026-12-23T14:05:00Z".parse().unwrap();
    let at = |now: &str| closed_words(closed, now.parse().unwrap(), &zone);
    assert_eq!(at("2026-12-23T23:00:00Z"), "Closed today at 14:05, kept until 30 December");
    assert_eq!(at("2026-12-24T01:00:00Z"), "Closed yesterday at 14:05, kept until 30 December");
    assert_eq!(at("2026-12-28T01:00:00Z"), "Closed on 23 December, kept until 30 December");
}
