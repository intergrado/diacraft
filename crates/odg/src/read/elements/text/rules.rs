//! The rules that the words of a shape are read by.

/// The rules that the words of a shape are read by.
///
/// DiaCraft's data on a shape carries a text beside a stamp of the formatting that a read of the markup gives. An earlier release read some markup otherwise, so its stamp does not fit what this program reads,
/// though nobody changed the file. The words are then read by the earlier rules as well (`judged::earlier_stamp`), and a stamp that fits that reading holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum TextRules {
    #[default]
    Current,
    /// Those of DiaCraft 0.3.0, for a stamp alone: no drawing is read by them. **What that release did not look at is read as this program does**: letters that let the page through, hidden words, the automatic
    /// colour, and an empty line whose own styles say another size than the letters before it have. Another program may have put it there since, and then the markup counts.
    Of030,
    /// The same formatting stamp with the fixed black of the default graphic style treated as unstated.
    Of030WithImplicitBlack,
}

impl TextRules {
    /// The size that a share is taken of which a span states: the size `around` the span, and in 0.3.0 the one of the `shape`.
    pub(super) fn share_of(self, around: f64, shape: f64) -> f64 {
        match self {
            TextRules::Current => around,
            TextRules::Of030 | TextRules::Of030WithImplicitBlack => shape,
        }
    }

    /// Whether a line with no letter stands on the row of the letters before it, whatever its own styles say, but where they say another size.
    pub(super) fn empty_line_is_with_the_letters(self) -> bool {
        self != TextRules::Current
    }

    /// Whether a style that states an Asian language alone, `asian_alone`, makes one Asian letter enough for its run to be in that language.
    pub(super) fn takes_asian_alone(self, asian_alone: bool) -> bool {
        asian_alone && self == TextRules::Current
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/elements/text/rules/tests.rs"]
mod tests;
