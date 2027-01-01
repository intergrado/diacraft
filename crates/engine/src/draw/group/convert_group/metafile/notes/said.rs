//! Something shown differently, or left out.

use diacraft_metafile::Detail;
use diacraft_svg::read::NoteKind;

/// Something shown differently, or left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(in super::super::super) enum Said {
    /// What the SVG reader counts too, in its words.
    Reader(NoteKind),
    /// A clip that cut an item which is kept whole.
    Clip,
    /// Text of glyph indices or of a symbol font.
    NoLetters,
    /// A bitmap that does not decode.
    NoPicture,
    /// A gradient along a line.
    LineGradient,
    /// A bitmap drawn into a slanted box.
    Slanted,
    /// An item past what a drawing may hold.
    TooFar,
    /// What the reader of the metafile left out.
    Record(Detail),
}

impl Said {
    pub fn words(self) -> &'static str {
        match self {
            Said::Reader(kind) => kind.words(),
            Said::Clip => crate::said!("a clip was dropped"),
            Said::NoLetters | Said::Record(Detail::GlyphIndexText | Detail::FontMissing) => crate::said!("text with no letters to give was left out"),
            Said::NoPicture | Said::Record(Detail::BitmapUndecodable) => crate::said!("a picture that cannot be read was left out"),
            Said::LineGradient => crate::said!("a line with a gradient has its first color"),
            Said::Slanted => crate::said!("a slanted picture is drawn upright"),
            Said::TooFar => crate::said!("a part too far from the picture was left out"),
            // i18n: A picture in the Windows metafile format (EMF+) holds two sets of records: a newer one and a plain, older one.
            Said::Record(Detail::GdiFallback) => crate::said!("the plain records of the file were used, as the picture used them"),
            Said::Record(Detail::EmfPlusMisplaced) => crate::said!("the plain records of the file were used, as its other records are out of place"),
            Said::Record(Detail::RecordSkipped) => crate::said!("records DiaCraft does not draw were left out"),
            Said::Record(Detail::CutShort) => crate::said!("the file is cut short"),
            Said::Record(Detail::CapReached) => crate::said!("the file holds more than DiaCraft draws"),
        }
    }
}
