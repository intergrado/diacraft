//! The rows of letters, paragraphs and tabs that the formulas of a drawing name by number, as `Char.Size[2]` does.
//!
//! **No formula is written anew.** A row that one names keeps its number and its format, or the section keeps the numbers it had: a text of three runs whose second row a formula names has its other rows
//! numbered around it. A formula counts for the shape that has it, for the shapes that take it from a master, and for the master of a shape. One that names a cell of another sheet, or a cell by a text
//! as `SETF("Char.Size[2]",…)` does, counts for every shape of the drawing.

use std::collections::{BTreeSet, HashMap};

use diacraft_doc::{Document, FormulaSlot, Owner, Resolver, ShapeRef, Sheet, row_number_to_ix, section_spelling};
use diacraft_formula::{CellRef, Index, digits_value, reference_spans};

use super::each_kind::EachKind;
use super::kind::Kind;
use super::row_set::RowSet;
use crate::pages::follow::each_shape;
use crate::pages::text_rows::formula_rows::{cells_in, says_a_section};

/// How many bytes of a formula one look goes over for the name of a section.
const BYTES_A_LOOK: usize = 16;

/// The names that a text can say before the dot of a cell of one of the three sections.
const SPELLED: [(Kind, [&str; 2]); 3] =
    [(Kind::Letters, ["char.", "character."]), (Kind::Paragraphs, ["para.", "paragraph."]), (Kind::Tabs, ["tabs.", "tabs["])];

/// The rows that the formulas of a drawing name.
#[derive(Debug, Default)]
pub(super) struct NamedRows {
    /// The ones of every shape.
    everywhere: EachKind<RowSet>,
    /// The ones that the formulas of a shape name, and for a master shape those of the shapes that stand for it too.
    of: HashMap<ShapeRef, EachKind<RowSet>>,
}

impl NamedRows {
    /// The rows that the formulas of the drawing of `resolver` name. `may_look` is asked before a sheet or a formula is looked at; the answer is `None` when it says no.
    pub(super) fn of(resolver: &Resolver<'_>, may_look: impl Fn(usize) -> bool) -> Option<NamedRows> {
        let doc: &Document = resolver.document();
        let mut named = NamedRows::default();
        let sheets = [&doc.sheet].into_iter().chain(doc.styles.iter().map(|style| &style.sheet));
        let sheets = sheets.chain(doc.masters.iter().map(|master| &master.sheet)).chain(doc.pages.iter().map(|page| &page.sheet));
        for sheet in sheets {
            // A style is every shape's that uses it, and the rows of the others are asked for by none of their formulas.
            let own = named.everywhere_and_of(sheet, &may_look)?;
            for kind in Kind::ALL {
                named.everywhere.get_mut(kind).add_all_of(own.get(kind));
            }
        }
        let owners = doc.masters.iter().map(|master| (Owner::Master(master.id), &master.shapes));
        for (owner, shapes) in owners.chain(doc.pages.iter().map(|page| (Owner::Page(page.id), &page.shapes))) {
            let mut ended = false;
            each_shape(shapes, |path, shape| {
                let own = if ended { None } else { named.everywhere_and_of(&shape.sheet, &may_look) };
                let Some(own) = own else {
                    ended = true;
                    return;
                };
                if !own.any(|rows| !rows.is_empty()) {
                    return;
                }
                let at = ShapeRef { owner, path: path.to_vec() };
                let master = resolver.master_step(&at).ok().flatten().map(|step| step.shape);
                for at in [Some(at), master].into_iter().flatten() {
                    let held = named.of.entry(at).or_default();
                    for kind in Kind::ALL {
                        held.get_mut(kind).add_all_of(own.get(kind));
                    }
                }
            });
            if ended {
                return None;
            }
        }
        Some(named)
    }

