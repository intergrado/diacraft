//! The words of the cells of a table that a save wrote: the file's cells hold them.

use diacraft_doc::{Kept, Owner, RawElement, RawNode, ShapeRef, local_name};
use diacraft_odg::table::MAX_TABLE_CELLS;
use diacraft_odg::table::counts::stated_in;

use super::super::super::class::Class;
use super::Compare;

impl Compare<'_, '_> {
    /// Whether the model writer wrote the table `id` with changed words, so that its markup is not the drawing's.
    pub(super) fn table_written(&self, at: &ShapeRef, id: u32) -> bool {
        matches!(at.owner, Owner::Page(page) if self.odg_model && self.told.unwritten.contains(&(page, id)))
    }

    /// The classes that the words of the changed cells of the table `id` differ in: the file's table, among the markup `found`, holds them.
    pub(super) fn table_words(&mut self, at: &ShapeRef, id: u32, found: &Kept) -> u32 {
        let Owner::Page(page) = at.owner else { return 0 };
        let said = self.splice.as_ref().map_or(&self.told, |splice| &splice.said);
        let Some(cells) = said.tables.get(&(page, id)) else { return 0 };
        if !self.meter.charge(cells.len().saturating_add(found.kept.len())) {
            return 0;
        }
        let table = found.kept.iter().find_map(|placed| match &placed.node {
            RawNode::Element(element) if local_name(&element.name) == "table" => Some(element),
            _ => None,
        });
        let lost = cells.iter().find(|wanted| {
            let mut held = String::new();
            if let Some(table) = table
                && let Some(cell) = cell_at(table, wanted.at)
            {
                add_words(cell, &mut held);
                add_covered(table, wanted.at, wanted.spans, &mut held);
            }
            if wanted.more { !holds(&held, &wanted.words) } else { held != wanted.words }
        });
        let Some(lost) = lost.map(|cell| cell.at) else { return 0 };
        self.flag(Class::Text, || format!("the words of the cell at row and column {lost:?} of the table are not in the file"))
    }
}

/// The element of the cell at `row` and `column`, the repeats of rows and cells counted.
fn cell_at(table: &RawElement, (mut row, mut column): (u32, u32)) -> Option<&RawElement> {
    for cell in elements(row_at(table, &mut row)?) {
        if !matches!(local_name(&cell.name), "table-cell" | "covered-table-cell") {
            continue;
        }
        let repeated = stated_in(cell, "number-columns-repeated");
        if column < repeated {
            return Some(cell);
        }
        column = column.saturating_sub(repeated);
    }
    None
}

/// Adds the words of the places that the cell at `row` and `column` covers, `spans` rows and columns: they are drawn with its own, and a save writes them where they are.
fn add_covered(table: &RawElement, (row, column): (u32, u32), (rows, columns): (u32, u32), words: &mut String) {
    // A cell covers no more places than a table has.
    let most = u32::try_from(MAX_TABLE_CELLS).unwrap_or(u32::MAX);
    let after = column.saturating_add(columns.min(most));
    let mut left = MAX_TABLE_CELLS;
    for down in 0..rows.min(most) {
        let mut at = row.saturating_add(down);
        let Some(line) = row_at(table, &mut at) else { break };
        // The first place is the cell's own.
        let from = if down == 0 { column.saturating_add(1) } else { column };
        let mut first = 0_u32;
        for cell in elements(line).filter(|cell| matches!(local_name(&cell.name), "table-cell" | "covered-table-cell")) {
            let next = first.saturating_add(stated_in(cell, "number-columns-repeated"));
            for _ in first.max(from)..next.min(after) {
                let Some(fewer) = left.checked_sub(1) else { return };
                left = fewer;
                add_words(cell, words);
            }
            if next >= after {
                break;
            }
            first = next;
        }
    }
}

/// The element of the row that is `row` rows down from the top of `group`; `row` counts down the rows passed.
fn row_at<'a>(group: &'a RawElement, row: &mut u32) -> Option<&'a RawElement> {
    for child in elements(group) {
        match local_name(&child.name) {
            "table-row" => {
                let repeated = stated_in(child, "number-rows-repeated");
                if *row < repeated {
                    return Some(child);
                }
                *row = row.saturating_sub(repeated);
            }
            "table-header-rows" | "table-rows" | "table-row-group" => {
                if let Some(found) = row_at(child, row) {
                    return Some(found);
                }
            }
            _ => {}
        }
    }
    None
}

fn elements(element: &RawElement) -> impl Iterator<Item = &RawElement> {
    element.children.iter().filter_map(|node| match node {
        RawNode::Element(child) => Some(child),
        _ => None,
    })
}

/// Adds the characters of the paragraphs inside `element`, white space and the words of comments and notes left out.
fn add_words(element: &RawElement, words: &mut String) {
    for node in &element.children {
        match node {
            RawNode::Text(text) => words.extend(text.chars().filter(|c| !c.is_whitespace())),
            RawNode::Element(child) if !matches!(local_name(&child.name), "annotation" | "note") => add_words(child, words),
            _ => {}
        }
    }
}

/// Whether `held` holds the characters of `words` in their order.
fn holds(held: &str, words: &str) -> bool {
    let mut rest = held.chars();
    words.chars().all(|c| rest.any(|found| found == c))
}
