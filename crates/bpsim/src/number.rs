//! Numbers as the data writes them: a finite decimal with an optional exponent, and a whole number within a bound.

/// `text` without the blanks XML allows at its ends.
pub(crate) fn trimmed(text: &str) -> &str {
    text.trim_matches([' ', '\t', '\r', '\n'])
}

/// The number `text` is, `None` for `NaN`, `INF`, an empty text, a sign alone, a number too large for a double and everything else that is no finite decimal.
pub fn read(text: &str) -> Option<f64> {
    let text = trimmed(text);
    // The standard library reads the words for the infinities and for no number too, so its reader gets digits alone.
    if !text.bytes().all(|byte| byte.is_ascii_digit() || matches!(byte, b'.' | b'+' | b'-' | b'e' | b'E')) {
        return None;
    }
    text.parse::<f64>().ok().filter(|number| number.is_finite())
}

/// The whole number from 0 to `most` that `text` is. The bound is tested before the number becomes an integer.
pub fn whole(text: &str, most: u32) -> Option<u32> {
    whole_of(read(text)?, most)
}

/// `number` as a whole number from 0 to `most`, `None` when it is another.
pub(crate) fn whole_of(number: f64, most: u32) -> Option<u32> {
    if !(0.0..=f64::from(most)).contains(&number) || number.fract() != 0.0 {
        return None;
    }
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a whole number from 0 to a bound that is a u32")]
    let whole = number as u32;
    Some(whole)
}

/// `count` as a double. The counts here are lengths of times, which end far below the first whole number that a double does not hold.
#[expect(clippy::cast_precision_loss, reason = "at most the milliseconds of 100 years, below 2^53")]
pub(crate) fn exact(count: u64) -> f64 {
    count as f64
}

/// The shortest digits that read back as `number`, which is finite: plain ones, or with an exponent where plain ones would run on.
pub fn write(number: f64) -> String {
    let size = number.abs();
    if size == 0.0 {
        "0".to_owned()
    } else if (1e-6..1e16).contains(&size) {
        format!("{number}")
    } else {
        format!("{number:e}")
    }
}

/// Whether `number` is one that a `NumericParameter` holds: a whole number of at most 64 bits. Those of this data end far below.
pub(crate) fn is_whole(number: f64) -> bool {
    number.fract() == 0.0 && number.abs() < 1e16
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/bpsim/src/number/tests.rs"]
mod tests;
