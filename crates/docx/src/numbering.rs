//! The numbers of the listed headings, 1, 1.1, 1.1.1 and so on, as a list of the document, so that Word counts them again after an edit.

use std::sync::Arc;

use craft_wordmodel::numbering::{Level, LevelSuffix};
use craft_wordmodel::props::NumRef;
use craft_wordmodel::section::NumFormat;
use craft_wordmodel::{Block, Document};
use diacraft_report::limits::MAX_HEADING_LEVEL;

use crate::error::Error;

/// The heading styles a document has.
const HEADING_STYLES: u8 = 6;

/// Numbers the heading paragraphs of `document`: each entry of `headings` is the index of a paragraph in the body and its level counted from 0. The heading styles get the
/// list too, so that a heading added by a person has its number.
pub(crate) fn number_headings(document: &mut Document, headings: &[(usize, u8)]) -> Result<(), Error> {
    if headings.is_empty() {
        return Ok(());
    }
    let numbering = Arc::make_mut(&mut document.numbering);
    let num = numbering.try_add_levels(None, levels()).map_err(|error| Error::Word(error.to_string()))?;
    let styles = Arc::make_mut(&mut document.styles);
    for level in 0..HEADING_STYLES {
        if let Some(style) = styles.get_mut(&format!("Heading{}", level + 1)) {
            style.para.numbering = Some(NumRef { num, level });
        }
    }
    for &(at, level) in headings {
        if let Some(block) = document.body.get_mut(at)
            && let Block::Para(paragraph) = Arc::make_mut(block)
        {
            paragraph.props.numbering = Some(NumRef { num, level });
        }
    }
    Ok(())
}

/// A level for each heading level: its number is that of the levels above and its own, parted by dots.
fn levels() -> Vec<Level> {
    (0..MAX_HEADING_LEVEL)
        .map(|level| Level {
            format: NumFormat::Decimal,
            text: (1..=level + 1).map(|n| format!("%{n}")).collect::<Vec<_>>().join("."),
            indent: 0.0,
            hanging: 0.0,
            suffix: LevelSuffix::Space,
            style: (level < HEADING_STYLES).then(|| format!("Heading{}", level + 1)),
            ..Level::default()
        })
        .collect()
}
