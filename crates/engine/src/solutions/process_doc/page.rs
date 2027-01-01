//! The chapter of one page: its name, its version and author, its description, its picture, its pools and elements, and the tables after them.

use diacraft_doc::SheetRef;
use diacraft_report::{Picture, Run, Table};

use super::content::Telling;
use super::draft::{Draft, bold};
use super::flows::messages;
use super::notes::notes;
use super::page_read::{PageRead, page_anchor};
use super::pictures::PictureOf;
use super::tree::Chapter;
use super::words::Label;
use super::{element, plain};
use crate::draw::Problem;
use crate::draw::subprocess::activity::text_of as shape_data;
use crate::solutions::process::documentation;

/// The rows of a page's sheet that say its version and its author.
const FACTS: [(&str, Label); 2] = [("BpmnVersion", Label::Version), ("BpmnAuthor", Label::Author)];

/// Tells `page`, whose picture `picture` is the one of the slot `slot`. Gives how many elements are told.
pub(super) fn tell(telling: &Telling<'_, '_>, page: &PageRead<'_>, slot: u32, picture: &PictureOf, draft: &mut Draft) -> Result<usize, Problem> {
    let words = telling.words;
    draft.chapter(1, &page.page.name, page_anchor(page.page.id))?;
    let sheet = SheetRef::Page(page.page.id);
    let facts = FACTS.into_iter().filter_map(|(row, label)| {
        let value = shape_data(telling.reader, &sheet, row).filter(|value| !value.trim().is_empty())?;
        Some(format!("{}: {}", words.of(label), value.trim()))
    });
    let facts: Vec<String> = facts.collect();
    if !facts.is_empty() {
        draft.paragraph(vec![Run::plain(facts.join(" \u{b7} "))])?;
    }
    draft.documentation(documentation::read_with(telling.reader, &sheet), 1)?;
    draft.picture(Picture {
        slot,
        alt: picture.description.clone(),
        caption: Vec::new(),
        width: picture.sheet.width,
        height: picture.sheet.height,
        wide: telling.choices.landscape,
    })?;
    if !page.is_bpmn() {
        draft.table(plain::shapes(telling, page)?)?;
        return Ok(0);
    }
    let has_pools = page.chapters.iter().any(|chapter| chapter.pool.is_some());
    let mut told = 0_usize;
    for chapter in &page.chapters {
        if has_pools {
            head(telling, page, chapter, draft)?;
        }
        for element in &chapter.elements {
            element::tell(telling, page, *element, element.depth.saturating_add(if has_pools { 3 } else { 2 }), draft)?;
        }
        told = told.saturating_add(chapter.elements.len());
    }
    after_elements(draft, words.of(Label::Messages), messages(telling, page))?;
    if telling.choices.annotations {
        after_elements(draft, words.of(Label::Notes), notes(telling, page))?;
    }
    Ok(told)
}

/// The head of the chapter of a pool, or of the elements outside the pools.
fn head(telling: &Telling<'_, '_>, page: &PageRead<'_>, chapter: &Chapter, draft: &mut Draft) -> Result<(), Problem> {
    let Some(pool) = chapter.pool.and_then(|pool| page.graph.pools.get(pool)) else {
        return draft.chapter(2, telling.words.of(Label::OutsidePools), diacraft_report::Anchor::new("outside", &[page.page.id]));
    };
    let Some(section) = page.sections.get(&pool.shape) else { return Ok(()) };
    draft.chapter(2, &section.heading, section.anchor.clone())?;
    let lanes: Vec<_> = pool.lanes.iter().filter_map(|lane| page.graph.lanes.get(*lane)).filter(|lane| !page.is_hidden(lane.shape)).collect();
    let lanes: Vec<(&str, SheetRef)> = lanes.into_iter().filter_map(|lane| Some((lane.name.as_str(), page.sheet(lane.shape)?))).collect();
    let mut of_pool = page.sheet(pool.shape).map(|frame| documentation::read_with(telling.reader, &frame)).unwrap_or_default();
    if of_pool.blocks.is_empty() {
        // On a lane this is the text of its pool.
        let of_lanes = lanes.iter().map(|(_, lane)| documentation::read_with(telling.reader, lane));
        of_pool = of_lanes.into_iter().find(|read| !read.blocks.is_empty()).unwrap_or_default();
    }
    draft.documentation(of_pool, 2)?;
    for (name, lane) in lanes {
        let of_lane = documentation::read_own_of_lane(telling.reader, &lane);
        if !of_lane.blocks.is_empty() {
            draft.paragraph(vec![bold(if name.is_empty() { telling.words.of(Label::Lane) } else { name })])?;
            draft.documentation(of_lane, 2)?;
        }
    }
    Ok(())
}

/// Adds `table` under `heading`, which has no number; nothing for a table without a row.
fn after_elements(draft: &mut Draft, heading: &str, table: Table) -> Result<(), Problem> {
    if table.rows.is_empty() {
        return Ok(());
    }
    draft.plain_heading(2, heading)?;
    draft.table(table)
}
