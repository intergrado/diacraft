//! Whether a shape holds itself all that a master's shape holds, so that being its instance changes nothing it shows.
//!
//! A shape holds a cell only where it is its own ([`Origin::Local`]): one written as inherited (`F="Inh"`) has the name and takes its formula from the master, and with no value its value too. A row
//! holds its type in the same way: one written with none takes its master's.
//!
//! A file may hold any number of rows in either: a master's shape of more than DiaCraft makes is none of its own ([`is_of_a_size`]), and a part is asked by an index of its sections and of the rows of
//! each, so that the work is that of reading it once.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cells, Origin, Row, Section, Shape};

use super::heading::is_on;

/// The most sections, and the most rows of them together, of a master's shape that is taken for one DiaCraft made: a part has a few of the first and some eighty of the second.
const MAX_SECTIONS: usize = 32;
const MAX_ROWS: usize = 512;

/// The most members of it: DiaCraft gives a master one, and another program may put a few beside it.
const MAX_MEMBERS: usize = 8;

/// The sections of a part, by what tells them apart.
struct Own<'a> {
    part: &'a Shape,
    sections: HashMap<Key<'a>, &'a Arc<Section>>,
}

/// What tells a section of a shape from the others, and a row of a section: its name and its number.
type Key<'a> = (Option<&'a str>, Option<u32>);

impl<'a> Own<'a> {
    fn of(part: &'a Shape) -> Own<'a> {
        let mut sections = HashMap::new();
        for section in part.sheet.sections.iter() {
            sections.entry(section_key(section)).or_insert(section);
        }
        Own { part, sections }
    }

    /// Whether the part holds every cell, row, section and text that `held` holds, whose one member is at most the heading a part is given with it.
    fn covers(&self, held: &Shape) -> bool {
        (held.children.is_empty() || is_on(held))
            && (held.text.is_none() || self.part.text.is_some())
            && has_all(&self.part.sheet.cells, &held.sheet.cells)
            && held.sheet.sections.iter().all(|section| self.sections.get(&section_key(section)).is_some_and(|own| section_covered(own, section)))
    }
}

/// Whether `held`, the shape of a master, is of a size that DiaCraft makes one: few members, and in it and in each of them few sections, each of its own name and number, and few rows. What is asked
/// of a master for each of its instances costs no more than that, whatever the file holds.
pub(super) fn is_of_a_size(held: &Shape) -> bool {
    held.children.len() <= MAX_MEMBERS && has_few_rows(held) && held.children.iter().all(|member| member.children.is_empty() && has_few_rows(member))
}

fn has_few_rows(held: &Shape) -> bool {
    let sections = &held.sheet.sections;
    if sections.len() > MAX_SECTIONS || sections.iter().map(|section| section.rows.len()).fold(0, usize::saturating_add) > MAX_ROWS {
        return false;
    }
    sections.iter().map(|section| section_key(section)).collect::<HashSet<Key<'_>>>().len() == sections.len()
}

/// Whether `part` holds every cell, row, section and text that `held` holds.
pub(super) fn covers(part: &Shape, held: &Shape) -> bool {
    Own::of(part).covers(held)
}

/// Takes out of the master's shape `held` what `part` does not hold: `part` then covers it.
pub(super) fn hold_less_than(held: &mut Shape, part: &Shape) {
    let own = Own::of(part);
    if own.covers(held) {
        return;
    }
    if part.text.is_none() {
        held.text = None;
    }
    held.counted_sheet().remove_sections(|section| !own.sections.contains_key(&section_key(section)));
    let sheet = Arc::make_mut(&mut held.sheet);
    keep_cells(&mut sheet.cells, &part.sheet.cells);
    for section in sheet.sections.iter_mut() {
        let Some(own) = own.sections.get(&section_key(section)).map(|own| Arc::clone(own)) else { continue };
        let rows = rows_of(&own);
        let section = Arc::make_mut(section);
        keep_cells(&mut section.cells, &own.cells);
        section.retain_rows(|row| rows.get(&row_key(row)).is_some_and(|own| has_type(own, row)));
        for row in section.rows.iter_mut() {
            let own = rows.get(&row_key(row)).map(|own| Arc::clone(own));
            if let Some(own) = own {
                keep_cells(&mut Arc::make_mut(row).cells, &own.cells);
            }
        }
    }
}

fn keep_cells(held: &mut Cells, own: &Cells) {
    let gone: Vec<String> = held.keys().filter(|name| !owns(own, name.as_str())).map(|name| name.as_str().to_owned()).collect();
    for name in gone {
        held.remove(name.as_str());
    }
}

/// Whether the cell `name` is one of `own`'s: not missing, and not written as inherited.
fn owns(own: &Cells, name: &str) -> bool {
    own.get(name).is_some_and(|cell| cell.origin() == Origin::Local)
}

/// Whether `own` has a cell of its own of every name that `held` has.
fn has_all(own: &Cells, held: &Cells) -> bool {
    held.keys().all(|name| owns(own, name.as_str()))
}

/// Whether the row `own` has a type of its own where `held` has one.
fn has_type(own: &Row, held: &Row) -> bool {
    own.row_type.is_some() || held.row_type.is_none()
}

fn section_covered(own: &Section, held: &Section) -> bool {
    let rows = rows_of(own);
    has_all(&own.cells, &held.cells)
        && held.rows.iter().all(|row| rows.get(&row_key(row)).is_some_and(|own| has_type(own, row) && has_all(&own.cells, &row.cells)))
}

/// The rows of the section, by what tells them apart.
fn rows_of(section: &Section) -> HashMap<Key<'_>, &Arc<Row>> {
    let mut rows = HashMap::new();
    for row in section.rows.iter() {
        rows.entry(row_key(row)).or_insert(row);
    }
    rows
}

fn section_key(section: &Section) -> Key<'_> {
    (Some(section.name.as_str()), section.ix)
}

fn row_key(row: &Row) -> Key<'_> {
    (row.name.as_deref(), row.ix)
}

#[cfg(test)]
#[path = "../../../../../../../../unit-tests/crates/engine/src/draw/container/swimlane/marks/lane_masters/cover/tests.rs"]
mod tests;
