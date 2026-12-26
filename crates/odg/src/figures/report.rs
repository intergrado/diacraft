//! What the report of a read holds in memory beside the drawing that the read gave ([`held_by_a_report`]): the entries of its index, and what the markup alone gives the sheets.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Document, Page, Sheet, Style};

use super::held::held_bytes;
use super::weight::Weight;
use crate::ext::docfile::Native;
use crate::report::ReadReport;

/// What a node of an ordered map of counts by name holds at the most: eleven names and counts, the links to twelve nodes more, and what stands before them.
const NODE_BYTES: usize = 11 * (size_of::<&str>() + size_of::<u64>()) + 12 * 8 + 16;

/// The entries that a node of such a map has at the least, but for the first node.
const NODE_ENTRIES: usize = 5;

impl Weight {
    fn names_of(&mut self, map: &BTreeMap<&'static str, u64>) {
        if !map.is_empty() {
            self.add((map.len() / NODE_ENTRIES).saturating_add(1).saturating_mul(NODE_BYTES));
        }
    }

    /// The lists of the report itself, whose length the file gives.
    fn lists_of(&mut self, report: &ReadReport) {
        [&report.kept, &report.not_kept, &report.warning_counts].into_iter().for_each(|map| self.names_of(map));
        self.places(&report.warnings);
        for text in report.warnings.iter().chain(&report.generator).chain(&report.office_version) {
            self.string(text);
        }
        self.places(&report.unrouted);
        report.unrouted.iter().filter_map(|line| line.skew.as_ref()).for_each(|skew| self.skew(skew));
        self.places(&report.masters.0);
        for master in &report.masters.0 {
            [Some(&master.name), master.layout.as_ref(), master.style.as_ref()].into_iter().flatten().for_each(|name| self.string(name));
        }
    }

    fn native(&mut self, native: &Native) {
        self.places(&native.pages);
        self.places(&native.styles);
        self.map(&native.masters);
        for (name, of) in native.masters.values() {
            [Some(name), of.as_ref()].into_iter().flatten().for_each(|name| self.string(name));
        }
        self.places(&native.copies);
        native.copies.iter().flat_map(|(copy, of)| [copy, of]).for_each(|name| self.string(name));
    }
}

/// A drawing of the sheets that `native` holds, and of the shapes that the index holds and the drawing does not: what they hold is weighed as a drawing's.
fn as_a_drawing(report: &ReadReport) -> Document {
    let Native { sheet, pages, styles, new_page_layers, masters: _, copies: _ } = &report.native;
    let mut doc = Document::empty();
    doc.sheet = sheet.clone();
    let of_pages = pages.iter().map(|page| Style { name_u: page.name_u.clone(), sheet: page.sheet.clone(), ..Style::default() });
    let of_styles =
        styles.iter().map(|style| Style { name: style.name.clone(), name_u: style.name_u.clone(), sheet: style.sheet.clone(), ..Style::default() });
    let layers = new_page_layers
        .iter()
        .map(|layers| Style { sheet: Arc::new(Sheet { sections: vec![layers.clone()], ..Sheet::default() }), ..Style::default() });
    doc.styles = of_pages.chain(of_styles).chain(layers).map(Arc::new).collect();
    let mut beside = Page::new(0, "");
    beside.shapes = report.index.entries().iter().flat_map(|entry| entry.shapes_beside().cloned()).collect();
    doc.pages.push(Arc::new(beside));
    doc
}

/// The bytes of memory that `report` holds beside the drawing that its read gave, each allocation once.
pub(crate) fn held_by_a_report(report: &ReadReport) -> u64 {
    let mut weight = Weight::default();
    report.index.weigh(&mut weight);
    weight.lists_of(report);
    weight.native(&report.native);
    weight.bytes().saturating_add(held_bytes(&as_a_drawing(report)))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/figures/report/tests.rs"]
mod tests;
