//! How much room the recovery copies take in the browser, which of them go for a new one, and how old one gets.
//!
//! The sizes are those of the desktop program's folder. Times are in milliseconds since 1970, by the clock of the machine, which a person may set back.

use super::StoredCopy;

/// The most bytes of the drawing in one copy: 64 MiB.
pub const MOST_BYTES: u64 = diacraft_engine::recovery::MAX_BYTES;

/// The most copies there are.
pub const MOST_COPIES: usize = 32;

/// The most bytes of all the copies together: 160 MiB.
pub const MOST_TOTAL: u64 = 160 << 20;

/// How long a copy is kept: 30 days. Other people may use the computer.
pub const KEPT_FOR_MS: f64 = 30.0 * 24.0 * 60.0 * 60.0 * 1000.0;

/// How long a copy counts as held after the time beside it was written, in a browser that has no locks: three times [`BEAT_MS`].
pub const HELD_FOR_MS: f64 = 3.0 * 60.0 * 1000.0;

/// How often a page writes the time of its copies anew, in a browser that has no locks: each minute.
pub const BEAT_MS: i32 = 60_000;

/// The ids of the copies that go so that `writing`, a copy with a drawing of `bytes` bytes, has room beside the rest of `copies`: those that are not to be offered again, then the oldest. Nothing goes
/// that a page holds: `None` when the held copies leave no room for the new one, and then none goes for it.
pub fn make_room(copies: &[StoredCopy], writing: &str, bytes: u64) -> Option<Vec<String>> {
    let others = || copies.iter().filter(|copy| copy.id != writing);
    let sum = |count: usize, total: u64, copy: &StoredCopy| (count.saturating_add(1), total.saturating_add(copy.length));
    let fits = |(count, total): (usize, u64)| count <= MOST_COPIES && total <= MOST_TOTAL;
    let held = others().filter(|copy| copy.held).fold((1, bytes), |(count, total), copy| sum(count, total, copy));
    if !fits(held) {
        return None;
    }
    let mut free: Vec<&StoredCopy> = others().filter(|copy| !copy.held).collect();
    free.sort_by(|a, b| b.gone.cmp(&a.gone).then(a.written.total_cmp(&b.written)).then_with(|| a.id.cmp(&b.id)));
    let mut all = others().fold((1, bytes), |(count, total), copy| sum(count, total, copy));
    let mut going = Vec::new();
    for copy in free {
        if fits(all) {
            break;
        }
        all = (all.0.saturating_sub(1), all.1.saturating_sub(copy.length));
        going.push(copy.id.clone());
    }
    Some(going)
}

/// Whether a copy of the time `written` is too old to be kept at `now`. One of the future, as after a clock that went back, is not.
pub fn is_old(written: f64, now: f64) -> bool {
    now - written > KEPT_FOR_MS
}

/// Whether the time `written` beside a copy says at `now` that a page holds it, in a browser that has no locks. A time far in the future is one of a clock that went back since, and says nothing.
pub fn is_held_by_time(written: f64, now: f64) -> bool {
    (now - written).abs() < HELD_FOR_MS
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft-web/src/recovery_store/limits/tests.rs"]
mod tests;
