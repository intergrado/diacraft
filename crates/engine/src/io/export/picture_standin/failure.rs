//! A picture that could not be drawn: a shape that shows it, in words, how many more do, its kind, and whether the file keeps its part as it was.

use std::sync::Arc;

use diacraft_doc::Media;
use diacraft_doc::standin::Original;

/// A picture that could not be drawn: a shape that shows it, in words, how many more do, its kind, whether its part stays in the file as it was, and the picture. One for a picture, whatever the number of shapes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Failure {
    pub shape: String,
    pub more: u64,
    pub kind: Original,
    /// Whether the file keeps the picture's own part as it was, rather than in DiaCraft's own data.
    pub stays_in_file: bool,
    pub media: Arc<Media>,
}

impl Failure {
    /// The shapes that show the picture, in words.
    fn shapes(&self) -> String {
        let first = crate::shown(&self.shape, 80);
        match self.more {
            0 => first,
            1 => format!("{first} and 1 more shape"),
            n => format!("{first} and {n} more shapes"),
        }
    }
}

/// What a kind of picture is called in a sentence.
fn word(kind: Original) -> &'static str {
    match kind {
        Original::Svg => "SVG",
        Original::Webp => "WebP",
        Original::Tiff => "TIFF",
        Original::Undrawn => "picture",
    }
}

/// What a save says of each picture of `failed` in an `.odg`: the placeholder stands beside the original, which is kept.
pub(crate) fn odg_words(failed: &[Failure]) -> impl Iterator<Item = String> + '_ {
    failed
        .iter()
        .map(|f| format!("the picture of {} could not be drawn for an .odg file: a placeholder stands beside its {}", f.shapes(), word(f.kind)))
}

/// What a save says of each picture of `failed` in a VSDX file (the words): where its part is.
pub(crate) fn vsdx_words(failed: &[Failure]) -> impl Iterator<Item = String> + '_ {
    failed.iter().map(|f| {
        let where_it_is = if f.stays_in_file {
            format!("its {} stays in the file as it was, and other programs may show it", word(f.kind))
        } else {
            format!("its {} rides as DiaCraft's own data", word(f.kind))
        };
        format!("the picture of {} could not be drawn for a VSDX file: {where_it_is}", f.shapes())
    })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/export/picture_standin/failure/tests.rs"]
mod tests;
