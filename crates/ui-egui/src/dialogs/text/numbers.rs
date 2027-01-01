//! The other numbers typed in the boxes of the text dialog, and the words that refuse one.

use diacraft_units::Unit;

use crate::panes::measure::{parse_length, read_number};
use crate::window::sentence::labelled;

/// A number typed as a percentage (`80`, `80%`, ` 80 % `). Words for anything else.
pub(super) fn parse_percent(text: &str, what: &str) -> Result<f64, String> {
    read_number(text.trim().trim_end_matches('%')).ok_or_else(|| {
        // i18n: what = Transparency | Scale | Line | Font size
        format!("{what} is a number of percent, like 80%.")
    })
}

/// The place of a tab stop typed in `unit` (a number with no unit is in it), in inches on the paper.
pub(super) fn parse_paper(text: &str, unit: Unit, what: &str) -> Result<f64, String> {
    parse_length(text, unit).map_err(|words| labelled(diacraft_i18n::text(what), &words))
}
