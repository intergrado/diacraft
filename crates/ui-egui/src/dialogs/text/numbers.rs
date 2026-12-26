//! The numbers typed in the boxes of the text dialog, and the words that refuse one.

use diacraft_units::Unit;

use crate::panes::measure::parse_length;
use crate::window::sentence::labelled;

/// A number typed as a percentage (`80`, `80%`, ` 80 % `). Words for anything else.
pub(super) fn parse_percent(text: &str, what: &str) -> Result<f64, String> {
    let number = text.trim().trim_end_matches('%').trim();
    number.parse::<f64>().ok().filter(|n| n.is_finite()).ok_or_else(|| {
        // i18n: what = Transparency | Scale | Line | Font size
        format!("{what} is a number of percent, like 80%.")
    })
}

/// A length typed in points (a number with no unit is points; any unit may be typed), in points.
pub(super) fn parse_points(text: &str, what: &str) -> Result<f64, String> {
    parse_length(text, Unit::Point).map(|inches| inches * 72.0).map_err(|words| labelled(diacraft_i18n::text(what), &words))
}

/// A length on paper typed in `unit` (a number with no unit is in it), in inches.
pub(super) fn parse_paper(text: &str, unit: Unit, what: &str) -> Result<f64, String> {
    parse_length(text, unit).map_err(|words| labelled(diacraft_i18n::text(what), &words))
}

/// A share or a size typed as `80%` or `14 pt`: a percentage when it ends with `%`, else a length in points.
pub(super) fn parse_share_or_points(text: &str, what: &str) -> Result<(bool, f64), String> {
    if text.trim().ends_with('%') { parse_percent(text, what).map(|n| (true, n)) } else { parse_points(text, what).map(|n| (false, n)) }
}
