//! The ids of the recovery copies in the browser's database: `recovery-<milliseconds since 1970>-<random number>`, as the folders of the desktop program are named.

/// What an id starts with.
const PREFIX: &str = "recovery-";

/// The most characters of an id behind its [`PREFIX`].
const MOST_CHARS: usize = 80;

/// The id of a copy that is made at `now`, in milliseconds since 1970, with a `random` number that keeps two pages that make one in the same millisecond apart.
pub fn new_id(now: f64, random: u64) -> String {
    // A clock before 1970, or one that says no number, gives 0.
    format!("{PREFIX}{:.0}-{random}", now.max(0.0).floor())
}

/// Whether `text` is the id of a copy. Any other key of the store is no copy of ours, and is left alone.
pub fn is_id(text: &str) -> bool {
    let is_number = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    let Some((time, random)) = text.strip_prefix(PREFIX).filter(|rest| rest.len() <= MOST_CHARS).and_then(|rest| rest.split_once('-')) else {
        return false;
    };
    is_number(time) && is_number(random)
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft-web/src/recovery_store/ids/tests.rs"]
mod tests;
