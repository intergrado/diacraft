//! The text of a number.

/// The most thousandths a number is written with. Every whole number up to it is exact in a real.
const MOST: f64 = 1e15;

/// The text of `value`, in decimal with at most three places: no exponent, no zero at the end and no sign on zero. `None` for what is no number, and for one too large to have three places.
pub(super) fn number(value: f64) -> Option<String> {
    let thousandths = thousandths(value)?;
    let sign = if thousandths < 0 { "-" } else { "" };
    let (whole, rest) = (thousandths.unsigned_abs() / 1000, thousandths.unsigned_abs() % 1000);
    let text = format!("{sign}{whole}.{rest:03}");
    Some(text.trim_end_matches('0').trim_end_matches('.').to_owned())
}

/// `value` in thousandths, rounded to the nearest.
fn thousandths(value: f64) -> Option<i64> {
    let scaled = (value * 1000.0).round();
    if scaled.is_nan() || scaled.abs() > MOST {
        return None;
    }
    #[expect(clippy::cast_possible_truncation, reason = "a whole number of at most 10^15")]
    let whole = scaled as i64;
    Some(whole)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/bpmn/src/write/number/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/bpmn/src/write/number/kani_proofs.rs"]
mod kani_proofs;
