//! By what a drawing measures the lines of its texts.

/// By what a drawing measures the lines of its texts: the `SpLine` of a paragraph that is a percentage is one of this.
///
/// It is the drawing's, not a shape's: a shape copied to another drawing takes the measure of the drawing it goes to. An OpenDocument drawing of another program
/// is measured by the font, as that program does; every other drawing is measured by the size of the letters, which is what `SpLine` means in a ShapeSheet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineMeasure {
    /// By the size of the largest letters on the line, whatever their font.
    #[default]
    Size,
    /// By the height of the fonts on the line: what each has over and under the baseline. The space between two paragraphs is the larger of the two they ask
    /// for, where it is their sum in a drawing measured by the size.
    Font,
}

impl LineMeasure {
    /// The attribute that says it, on the document element of a `.diacraft` file and on DiaCraft's document data in an OpenDocument drawing.
    pub const ATTRIBUTE: &str = "line-height";

    /// What the attribute says, `None` for the size, which is not written.
    pub fn word(self) -> Option<&'static str> {
        match self {
            LineMeasure::Size => None,
            LineMeasure::Font => Some("font"),
        }
    }

    /// The measure an attribute says: a word that no build of DiaCraft writes is the size, as a file without the attribute is.
    pub fn from_word(word: Option<&str>) -> LineMeasure {
        if word == LineMeasure::Font.word() { LineMeasure::Font } else { LineMeasure::Size }
    }

    /// Whether the lines are measured by the height of the font.
    pub fn is_font(self) -> bool {
        self == LineMeasure::Font
    }
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/doc/src/parts/line_measure/kani_proofs.rs"]
mod kani_proofs;
