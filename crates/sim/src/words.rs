//! How counts, shares and names stand in the sentences of this crate.

mod name;

pub(crate) use name::{element, element_first, named, process, resource};

/// The largest share that is written out: a hundred million percent.
const MAX_WRITTEN: f64 = 1e6;

/// `n` with a comma after each three digits: `6,000`.
pub(crate) fn count(n: impl TryInto<u64>) -> String {
    grouped(&n.try_into().unwrap_or(u64::MAX).to_string())
}

/// A share as a percentage, with as many of seven decimals as it needs: `120 %`. A share that misses 1 by more than a sum's tolerance never reads as
/// 100.
pub(crate) fn percent(share: f64) -> String {
    if share > MAX_WRITTEN {
        return format!("over {}", percent(MAX_WRITTEN));
    }
    // A zero with a sign reads as 0.
    let digits = format!("{:.7}", share * 100.0 + 0.0);
    let (whole, decimals) = digits.split_once('.').unwrap_or((&digits, ""));
    match decimals.trim_end_matches('0') {
        "" => format!("{} %", grouped(whole)),
        decimals => format!("{}.{decimals} %", grouped(whole)),
    }
}

/// `digits` with a comma after each three, counted from the end.
fn grouped(digits: &str) -> String {
    let mut words = String::with_capacity(digits.len() + digits.len() / 3);
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            words.push(',');
        }
        words.push(digit);
    }
    words
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/sim/src/words/tests.rs"]
mod tests;