    /// The rows that the formulas of `sheet` name of its own; the ones that they name of every shape are added to those.
    fn everywhere_and_of(&mut self, sheet: &Sheet, may_look: &impl Fn(usize) -> bool) -> Option<EachKind<RowSet>> {
        let mut own: EachKind<RowSet> = EachKind::default();
        for cell in cells_in(sheet) {
            let source = if let FormulaSlot::Local(formula) = &cell.formula { &*formula.source } else { "" };
            if !may_look((source.len() / BYTES_A_LOOK).saturating_add(1)) {
                return None;
            }
            if !says_a_section(source) {
                continue;
            }
            if !may_look(source.len()) {
                return None;
            }
            for span in reference_spans(source).into_iter().flatten() {
                if let Some((kind, ix)) = row_named(&span.reference) {
                    let set = if span.reference.qualifiers.is_empty() { &mut own } else { &mut self.everywhere };
                    set.get_mut(kind).add(ix);
                }
            }
            for text in quoted(source).filter(|text| says_a_section(text)) {
                self.named_by_a_text(text);
            }
        }
        Some(own)
    }

    /// What a text in quotes names: it is a formula, or the name of a cell, for the functions that take one. A text that says a section before a dot and reads as no formula may be a part of one.
    fn named_by_a_text(&mut self, text: &str) {
        let spans = reference_spans(text).unwrap_or_default();
        for (kind, ix) in spans.iter().filter_map(|span| row_named(&span.reference)) {
            self.everywhere.get_mut(kind).add(ix);
        }
        if spans.is_empty() {
            let lower = text.to_ascii_lowercase();
            for (kind, names) in &SPELLED {
                if names.iter().any(|name| before_a_name(&lower, name)) {
                    self.everywhere.get_mut(*kind).add(None);
                }
            }
        }
    }

    /// Whether a formula names one of the rows `moved` of `kind` for the shape at `at`, which stands for the master shape `master`.
    pub(super) fn holds_one_of(&self, at: &ShapeRef, master: Option<&ShapeRef>, kind: Kind, moved: &BTreeSet<u32>) -> bool {
        let of = |at: &ShapeRef| self.of.get(at).map(|rows| rows.get(kind));
        [Some(self.everywhere.get(kind)), of(at), master.and_then(of)].into_iter().flatten().any(|rows| rows.holds_one_of(moved))
    }
}

/// Whether `text` says `name` right before a letter or a digit.
fn before_a_name(text: &str, name: &str) -> bool {
    text.match_indices(name).any(|(at, _)| text.as_bytes().get(at.saturating_add(name.len())).is_some_and(u8::is_ascii_alphanumeric))
}

/// The texts in quotes of a formula. (A quote inside one is written twice, and ends one text and begins the next.)
fn quoted(source: &str) -> impl Iterator<Item = &str> {
    source.split('"').skip(1).step_by(2)
}

/// The kind and the `IX` of the row of which `reference` names a cell: `Char.Size[2]`, or `Char.Size2`, is the row of `IX` 1, and `Char.Size` that of 0. `None` for the row of a
/// `Tabs` cell, whose number says the row and the stop together: it stands for every row.
fn row_named(reference: &CellRef) -> Option<(Kind, Option<u32>)> {
    let [section, cell] = reference.path.as_slice() else { return None };
    let is_called = |name: &str| section.name.eq_ignore_ascii_case(name);
    let kind = Kind::ALL.into_iter().find(|kind| is_called(kind.section()) || section_spelling(kind.section()).is_some_and(is_called))?;
    if kind == Kind::Tabs {
        return Some((kind, None));
    }
    let digits = cell.name.get(cell.name.trim_end_matches(|c: char| c.is_ascii_digit()).len()..).unwrap_or_default();
    let number = match &cell.index {
        Some(Index::Number(number)) => *number,
        Some(Index::Name(_)) => return Some((kind, None)),
        None if digits.is_empty() => return Some((kind, Some(0))),
        None => digits_value(digits.as_bytes())?,
    };
    Some((kind, Some(row_number_to_ix(false, number)?)))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/vsdx/src/pages/text_runs/named_rows/tests.rs"]
mod tests;
