//! The sentences and values Refresh Data says of files and times: a file's path as the question shows it, a time of the last refresh, and the count of data sets refreshed.

use diacraft_engine::shown;
use diacraft_i18n::{tl, tn};

use super::{NAME_CHARS, PATH_SHOWN};

/// What the status bar says after a refresh that read `done` data sets.
pub(super) fn refreshed_words(done: usize) -> String {
    let done = u64::try_from(done).unwrap_or(u64::MAX);
    tn!(done, "Refreshed {n} data set.", "Refreshed {n} data sets.")
}

/// A file's path as the question before it is read shows it: all of it up to [`PATH_SHOWN`] characters, and past them its beginning and its end with a cut between, so that the file's name
/// is always there to be read. A control character or a mark that reorders text shows as an escape (`shown`), so the text on the screen is the path that is read.
pub(super) fn path_shown(path: &str) -> String {
    // An escape is up to ten characters long.
    let room = PATH_SHOWN.saturating_mul(10);
    let count = path.chars().count();
    if count <= PATH_SHOWN {
        return shown(path, room);
    }
    let half = PATH_SHOWN / 2;
    let head: String = path.chars().take(half).collect();
    let tail: String = path.chars().skip(count.saturating_sub(half)).collect();
    format!("{} ... {}", shown(&head, room), shown(&tail, room))
}

/// A time as a data set keeps it, `YYYY-MM-DDThh:mm:ss` in UTC, as the box shows it: the minute, in words that say the zone. A data set never read says Never.
pub(super) fn when_shown(time: Option<&str>) -> String {
    match time {
        Some(text) if !text.is_empty() => match text.get(..16) {
            Some(minute) => tl!("{time} UTC").replace("{time}", &minute.replace('T', " ")),
            None => shown(text, NAME_CHARS),
        },
        _ => tl!("Never").to_owned(),
    }
}
