//! The table of a shape that is written anew (a paste, a copy, a drawing of another format) with words changed since the file was read: each changed cell's paragraphs are written as those of a new
//! shape, and no picture stands beside the table, which would show the words it had.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Owner, RawElement, RawNode, local_name};

use super::cells::{says_value, shows_words};
use super::repeats::{around, holds, lacking};
use super::room::Room;
use super::tags::cell_in;
use crate::limits::Limits;
use crate::table::MAX_TABLE_CELLS;
use crate::table::counts::stated_in;
use crate::table::edit::{CellEdit, TableEdit};
use crate::write::changes::compare::NewShape;
use crate::write::elements::frame::Editor;
use crate::write::markup::scan::{Kind, ScanPage, ScanShape};
use crate::write::{WriteError, WriteWork};

/// The words of the comment that stands for the paragraphs of a cell until the element is written.
const MARK: &str = "diacraft paragraphs of cell ";

/// What a node of a kept element takes beside its names and words.
const NODE_BYTES: usize = 64;

/// What stands for a kept element of a new shape, and the paragraphs that go where its marks are.
pub(in crate::write) struct Anew<'a> {
    pub element: Cow<'a, RawElement>,
    /// The paragraphs of each changed cell, by the number its mark has.
    paragraphs: HashMap<usize, String>,
}

impl Anew<'_> {
    /// `text`, the element written, with each mark's paragraphs in its place, in one pass; a second comment of the same words is left as it is.
    pub(in crate::write) fn filled(&self, text: String) -> String {
        if self.paragraphs.is_empty() {
            return text;
        }
        let open = format!("<!--{MARK}");
        let mut out = String::with_capacity(text.len());
        let mut done = HashSet::new();
        let mut rest = text.as_str();
        while let Some((before, after)) = rest.split_once(&open) {
            out.push_str(before);
            let mark = after.split_once("-->").and_then(|(number, tail)| Some((number.parse::<usize>().ok()?, tail)));
            match mark.and_then(|(number, tail)| Some((number, self.paragraphs.get(&number)?, tail))).filter(|(number, ..)| done.insert(*number)) {
                Some((_, words, tail)) => {
                    out.push_str(words);
                    rest = tail;
                }
                None => {
                    out.push_str(&open);
                    rest = after;
                }
            }
        }
        out.push_str(rest);
        out
    }
}

impl Editor<'_, '_> {
    /// The words the save writes into the table of the new shape `n`, when some changed since the file was read.
    pub(in crate::write) fn table_changed(&self, n: &NewShape) -> Option<(Arc<crate::table::edit::TableEdits>, (u32, u32))> {
        let Owner::Page(page) = n.at.owner else { return None };
        let key = (page, n.shape.id);
        let changed = self.work.tables.get(&key).is_some_and(|edit| !edit.cells.is_empty());
        changed.then(|| (Arc::clone(&self.work.tables), key))
    }

    /// What a save writes into the table of the new shape `n`: its changed words, the heights of its rows or the widths of its columns.
    fn anew_edit(&self, n: &NewShape) -> Option<(Arc<crate::table::edit::TableEdits>, (u32, u32))> {
        let Owner::Page(page) = n.at.owner else { return None };
        let key = (page, n.shape.id);
        let some = self.work.tables.get(&key).is_some_and(|edit| !edit.cells.is_empty() || !edit.rows.is_empty() || !edit.columns.is_empty());
        some.then(|| (Arc::clone(&self.work.tables), key))
    }

