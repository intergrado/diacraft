//! What the sheets of a drawing hold: their cells, sections and rows, the formulas and the lists that they stand in.

use std::sync::Arc;

use diacraft_doc::{Cell, CellExtra, CellName, Cells, Connect, Connects, FormulaSlot, ROW_SCAN_LIMIT, Row, Section, SectionName, SharedVec, Sheet};
use diacraft_formula::Formula;
use diacraft_sheetxml::model::FORMULA_NODE_BYTES;

use super::{COUNTS, Weight, allocation, table};

/// The bytes that a leaf of the map of cells is asked for: eleven names and cells, the link to its parent and two counts. A map of one cell has a leaf.
const LEAF: usize = (11 * (size_of::<CellName>() + size_of::<Cell>()) + 12).next_multiple_of(8);

/// What a node with leaves under it has more: twelve links.
const LINKS: usize = 12 * size_of::<usize>();

/// The fewest entries of a node that is not the root, and with it the one that stands between it and the next.
const FEWEST: usize = 6;

/// The bytes of a place in the table by which the rows of a long section are found: a name and a place.
const ROW_PLACE: usize = 40;

impl Weight {
    /// The chunks of a list that its copies share, and what `each` weighs of its elements.
    pub(in crate::figures) fn list<T>(&mut self, list: &SharedVec<T>, mut each: impl FnMut(&mut Weight, &T)) {
        let Some(top) = list.top_arc() else { return };
        self.held_once(top, |weight, chunks| {
            weight.places(chunks);
            for chunk in chunks {
                weight.held_once(chunk, |weight, elements| {
                    weight.places(elements);
                    elements.iter().for_each(|element| each(weight, element));
                });
            }
        });
    }

    pub(in crate::figures) fn connects(&mut self, connects: &Connects) {
        let Some(list) = connects.shared_list() else { return };
        self.held_once(list, |weight, list| {
            weight.places(list);
            list.iter().for_each(|connect| weight.connect(connect));
        });
    }

    /// What a connection holds beside its place in a list.
    pub(crate) fn connect(&mut self, connect: &Connect) {
        let Connect { from_sheet: _, from_cell, from_part: _, to_sheet: _, to_cell, to_part: _, raw, ext, derived: _ } = connect;
        self.texts([from_cell, to_cell]);
        self.raw(raw);
        self.kept_slot(ext);
    }

    pub(crate) fn sheet(&mut self, sheet: &Arc<Sheet>) {
        self.held_once(sheet, |weight, sheet| {
            let Sheet { links: _, cells, sections, raw, passthrough, ext } = sheet;
            weight.cells(cells);
            weight.places(sections);
            sections.iter().for_each(|section| weight.section(section));
            weight.raw(raw);
            weight.passthrough(passthrough);
            weight.kept_slot(ext);
        });
    }

    pub(crate) fn section_name(&mut self, name: &SectionName) {
        if name.is_allocated() {
            self.add(name.as_str().len().saturating_add(COUNTS));
        }
    }

    pub(crate) fn section(&mut self, section: &Arc<Section>) {
        self.held_once(section, |weight, section| {
            let Section { name, ix: _, del: _, cells, rows, raw, passthrough, ext } = section;
            weight.section_name(name);
            weight.cells(cells);
            weight.places(rows);
            if rows.len() > ROW_SCAN_LIMIT && rows.first().is_some_and(|row| row.name.is_some()) {
                weight.add(table(rows.len(), ROW_PLACE));
            }
            rows.iter().for_each(|row| weight.row(row));
            weight.raw(raw);
            weight.passthrough(passthrough);
            weight.kept_slot(ext);
        });
    }

    fn row(&mut self, row: &Arc<Row>) {
        self.held_once(row, |weight, row| {
            let Row { name, ix: _, local_name, row_type, del: _, cells, raw, passthrough, ext } = row;
            weight.texts([name, local_name, row_type]);
            weight.cells(cells);
            weight.raw(raw);
            weight.passthrough(passthrough);
            weight.slot(ext, |weight, odf| weight.odf_row(odf));
        });
    }

    fn cells(&mut self, cells: &Cells) {
        self.bytes = self.bytes.saturating_add(cells_nodes(cells.len()));
        if let Some(names) = cells.read_order_list() {
            self.held_once(names, |weight, names| weight.places(names));
        }
        for (name, cell) in cells {
            if name.is_allocated() {
                self.add(name.as_str().len().saturating_add(COUNTS));
            }
            self.cell(cell);
        }
    }

    /// What a cell holds beside its place in the map.
    fn cell(&mut self, cell: &Cell) {
        let Cell { formula, value, unit, error, raw, extra } = cell;
        if let FormulaSlot::Local(formula) = formula {
            self.formula(formula);
        }
        if let Some(value) = value {
            self.text(value.shared_text());
        }
        self.texts([unit, error]);
        self.raw(raw);
        if let Some(extra) = extra {
            self.held_once(extra, |weight, CellExtra { text, passthrough, ext }| {
                weight.texts([text]);
                weight.passthrough(passthrough);
                weight.kept_slot(ext);
            });
        }
    }

    /// A formula with its text and its tree, whose strings are parts of the text.
    fn formula(&mut self, formula: &Arc<Formula>) {
        self.held_once(formula, |weight, formula| {
            weight.text(&formula.source);
            let nodes = formula.node_count();
            if nodes > 0 {
                weight.add(formula.source.len());
                weight.bytes = weight.bytes.saturating_add(FORMULA_NODE_BYTES.saturating_mul(nodes as u64));
            }
        });
    }
}

/// The bytes of memory that the nodes of a map of `count` cells take **at the most**: a map that was filled a cell at a time has nodes that are half empty.
fn cells_nodes(count: usize) -> u64 {
    if count == 0 {
        return 0;
    }
    let mut level = if count <= 11 { 1 } else { count.saturating_add(1) / FEWEST };
    let mut bytes = allocation(LEAF).saturating_mul(level as u64);
    while level > 1 {
        level = if level <= 12 { 1 } else { level / FEWEST };
        bytes = bytes.saturating_add(allocation(LEAF + LINKS).saturating_mul(level as u64));
    }
    bytes
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/figures/weight/sheets/tests.rs"]
mod tests;
