//! The Inventory report's own rules ( `docs/commands/file.md`, "Shape reports"):
//! what a shape's kind is, which shapes count, the row DiaCraft's own connectors count in and the order of
//! the rows. The walk is the nine's ([`super::scan::walk_page`]), and the table and the file are theirs (`table.rs`, `export.rs`); only what a row is
//! differs.
//!
//! **Each rule is one function**, so that a change of the reference's own Inventory report changes one place: [`kind_name`], [`part_text`],
//! [`Tally::add`] (with [`CONNECTOR_KIND`]), [`name_order`] and [`with_what_it_counts`]. A tally
//! counts by the master's `ID` while the walk reads (no name is copied for each shape) and turns the masters into names once, at the end; masters of one
//! name share a row. A drain part counts by its part text, in a second map: it holds at most one entry for each shape read, so the walk's cap
//! bounds both.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use diacraft_doc::{CellAddr, Document, RowKey, Shape, ShapeRef, SheetRef};

use super::defs::{Report, Rows};
use super::scan::plain_whole;
use crate::draw::Reader;
use crate::draw::plumbing::{FITTING_PART, PIPE_PART};
use crate::stencil::store::taken_names::kind_of;

/// The kind of the connectors DiaCraft's Connector tool makes, which no master makes: the name of the connector of the reference, so that they
/// share a row with the instances of every master of this exact name.
pub(crate) const CONNECTOR_KIND: &str = "Dynamic connector";

/// The shapes of a page counted by kind.
#[derive(Clone, Debug, Default)]
pub(super) struct Tally {
    /// How many counted shapes name each master `ID` whose master has a name.
    by_master: HashMap<u32, usize>,
    /// The `ID`s of the masters that were found to have no name, so that a master is judged once.
    nameless: HashSet<u32>,
    /// How many counted shapes are connectors of DiaCraft's own.
    connectors: usize,
    /// How many counted drain parts have each part text.
    by_text: HashMap<String, usize>,
    /// How many shapes were counted in all.
    counted: usize,
}

impl Tally {
    /// Counts `shape`, which the walk read at `at`, when it counts: a drain part with a part text, a shape whose master has a name, or a
    /// connector of DiaCraft's own. Any other shape is left out.
    pub(super) fn add(&mut self, reader: &Reader<'_>, at: &ShapeRef, shape: &Shape) {
        if let Some(text) = part_text(reader, at) {
            bump(&mut self.by_text, text, 1);
            self.counted = self.counted.saturating_add(1);
            return;
        }
        match shape.master {
            Some(id) => self.add_of_master(reader.doc(), id),
            None if is_own_connector(reader, at, shape) => {
                self.connectors = self.connectors.saturating_add(1);
                self.counted = self.counted.saturating_add(1);
            }
            None => {}
        }
    }

    /// Counts a shape of master `id` when that master of `doc` has a name.
    fn add_of_master(&mut self, doc: &Document, id: u32) {
        if !self.by_master.contains_key(&id) {
            if self.nameless.contains(&id) {
                return;
            }
            if kind_name(doc, Some(id)).is_none() {
                self.nameless.insert(id);
                return;
            }
        }
        let n = self.by_master.entry(id).or_insert(0);
        *n = n.saturating_add(1);
        self.counted = self.counted.saturating_add(1);
    }

    /// How many shapes were counted.
    pub(super) fn counted(&self) -> usize {
        self.counted
    }

    /// The rows: each kind's name with how many shapes are of it, in [`name_order`]; masters of one name share a row, and the connectors of
    /// DiaCraft's own share the row of [`CONNECTOR_KIND`]. Every row, all of them: a caller keeps as many as its cap lets it.
    pub(super) fn rows(&self, doc: &Document) -> Vec<(String, usize)> {
        let mut by_name: HashMap<String, usize> = HashMap::new();
        for (&id, &n) in &self.by_master {
            if let Some(name) = kind_name(doc, Some(id)) {
                bump(&mut by_name, name, n);
            }
        }
        if self.connectors > 0 {
            bump(&mut by_name, CONNECTOR_KIND.to_owned(), self.connectors);
        }
        for (text, &n) in &self.by_text {
            bump(&mut by_name, text.clone(), n);
        }
        let mut kinds: Vec<(String, usize)> = by_name.into_iter().collect();
        kinds.sort_unstable_by(|a, b| name_order(&a.0, &b.0));
        kinds
    }
}

