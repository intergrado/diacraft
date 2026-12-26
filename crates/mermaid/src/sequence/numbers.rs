//! The numbers of `autonumber`, counted in hundredths so that no sum drifts.

use crate::limits::MAX_NUMBER;

/// The largest number, in hundredths.
const MOST: u64 = MAX_NUMBER * 100;

/// The count of the messages, which all of them move, shown or not.
#[derive(Debug)]
pub(crate) struct Numbers {
    /// The number of the next message, at most one past [`MOST`].
    next: u64,
    step: u64,
    is_shown: bool,
}

/// Why a number is not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refused {
    NotANumber,
    TooLarge,
}

impl Numbers {
    /// Shows the numbers from the next message on. A start sets the count and puts the step back to 1; a 0 for either changes nothing.
    pub(crate) fn show(&mut self, start: Option<u64>, step: Option<u64>) {
        self.is_shown = true;
        if let Some(start) = start.filter(|start| *start != 0) {
            self.next = start;
            self.step = 100;
        }
        if let Some(step) = step.filter(|step| *step != 0) {
            self.step = step;
        }
    }

    pub(crate) fn hide(&mut self) {
        self.is_shown = false;
    }

    /// Counts one message. → the number it shows, `None` while numbers are hidden.
    pub(crate) fn count(&mut self) -> Result<Option<u64>, Refused> {
        let current = self.next;
        self.next = current.saturating_add(self.step).min(MOST.saturating_add(1));
        match self.is_shown {
            false => Ok(None),
            true if current > MOST => Err(Refused::TooLarge),
            true => Ok(Some(current)),
        }
    }
}

impl Default for Numbers {
    fn default() -> Numbers {
        Numbers { next: 100, step: 100, is_shown: false }
    }
}

/// `word` in hundredths: digits with at most two decimals, or a point and them.
pub(crate) fn hundredths(word: &str) -> Result<u64, Refused> {
    let (whole, decimals) = word.split_once('.').map_or((word, None), |(whole, decimals)| (whole, Some(decimals)));
    let is_digits = |text: &str| text.bytes().all(|byte| byte.is_ascii_digit());
    let has_decimals = decimals.is_some_and(|decimals| (1..=2).contains(&decimals.len()) && is_digits(decimals));
    let is_one = is_digits(whole) && if decimals.is_some() { has_decimals } else { !whole.is_empty() };
    if !is_one {
        return Err(Refused::NotANumber);
    }
    // Digits that do not fit are past the most.
    let whole: u64 = if whole.is_empty() { 0 } else { whole.parse().map_err(|_| Refused::TooLarge)? };
    let decimals = decimals.map_or(0, |decimals| {
        let value = decimals.parse::<u64>().unwrap_or(0);
        if decimals.len() == 1 { value.saturating_mul(10) } else { value }
    });
    whole.checked_mul(100).and_then(|value| value.checked_add(decimals)).filter(|value| *value <= MOST).ok_or(Refused::TooLarge)
}

/// A number in hundredths as it is shown, with no decimal that is zero.
pub(crate) fn written(number: u64) -> String {
    match (number / 100, number % 100) {
        (whole, 0) => whole.to_string(),
        (whole, part) if part % 10 == 0 => format!("{whole}.{}", part / 10),
        (whole, part) => format!("{whole}.{part:02}"),
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/mermaid/src/sequence/numbers/tests.rs"]
mod tests;
