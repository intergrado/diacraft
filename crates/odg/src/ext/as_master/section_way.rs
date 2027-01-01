//! How one `Geometry` section of a shape is its master shape's.

use super::ValueWay;
use diacraft_sheetxml::passthrough::canonical_u32;

/// What a token says that the shape holds no section with.
const INHERITS: &str = "i.";

/// What a token says that the shape holds a copy with.
const COPY: &str = "c.";

/// What stands for a section with no number.
const NO_NUMBER: &str = "_";

/// How one `Geometry` section of a shape is its master shape's, by the number (`IX`) of the section.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum SectionWay {
    /// The shape holds no such section: it shows the master's.
    Inherits(Option<u32>),
    /// The shape holds a copy. The values are those of the master's cells in order, and the cells past the list have the master's values.
    Copy(Option<u32>, Vec<ValueWay>),
}

impl SectionWay {
    /// The number of the section.
    pub(crate) fn ix(&self) -> Option<u32> {
        match self {
            SectionWay::Inherits(ix) | SectionWay::Copy(ix, _) => *ix,
        }
    }

    /// Writes the token at the end of `out`, the master's values at the end of a list left out. `None` when a value has no text in the form.
    pub(super) fn write(&self, out: &mut String) -> Option<()> {
        let (kind, values) = match self {
            SectionWay::Inherits(_) => (INHERITS, &[][..]),
            SectionWay::Copy(_, values) => (COPY, values.as_slice()),
        };
        out.push_str(kind);
        match self.ix() {
            Some(ix) => out.push_str(&ix.to_string()),
            None => out.push_str(NO_NUMBER),
        }
        let said = values.iter().rposition(|value| *value != ValueWay::Masters).map_or(0, |last| last + 1);
        for (at, value) in values.iter().take(said).enumerate() {
            out.push(if at == 0 { '=' } else { ',' });
            value.write(out)?;
        }
        Some(())
    }

    /// The section a token says, or `None` for a token that says none.
    pub(super) fn parse(token: &str) -> Option<SectionWay> {
        let number = |text: &str| if text == NO_NUMBER { Some(None) } else { canonical_u32(text).map(Some) };
        if let Some(ix) = token.strip_prefix(INHERITS) {
            return number(ix).map(SectionWay::Inherits);
        }
        let rest = token.strip_prefix(COPY)?;
        let Some((ix, list)) = rest.split_once('=') else { return number(rest).map(|ix| SectionWay::Copy(ix, Vec::new())) };
        let mut values: Vec<ValueWay> = Vec::with_capacity(list.bytes().filter(|b| *b == b',').count() + 1);
        for value in list.split(',') {
            values.push(ValueWay::parse(value)?);
        }
        // The master's values at the end of a list are left out, so a list that has them is not one that was written.
        if values.last() == Some(&ValueWay::Masters) {
            return None;
        }
        number(ix).map(|ix| SectionWay::Copy(ix, values))
    }
}
