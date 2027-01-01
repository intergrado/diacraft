//! The dates a published archive file states: the drawing's own.

use craft_pdf::write::backend::metadata::DateTime as FileDate;
use diacraft_doc::DocProps;
use jiff::Timestamp;
use jiff::civil::DateTime;
use jiff::tz::TimeZone;

/// When a drawing was made and when it was last saved. An archive file has to state both: one stands for the other, and the time now for a drawing that states neither.
pub(super) fn dates(props: &DocProps) -> (Option<FileDate>, Option<FileDate>) {
    let (created, modified) = (props.created.as_deref().and_then(date_of), props.modified.as_deref().and_then(date_of));
    let created = created.or(modified).or_else(now);
    (created, modified.or(created))
}

/// The date of a property as a file holds it: a time in UTC, a time with no zone, which is taken for one in UTC, or a day.
fn date_of(text: &str) -> Option<FileDate> {
    let text = text.trim();
    let at = text.parse::<Timestamp>().ok().map(utc).or_else(|| text.parse::<DateTime>().ok())?;
    in_file(at)
}

fn now() -> Option<FileDate> {
    let since = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).ok()?;
    let at = Timestamp::from_second(i64::try_from(since.as_secs()).ok()?).ok()?;
    in_file(utc(at))
}

fn utc(at: Timestamp) -> DateTime {
    TimeZone::UTC.to_datetime(at)
}

/// `at`, in UTC, as a file holds it; `None` before the year 1, which a file cannot hold.
fn in_file(at: DateTime) -> Option<FileDate> {
    let part = |value: i8| u8::try_from(value).ok();
    let year = u16::try_from(at.year()).ok().filter(|year| *year > 0)?;
    let day = FileDate::new(year).month(part(at.month())?).day(part(at.day())?);
    Some(day.hour(part(at.hour())?).minute(part(at.minute())?).second(part(at.second())?).utc_offset_hour(0).utc_offset_minute(0))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/pdf/src/publish/dates/tests.rs"]
mod tests;