    /// What the kept element `element` of the new shape `n` is written as: `None` for nothing (the picture beside a table whose words changed).
    pub(in crate::write) fn table_anew<'a>(
        &mut self,
        n: &NewShape,
        element: &'a RawElement,
        page: &ScanPage,
    ) -> Result<Option<Anew<'a>>, WriteError> {
        let as_it_is = Anew { element: Cow::Borrowed(element), paragraphs: HashMap::new() };
        let Some((edits, key)) = self.anew_edit(n) else { return Ok(Some(as_it_is)) };
        let Some(edit) = edits.get(&key) else { return Ok(Some(as_it_is)) };
        match local_name(&element.name) {
            "image" if !edit.cells.is_empty() => Ok(None),
            "table" => self.words_in_table(element, edit, (page, key)).map(Some),
            _ => Ok(Some(as_it_is)),
        }
    }

    fn words_in_table<'a>(&mut self, table: &'a RawElement, edit: &TableEdit, (page, key): (&ScanPage, (u32, u32))) -> Result<Anew<'a>, WriteError> {
        let mut room = Room::of(self.limits);
        charge_element(table, &mut room, self.work, self.limits)?;
        let mut table = table.clone();
        unmark(&mut table);
        let mut paragraphs = HashMap::new();
        for (at, cell) in edit.cells.iter().enumerate() {
            let words = self.paragraphs_anew(cell, page, key)?;
            self.work.charge_steps(table.children.len())?;
            let Some(row) = row_mut(&mut table, cell.row, (&mut room, &mut *self.work, self.limits))? else { continue };
            if !words.is_empty() {
                fill_up(row, cell.column, (&mut room, &mut *self.work, self.limits))?;
            }
            let Some(element) = cell_of(row, cell.column, (&mut room, &mut *self.work, self.limits))? else { continue };
            cleared(element, Some(&format!("{MARK}{at}")));
            paragraphs.insert(at, words);
            self.clear_covered(&mut table, (cell.row, cell.column), cell.spans, &mut room)?;
        }
        self.row_heights_anew(&mut table, &edit.rows, &mut room)?;
        self.column_widths_anew(&mut table, &edit.columns, &mut room)?;
        Ok(Anew { element: Cow::Owned(table), paragraphs })
    }

    /// Takes the paragraphs out of the cells that a changed cell covers: its words are all in its own.
    fn clear_covered(
        &mut self,
        table: &mut RawElement,
        (row, column): (u32, u32),
        (rows, columns): (u32, u32),
        room: &mut Room,
    ) -> Result<(), WriteError> {
        // A span says no more places than a table has.
        let most = u32::try_from(MAX_TABLE_CELLS).unwrap_or(u32::MAX);
        let rows = rows.min(most);
        let columns = columns.min(most.checked_div(rows).unwrap_or(most).max(1));
        self.work.charge_steps(rows.saturating_mul(columns) as usize)?;
        for down in 0..rows {
            for right in u32::from(down == 0)..columns {
                let Some(cells) = row_mut(table, row.saturating_add(down), (&mut *room, &mut *self.work, self.limits))? else { break };
                let Some(cell) = cell_of(cells, column.saturating_add(right), (&mut *room, &mut *self.work, self.limits))? else { break };
                if cell.children.iter().any(is_words) {
                    cleared(cell, None);
                }
            }
        }
        Ok(())
    }

    /// The paragraphs of a cell's words as a new shape's, with their links; none for a cell that holds no words. The links that are not written are told, `page` and `object` naming the table.
    fn paragraphs_anew(&mut self, cell: &CellEdit, page: &ScanPage, (page_id, object): (u32, u32)) -> Result<String, WriteError> {
        if !shows_words(&cell.new) {
            return Ok(String::new());
        }
        let Some(edit) = self.edit_of(None, &cell.new)? else { return Ok(String::new()) };
        let shape =
            ScanShape { kids: (0, 0), kind: Kind::Custom, open: (0, 0), close_start: 0, end: 0, lead: 0, link: None, parent: 0, scope: page.scope };
        let (words, done) = self.first_paragraphs(&shape, &edit)?;
        // The links that the text no longer holds, though no person took their words out, are told with those that cannot be written, as a save into the file tells them.
        let lost = done.links_left;
        if lost > 0
            && let Some(at) = self.doc.pages.iter().position(|held| held.id == page_id)
        {
            self.work.charge_steps(at)?;
            self.note_links_left(lost, (at, object))?;
        }
        Ok(words)
    }
}

