//! The unit of a `draw:angle` that has none, in the definition of a gradient or of a see-through gradient. A part below ODF 1.2, or a part of 1.2 in a file that LibreOffice
//! below 7.0 or OpenOffice wrote, says tenths of a degree, and any other says degrees: LibreOffice reads it so. The reader holds such an angle in degrees, with their unit, and a
//! save that writes its own generator over one of those programs writes the unit into the file.

use diacraft_container::xml::El;

use crate::read::Reader;
use crate::read::values::names::{Names, Ns};
use crate::read::values::units;

/// The version of ODF whose bare angles go by the program that wrote the file.
pub(crate) const VERSION_BY_GENERATOR: &str = "1.2";

/// Whether `generator`, the text of `meta:generator`, names a program that writes a bare angle in tenths of a degree into a file of ODF 1.2: LibreOffice below 7.0, OpenOffice.org, or
/// Apache OpenOffice 4.
pub(crate) fn writes_tenths(generator: &str) -> bool {
    if generator.starts_with("OpenOffice.org/") || generator.starts_with("OpenOffice/4") {
        return true;
    }
    generator.strip_prefix("LibreOffice/").is_some_and(|rest| {
        let digits = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
        rest.get(..digits).and_then(|major| major.parse::<u64>().ok()).is_some_and(|major| major < 7)
    })
}

/// Whether a bare angle of a part of `version` is tenths of a degree, where `by_tenths_program` says that [`writes_tenths`] holds of the file. A part that says no version is below 1.2.
pub(crate) fn are_tenths(version: Option<&str>, by_tenths_program: bool) -> bool {
    crate::write::is_legacy(version) || (by_tenths_program && version.map(str::trim) == Some(VERSION_BY_GENERATOR))
}

/// [`are_tenths`] of the definitions of the part whose root is `root`, whose bindings `names` holds: the version is the part's own, the generator the file's.
pub(crate) fn are_tenths_of<'t>(r: &Reader, names: &Names<'t>, root: &'t El) -> bool {
    are_tenths(names.attrs(root).peek(Ns::Office, "version"), r.report.generator_writes_tenths)
}

/// `angle`, a number of tenths of a degree with no unit, written in degrees with their unit: `300` is `30deg`. `None` for a text that has a unit or is no number.
pub(crate) fn in_degrees(angle: &str) -> Option<String> {
    let degrees = units::number_any(angle)? / 10.0;
    degrees.is_finite().then(|| format!("{degrees}deg"))
}

/// The degrees `angle` says, where `bare_are_tenths` says what a number with no unit counts in.
pub(crate) fn degrees(angle: &str, bare_are_tenths: bool) -> Option<f64> {
    match bare_are_tenths.then(|| in_degrees(angle)).flatten() {
        Some(spelled) => units::angle_degrees(&spelled),
        None => units::angle_degrees(angle),
    }
}
