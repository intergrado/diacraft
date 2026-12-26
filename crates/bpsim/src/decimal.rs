//! A number of 0 or more as its decimal digits, so that a duration is written without a rounding of its own.

use crate::number;

/// `digits` divided by ten to the power `places`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Decimal {
    digits: u128,
    places: u32,
}

impl Decimal {
    /// `digits` divided by ten to the power `places`, without the zeros at its end.
    pub(crate) fn new(digits: u128, places: u32) -> Decimal {
        let (mut digits, mut places) = (digits, places);
        while places > 0 && digits.is_multiple_of(10) {
            digits /= 10;
            places -= 1;
        }
        Decimal { digits, places }
    }

    /// The shortest digits of `number`. `None` for one below 0, one that is not finite and one that 38 digits do not hold.
    pub(crate) fn of(number: f64) -> Option<Decimal> {
        if !number.is_finite() || number < 0.0 {
            return None;
        }
        let text = format!("{:e}", number.abs());
        let (mantissa, exponent) = text.split_once('e')?;
        let exponent: i32 = exponent.parse().ok()?;
        let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        let digits: u128 = format!("{whole}{fraction}").parse().ok()?;
        let places = i32::try_from(fraction.len()).ok()?.checked_sub(exponent)?;
        match u32::try_from(places) {
            Ok(places) => Some(Decimal::new(digits, places)),
            Err(_) => Some(Decimal { digits: digits.checked_mul(10_u128.checked_pow(places.unsigned_abs())?)?, places: 0 }),
        }
    }

    /// This many times as much, `None` when 38 digits do not hold it.
    pub(crate) fn times(self, factor: u64) -> Option<Decimal> {
        Some(Decimal::new(self.digits.checked_mul(u128::from(factor))?, self.places))
    }

    /// The whole part, and the digits after the point.
    pub(crate) fn parts(self) -> (u128, String) {
        if self.places == 0 {
            return (self.digits, String::new());
        }
        let width = usize::try_from(self.places).unwrap_or(usize::MAX);
        // Ten to a power that 38 digits do not hold is above every number they do.
        let (whole, rest) = match 10_u128.checked_pow(self.places) {
            Some(one) => (self.digits / one, self.digits % one),
            None => (0, self.digits),
        };
        (whole, format!("{rest:0>width$}"))
    }

    /// The nearest double.
    pub(crate) fn number(self) -> f64 {
        let text = format!("{}e-{}", self.digits, self.places);
        number::read(&text).unwrap_or(0.0)
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/bpsim/src/decimal/tests.rs"]
mod tests;