/// The kind of a shape whose `Master` is `master`: the `Name` of that master of `doc`, else its `NameU`, as plain text (`plain_whole`), or `None`
/// (no master's name) when there is no `Master`, when the drawing holds no master of that `ID`, or when both names are empty. The number a free name put after a built-in master's own
/// name is left off ([`kind_of`]).
pub fn kind_name(doc: &Document, master: Option<u32>) -> Option<String> {
    let name = plain_whole(kind_of(doc.master(master?)?)?);
    (!name.is_empty()).then_some(name)
}

/// The text that the shape at `at` counts by instead of its master's name: the `Prop.Part` of a drain pipe or fitting, made plain, saved or worked
/// out; `None` for a shape that is no part and for one whose text holds nothing but blanks. A shape that is no part is read for the word of a part alone.
fn part_text(reader: &Reader<'_>, at: &ShapeRef) -> Option<String> {
    let sheet = SheetRef::Shape(at.clone());
    let read = |section: &str, row: &str| {
        crate::tally::stencil::inventory_cell_read();
        let addr = CellAddr::in_row(section, None, RowKey::name(row), "Value");
        let found = reader.resolver().resolve(&sheet, &addr)?;
        reader.worked().text_of(&sheet, &addr, &found)
    };
    if !matches!(read("User", "DiaCraftPart")?.trim(), PIPE_PART | FITTING_PART) {
        return None;
    }
    let text = plain_whole(&read("Property", "Part")?);
    // No file holds a longer field than a spreadsheet's cell, and a hostile drawing may.
    (!text.is_empty()).then(|| text.chars().take(diacraft_data::MAX_FIELD_CHARS).collect())
}

/// Whether the shape `shape`, at `at`, is a connector of DiaCraft's own: one-dimensional, with no `Master` and no `MasterShape`, and holding the
/// route marker `User.DiaCraftRoute`. A line of the Line tool holds no marker, and a connector of a master counts by its master's name.
fn is_own_connector(reader: &Reader<'_>, at: &ShapeRef, shape: &Shape) -> bool {
    if shape.master.is_some() || shape.master_shape.is_some() {
        return false;
    }
    let sheet = SheetRef::Shape(at.clone());
    reader.is_routed(&sheet) && reader.is_one_d(&sheet)
}

/// The order of two masters' names: by their lowercase forms, each character's Unicode lowercase, and when those are the same, by their exact
/// text, character by character. Names are not read as numbers: "16-Point Star" comes before "5-Point Star".
pub(crate) fn name_order(a: &str, b: &str) -> Ordering {
    a.chars().flat_map(char::to_lowercase).cmp(b.chars().flat_map(char::to_lowercase)).then_with(|| a.cmp(b))
}

/// `words`, the message of a run or an export of `report` that counted nothing, as that report ends it: Inventory goes on to say what it counts when
/// the walk read at least one shape (`read` above 0), so that a page of drawn shapes does not seem misread; the words of the nine others stand.
pub(super) fn with_what_it_counts(report: &Report, read: usize, words: String) -> String {
    if report.rows == Rows::ByMaster && read > 0 {
        format!(crate::said!("{why} It counts the shapes that come from a master, and connectors."), why = words)
    } else {
        words
    }
}

/// One more on the count of `name`.
fn bump(by_name: &mut HashMap<String, usize>, name: String, n: usize) {
    let held = by_name.entry(name).or_insert(0);
    *held = held.saturating_add(n);
}

/// The note of a run that keeps fewer rows than there are kinds.
pub(crate) fn kinds_note(kept: usize) -> String {
    format!(crate::said!("More than {kept} kinds of shape are on the page: the report keeps the first {kept}."), kept = kept)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/report/inventory/tests.rs"]
mod tests;
