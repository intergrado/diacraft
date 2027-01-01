//! The three kinds of runs that the marks of a text make.

use diacraft_doc::TextPart;

/// A kind of runs: which section holds its rows, and which mark names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Kind {
    /// `cp`, a row of `Character`.
    Letters,
    /// `pp`, a row of `Paragraph`.
    Paragraphs,
    /// `tp`, a row of `Tabs`.
    Tabs,
}

impl Kind {
    /// The kinds, in the order that their marks stand in at the start of a text.
    pub(super) const ALL: [Kind; 3] = [Kind::Letters, Kind::Paragraphs, Kind::Tabs];

    /// The section that holds the rows.
    pub(super) fn section(self) -> &'static str {
        match self {
            Kind::Letters => "Character",
            Kind::Paragraphs => "Paragraph",
            Kind::Tabs => "Tabs",
        }
    }

    /// Whether a row past the first has to state every cell of its kind. The stops of a `Tabs` row are as many as it says.
    pub(super) fn has_whole_rows(self) -> bool {
        self != Kind::Tabs
    }

    /// The mark that names the row `ix`.
    pub(super) fn mark(self, ix: u32) -> TextPart {
        match self {
            Kind::Letters => TextPart::Cp(ix),
            Kind::Paragraphs => TextPart::Pp(ix),
            Kind::Tabs => TextPart::Tp(ix),
        }
    }

    /// The kind of the mark that `part` is, and the row it names.
    pub(super) fn of_mark(part: &TextPart) -> Option<(Kind, u32)> {
        match part {
            TextPart::Cp(ix) => Some((Kind::Letters, *ix)),
            TextPart::Pp(ix) => Some((Kind::Paragraphs, *ix)),
            TextPart::Tp(ix) => Some((Kind::Tabs, *ix)),
            _ => None,
        }
    }
}
