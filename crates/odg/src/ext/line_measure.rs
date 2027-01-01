//! By what the lines of a drawing are measured, as DiaCraft's document file in an OpenDocument package says it: an attribute of its root ([`LineMeasure::ATTRIBUTE`]).
//!
//! | The package holds | Its lines are measured by |
//! |---|---|
//! | no document file of DiaCraft's | the height of the font, as the program that wrote it does |
//! | a document file with the attribute | the height of the font |
//! | a document file without the attribute, with a word of it that this build does not know, or that cannot be read | the size of the letters, as DiaCraft always wrote it |
//!
//! So a save writes the attribute wherever it writes a document file for a drawing that is measured by the font. The attribute alone is no reason to make the file: a package without one reads the
//! same. A drawing measured by the size has a document file even where there is nothing else to say in it. A flat drawing says nothing: DiaCraft makes none of its own, so its lines are always
//! measured by the font.

use diacraft_container::xml::{El, Node};
use diacraft_doc::LineMeasure;

/// By what the lines are measured in a package: `there` says whether it holds a document file, and `root` is the root of one that could be read.
pub(crate) fn of(there: bool, root: Option<&El>) -> LineMeasure {
    if there { LineMeasure::from_word(root.and_then(|root| root.attr(LineMeasure::ATTRIBUTE))) } else { LineMeasure::Font }
}

/// The root of the document file for a drawing measured by `measure`: `root` with the attribute that says so. `None` where the file would hold nothing and the drawing reads the same without it.
pub(crate) fn said_on(mut root: El, measure: LineMeasure) -> Option<El> {
    let holds_nothing = !root.children.iter().any(|node| matches!(node, Node::El(_)));
    if holds_nothing && measure == of(false, None) {
        return None;
    }
    // A word that this build does not know reads as the size, so it stays where the drawing is measured by the size.
    let stays = |word: &str| !measure.is_font() && !LineMeasure::from_word(Some(word)).is_font();
    root.attrs.retain(|(name, word)| name != LineMeasure::ATTRIBUTE || stays(word));
    root.attrs.extend(measure.word().map(|word| (LineMeasure::ATTRIBUTE.to_owned(), word.to_owned())));
    Some(root)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/ext/line_measure/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/odg/src/ext/line_measure/kani_proofs.rs"]
mod kani_proofs;
