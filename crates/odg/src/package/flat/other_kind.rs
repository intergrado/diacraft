//! The other kinds of OpenDocument document: a file of one of these is no drawing, whatever it is named.

/// What an OpenDocument document that is not a drawing is (ODF 1.4 Part 3 §2.2.3 to §2.2.10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OtherKind {
    Presentation,
    Spreadsheet,
    /// A text document, and its master and web forms.
    Text,
    Chart,
    Formula,
    Image,
    Database,
}

impl OtherKind {
    /// The kind a media type names, with or without `-template` or `-flat-xml`; `None` for a drawing's and for one DiaCraft does not know.
    pub fn of_media_type(media: &str) -> Option<OtherKind> {
        let word = media.strip_prefix("application/vnd.oasis.opendocument.")?;
        let word = word.strip_suffix("-flat-xml").or_else(|| word.strip_suffix("-template")).unwrap_or(word);
        OtherKind::of_word(word)
    }

    /// The kind of a name that [`OdgError::NotADrawing`](crate::OdgError::NotADrawing) carries: a media type, or the element of `office:body` that holds the document
    /// (`office:presentation`).
    pub fn of_name(name: &str) -> Option<OtherKind> {
        OtherKind::of_media_type(name).or_else(|| name.strip_prefix("office:").and_then(OtherKind::of_word))
    }

    fn of_word(word: &str) -> Option<OtherKind> {
        Some(match word {
            "presentation" => OtherKind::Presentation,
            "spreadsheet" => OtherKind::Spreadsheet,
            "text" | "text-master" | "text-web" => OtherKind::Text,
            "chart" => OtherKind::Chart,
            "formula" => OtherKind::Formula,
            "image" => OtherKind::Image,
            "database" => OtherKind::Database,
            _ => return None,
        })
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/package/flat/other_kind/tests.rs"]
mod tests;
