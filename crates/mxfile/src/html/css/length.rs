//! A length of a `style` attribute: a number and its unit (S-R25).

/// A number and what it counts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::html) struct Length {
    pub(in crate::html) value: f64,
    pub(in crate::html) unit: Unit,
}

/// What a length's number counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::html) enum Unit {
    /// `px`, and `pt`, `pc`, `in`, `cm`, `mm` and `Q`, which the value holds in px.
    Px,
    /// `em`: the size the length is counted from. `ex` and `ch` are half of one.
    Em,
    /// `rem`: 16 px.
    Rem,
    /// `%`.
    Percent,
    /// A number with no unit.
    Number,
}

impl Length {
    /// The length `text` says: a number, with a sign and an exponent when it has them, and a unit with no space between. `None` for any other form and for a number that is not
    /// finite.
    pub(in crate::html) fn parse(text: &str) -> Option<Length> {
        let v = text.trim();
        let end = number_end(v.as_bytes())?;
        let number: f64 = v.get(..end)?.parse().ok()?;
        let (unit, factor) = unit_of(v.get(end..)?)?;
        let value = number * factor;
        value.is_finite().then_some(Length { value, unit })
    }

    /// In px, with `em` px for each `em`: `None` for a percentage, and for a number with no unit that is not 0.
    pub(in crate::html) fn px(self, em: f64) -> Option<f64> {
        let px = match self.unit {
            Unit::Px => self.value,
            Unit::Em => self.value * em,
            Unit::Rem => self.value * 16.0,
            Unit::Number if self.value == 0.0 => 0.0,
            Unit::Number | Unit::Percent => return None,
        };
        px.is_finite().then_some(px)
    }
}

/// Where the number at the start of `text` ends: digits with an optional sign, point and exponent. `None` when there is no digit.
fn number_end(text: &[u8]) -> Option<usize> {
    let digits = |from: usize| text.get(from..).map_or(0, |rest| rest.iter().take_while(|b| b.is_ascii_digit()).count());
    let mut end = usize::from(matches!(text.first(), Some(b'+' | b'-')));
    let whole = digits(end);
    end = end.saturating_add(whole);
    let mut part = 0;
    if text.get(end) == Some(&b'.') {
        part = digits(end.saturating_add(1));
        end = end.saturating_add(1).saturating_add(part);
    }
    if whole == 0 && part == 0 {
        return None;
    }
    // An `e` that no digit follows starts a unit (`em`, `ex`).
    if matches!(text.get(end), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(text.get(end.saturating_add(1)), Some(b'+' | b'-')));
        let after = end.saturating_add(1).saturating_add(sign);
        let exponent = digits(after);
        if exponent > 0 {
            end = after.saturating_add(exponent);
        }
    }
    Some(end)
}

/// The unit a suffix names, with the factor that turns its number into the unit's own.
fn unit_of(suffix: &str) -> Option<(Unit, f64)> {
    let known: [(&str, Unit, f64); 13] = [
        ("", Unit::Number, 1.0),
        ("px", Unit::Px, 1.0),
        ("pt", Unit::Px, 4.0 / 3.0),
        ("pc", Unit::Px, 16.0),
        ("in", Unit::Px, 96.0),
        ("cm", Unit::Px, 37.8),
        ("mm", Unit::Px, 3.78),
        ("q", Unit::Px, 0.945),
        ("em", Unit::Em, 1.0),
        ("ex", Unit::Em, 0.5),
        ("ch", Unit::Em, 0.5),
        ("rem", Unit::Rem, 1.0),
        ("%", Unit::Percent, 1.0),
    ];
    known.iter().find(|(name, ..)| suffix.eq_ignore_ascii_case(name)).map(|(_, unit, factor)| (*unit, *factor))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/html/css/length/tests.rs"]
mod tests;
