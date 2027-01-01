//! The `text:list-style` of one level that a save makes for a bulleted line's row.

use crate::ext::names::{BULLET_NUMBER_ATTR, PREFIX, URN};
use crate::read::values::label_widths::{SYMBOL_CHARSET, SYMBOL_FACE, says_a_size_of_its_own, size_text, widths_of_new};
use crate::read::values::names::Ns;
use crate::read::values::units::LenUnit;
use crate::write::WriteError;
use crate::write::markup::emit::Pfx;
use crate::write::markup::lengths::length_text;
use crate::write::paragraphs::runs::ListSpec;
use crate::write::splice::escape_value;

/// What a list style is called and shows: its name, its bullet and the name of the bullet's face, when it has one.
pub(in crate::write) struct Marks<'a> {
    pub name: &'a str,
    pub bullet: &'a str,
    pub face: Option<&'a str>,
}

/// The `text:list-style` of `marks` for the row `spec`, under the prefixes `pfx` and with lengths in `unit`: the label by widths, never by a label alignment, and the size as a percentage. Each
/// attribute it writes is added to `attributes`.
pub(in crate::write) fn list_style_markup(
    spec: &ListSpec,
    marks: &Marks<'_>,
    pfx: &Pfx,
    unit: LenUnit,
    attributes: &mut u64,
) -> Result<String, WriteError> {
    let length = |inches: f64| length_text(inches, unit).ok_or(WriteError::Unsupported("a length too large to write"));
    let widths = widths_of_new(spec.ind_left, spec.ind_first, spec.gap);
    let (space, width) = (length(widths.space)?, length(widths.width)?);
    let (t, st) = (&pfx.text, &pfx.style);
    let mut face = String::new();
    if let Some(name) = marks.face {
        face.push_str(&format!(" {st}:font-name=\"{}\"", escape_value(name, b'"')));
        *attributes += 1;
    }
    if spec.symbol {
        face.push_str(&pfx.attr(Ns::Fo, "font-family", SYMBOL_FACE));
        face.push_str(&pfx.attr(Ns::Style, "font-charset", SYMBOL_CHARSET));
        *attributes += 2;
    }
    face.push_str(&pfx.for_each_script("font-size", &size_text(spec.size)));
    *attributes += 5;
    if spec.symbol && says_a_size_of_its_own(spec.size) {
        face.push_str(&number_word(false));
        *attributes += 1;
    }
    Ok(format!(
        "<{t}:list-style{} {st}:name=\"{}\"><{t}:list-level-style-bullet {t}:level=\"1\" {t}:bullet-char=\"{}\"><{st}:list-level-properties {t}:space-before=\"{space}\" {t}:min-label-width=\"{width}\"/><{st}:text-properties{face}/></{t}:list-level-style-bullet></{t}:list-style>",
        pfx.declare,
        escape_value(marks.name, b'"'),
        escape_value(marks.bullet, b'"')
    ))
}

/// DiaCraft's word that the mark of a level is a number, as attributes of its text properties; `declared` when the tag declares DiaCraft's prefix already.
pub(in crate::write) fn number_word(declared: bool) -> String {
    let declare = if declared { String::new() } else { format!(" xmlns:{PREFIX}=\"{URN}\"") };
    format!("{declare} {PREFIX}:{BULLET_NUMBER_ATTR}=\"true\"")
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/paragraphs/list_markup/tests.rs"]
mod tests;
