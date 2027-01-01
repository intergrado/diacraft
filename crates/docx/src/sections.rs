//! The pages: the paper with its margins, upright and turned, the ends of sections, and the page numbers at the foot.

use std::sync::Arc;

use craft_flow::{FBlock, Para};
use craft_wordmodel::para::InlineObject;
use craft_wordmodel::{Align, Block, CharProps, Document, Paragraph, PartKind, SectionProps, para_block};

use crate::contents::is_contents;
use crate::error::Error;
use crate::options::Paper;

/// The room round the text in points: 0.8 inch, as on the pages of the other documents DiaCraft writes.
const MARGIN: f32 = 57.6;

/// The distance of the page number from the foot of the page, in points.
const FOOT: f32 = 28.8;

/// The section of `paper`, turned on its side when `turned`.
pub(crate) fn sheet(paper: Paper, turned: bool) -> SectionProps {
    let (width, height) = match paper {
        Paper::A4 => (595.3, 841.9),
        Paper::Letter => (612.0, 792.0),
    };
    let mut section = SectionProps {
        page_w: width,
        page_h: height,
        margin_top: MARGIN,
        margin_bottom: MARGIN,
        margin_left: MARGIN,
        margin_right: MARGIN,
        footer: FOOT,
        ..SectionProps::default()
    };
    section.set_landscape(turned);
    section
}

/// Ends the section `section` at the last paragraph of `blocks`. A table, an entry of the contents or an earlier end of section takes no end, so an empty paragraph is added.
pub(crate) fn close(blocks: &mut Vec<FBlock>, section: SectionProps) {
    let takes = matches!(blocks.last(), Some(FBlock::Para(last)) if last.section.is_none() && !is_contents(last));
    if !takes {
        blocks.push(FBlock::Para(Para::default()));
    }
    if let Some(FBlock::Para(last)) = blocks.last_mut() {
        last.section = Some(Box::new(section));
    }
}

/// Whether the last block of `blocks` already ends a section.
pub(crate) fn ends_section(blocks: &[FBlock]) -> bool {
    matches!(blocks.last(), Some(FBlock::Para(last)) if last.section.is_some())
}

/// Puts the page's number at the foot of every section of `document`.
pub(crate) fn number_pages(document: &mut Document) -> Result<(), Error> {
    let mut number = Paragraph::new();
    let (instr, result) = ("PAGE".to_owned(), "1".to_owned());
    let field = InlineObject::Field { instr, result, locked: false, dirty: false, code: false, form: String::new() };
    number.insert_object(0, field, &CharProps::default()).map_err(|error| Error::Word(error.to_string()))?;
    number.props.align = Some(Align::Center);
    let footer = document.try_add_part(PartKind::Footer, vec![para_block(number)]).map_err(|error| Error::Word(error.to_string()))?;
    document.last_section.footers.default = Some(footer);
    for block in &mut document.body {
        if !matches!(block.as_ref(), Block::Para(paragraph) if paragraph.section.is_some()) {
            continue;
        }
        if let Block::Para(paragraph) = Arc::make_mut(block)
            && let Some(section) = paragraph.section.as_mut()
        {
            section.footers.default = Some(footer);
        }
    }
    Ok(())
}