/// Takes out each comment and each processing instruction of the file's own that holds a mark, so that no paragraphs go where it stands.
fn unmark(element: &mut RawElement) {
    let mut open = vec![element];
    while let Some(element) = open.pop() {
        element.children.retain(|node| !matches!(node, RawNode::Comment(words) | RawNode::Pi { data: words, .. } if words.contains(MARK)));
        open.extend(element.children.iter_mut().filter_map(|node| match node {
            RawNode::Element(child) => Some(child),
            _ => None,
        }));
    }
}

/// Whether the node is a paragraph or a list: what a cell's words are.
fn is_words(node: &RawNode) -> bool {
    matches!(node, RawNode::Element(child) if matches!(local_name(&child.name), "p" | "h" | "list"))
}

/// Takes the paragraphs and lists out of `cell`, and what it says of a value, and puts the comment `mark` where the first stood.
fn cleared(cell: &mut RawElement, mark: Option<&str>) {
    let first = cell.children.iter().position(is_words).unwrap_or(cell.children.len());
    cell.children.retain(|node| !is_words(node));
    if let Some(mark) = mark {
        cell.children.insert(first.min(cell.children.len()), RawNode::Comment(mark.into()));
    }
    cell.attrs = diacraft_doc::RawAttrs::from_pairs(cell.attrs.iter().filter(|(name, _)| !says_value(name)));
}

/// The element of the row `row` of `table`, a repeated one split first so that it stands for that place alone.
pub(super) fn row_mut<'a>(
    table: &'a mut RawElement,
    mut row: u32,
    (room, work, limits): (&mut Room, &mut WriteWork, &Limits),
) -> Result<Option<&'a mut RawElement>, WriteError> {
    let mut path = Vec::new();
    if !row_path(table, &mut row, &mut path) {
        return Ok(None);
    }
    let Some(at) = path.pop() else { return Ok(None) };
    let mut group = table;
    for step in path {
        group = match group.children.get_mut(step) {
            Some(RawNode::Element(child)) => child,
            _ => return Ok(None),
        };
    }
    single(group, at, ("number-rows-repeated", row), (room, work, limits))
}

/// The element of the cell at `column` of `row`, a repeated one split first so that it stands for that place alone.
fn cell_of<'a>(
    row: &'a mut RawElement,
    mut column: u32,
    (room, work, limits): (&mut Room, &mut WriteWork, &Limits),
) -> Result<Option<&'a mut RawElement>, WriteError> {
    let found = cells_of(row).find(|(_, cell)| holds(stated_in(cell, "number-columns-repeated"), &mut column)).map(|(at, _)| at);
    let Some(found) = found else { return Ok(None) };
    single(row, found, ("number-columns-repeated", column), (room, work, limits))
}

/// Gives `row` the cells it lacks up to `column`: the read draws an empty cell in each place past the last one of a row, and this one gets words.
fn fill_up(row: &mut RawElement, column: u32, (room, work, limits): (&mut Room, &mut WriteWork, &Limits)) -> Result<(), WriteError> {
    let held = cells_of(row).fold(0_u32, |held, (_, cell)| held.saturating_add(stated_in(cell, "number-columns-repeated")));
    let after = cells_of(row).last().map_or(row.children.len(), |(at, _)| at.saturating_add(1));
    let cell = RawElement { name: cell_in(&row.name).into(), attrs: diacraft_doc::RawAttrs::default(), children: Vec::new() };
    let lacking = lacking(held, column);
    for _ in 0..lacking {
        charge_element(&cell, room, work, limits)?;
    }
    row.children.splice(after..after, std::iter::repeat_n(RawNode::Element(cell), lacking as usize));
    Ok(())
}

/// The cells of `row`, each with its place among the nodes of the row.
fn cells_of(row: &RawElement) -> impl Iterator<Item = (usize, &RawElement)> {
    row.children.iter().enumerate().filter_map(|(at, node)| match node {
        RawNode::Element(cell) if matches!(local_name(&cell.name), "table-cell" | "covered-table-cell") => Some((at, cell)),
        _ => None,
    })
}

/// The places of the elements from `group` down to the row that holds the row `row`, which counts down the rows passed; `row` is left as how far into that element's repeat it is.
fn row_path(group: &RawElement, row: &mut u32, path: &mut Vec<usize>) -> bool {
    for (at, node) in group.children.iter().enumerate() {
        let RawNode::Element(child) = node else { continue };
        let name = local_name(&child.name);
        if name == "table-row" {
            let repeated = stated_in(child, "number-rows-repeated");
            if holds(repeated, row) {
                path.push(at);
                return true;
            }
        } else if matches!(name, "table-header-rows" | "table-rows" | "table-row-group") {
            path.push(at);
            if row_path(child, row, path) {
                return true;
            }
            path.pop();
        }
    }
    false
}

/// The element at `at` of `group` for the one place `offset` of the repeat its `local` attribute states: the places before and after it get elements of their own.
fn single<'a>(
    group: &'a mut RawElement,
    mut at: usize,
    (local, offset): (&str, u32),
    (room, work, limits): (&mut Room, &mut WriteWork, &Limits),
) -> Result<Option<&'a mut RawElement>, WriteError> {
    let Some(RawNode::Element(element)) = group.children.get(at) else { return Ok(None) };
    let repeated = stated_in(element, local);
    if repeated > 1 {
        // Two copies more than the element that goes: the places before this one and after it.
        charge_element(element, room, work, limits)?;
        charge_element(element, room, work, limits)?;
        let (before, after) = around(repeated, offset);
        let mut pieces = Vec::new();
        if before > 0 {
            pieces.push(RawNode::Element(repeated_by(element, local, before)));
        }
        let within = at.saturating_add(pieces.len());
        pieces.push(RawNode::Element(repeated_by(element, local, 1)));
        if after > 0 {
            pieces.push(RawNode::Element(repeated_by(element, local, after)));
        }
        group.children.splice(at..=at, pieces);
        at = within;
    }
    Ok(match group.children.get_mut(at) {
        Some(RawNode::Element(element)) => Some(element),
        _ => None,
    })
}

/// Takes the room of a copy of `element` before it is made: its names, attributes and words, and what each node holds beside them.
pub(super) fn charge_element(element: &RawElement, room: &mut Room, work: &mut WriteWork, limits: &Limits) -> Result<(), WriteError> {
    let mut open = vec![element];
    while let Some(element) = open.pop() {
        let mut bytes = NODE_BYTES.saturating_add(element.name.len());
        for (name, value) in element.attrs.iter() {
            bytes = bytes.saturating_add(name.len()).saturating_add(value.len()).saturating_add(NODE_BYTES);
        }
        for node in &element.children {
            match node {
                RawNode::Element(child) => open.push(child),
                RawNode::Text(text) | RawNode::Comment(text) => bytes = bytes.saturating_add(text.len()).saturating_add(NODE_BYTES),
                RawNode::Pi { target, data } => bytes = bytes.saturating_add(target.len()).saturating_add(data.len()).saturating_add(NODE_BYTES),
            }
        }
        work.charge_steps(1)?;
        room.take(bytes, work, limits)?;
    }
    Ok(())
}

/// `element` standing for `times` places.
fn repeated_by(element: &RawElement, local: &str, times: u32) -> RawElement {
    let mut out = element.clone();
    let name = element.attrs.iter().map(|(name, _)| name).find(|name| local_name(name) == local).map(str::to_owned);
    out.attrs = diacraft_doc::RawAttrs::from_pairs(element.attrs.iter().filter(|(name, _)| local_name(name) != local));
    if times > 1
        && let Some(name) = name
    {
        out.attrs.push(&name, &times.to_string());
    }
    out
}
