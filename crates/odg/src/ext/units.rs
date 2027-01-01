//! The list of `units` in DiaCraft's data (the bullet on the unit of a length): the unit a length shows in where it
//! is not the one the reader gives it. It is read from text, written as text and put on a sheet here; [`lengths`] says which cells are lengths and
//! which of them a save names, and [`entries`] does the same for the entries of the document file.

pub(crate) mod edits;
pub(crate) mod entries;
pub(crate) mod groups;
pub(crate) mod lengths;
pub(crate) mod members;
pub(crate) mod place;
pub(crate) mod shared_units;
pub(crate) mod written;

pub(crate) use place::Place;

use std::collections::HashMap;
use std::convert::Infallible;
use std::sync::Arc;

use diacraft_doc::{Section, Sheet};

use super::payload::read_units;
use crate::error::OdgError;
use crate::read::Reader;
use shared_units::RowChange;

/// The name of the attribute, on a shape's style and on a `group`, `page` or `style` entry.
pub(crate) const ATTR: &str = "units";

/// A list of `units`: the unit of every frame and outline cell, and the units of single cells. A later token goes over an earlier one.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Units {
    /// The token that is a unit alone.
    pub alone: Option<Unit>,
    /// The tokens that name cells, in the order they are written.
    pub cells: Vec<(Place, Unit)>,
}

/// Whose sheet a list is for, which says what its token of a unit alone stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Of {
    /// A shape or a group.
    Shape,
    Page,
    Style,
}

/// The `U` of a cell, `None` for a cell with none (`-` in the file).
pub(crate) type Unit = Option<Arc<str>>;

/// The rows' tokens by section name, section `IX`, row place (`None` for every row) and cell name, each with its place in the list.
type RowTokens<'a> = HashMap<(&'a str, Option<u32>, Option<u32>, &'a str), (usize, &'a Unit)>;

impl Units {
    /// Whether the list names nothing.
    pub(crate) fn is_empty(&self) -> bool {
        self.alone.is_none() && self.cells.is_empty()
    }

    /// The list as the attribute has it: the tokens separated by one space.
    pub(crate) fn text(&self) -> String {
        let alone = self.alone.iter().map(|unit| unit_text(unit).to_owned());
        let cells = self.cells.iter().map(|(place, unit)| format!("{}={}", place.text(), unit_text(unit)));
        alone.chain(cells).collect::<Vec<_>>().join(" ")
    }

    /// The list `text` says, and how many of its tokens do not read and are left out. A token of a unit alone reads only as the first.
    pub(crate) fn parse(text: &str) -> (Units, usize) {
        let mut out = Units::default();
        let mut unread = 0usize;
        for (at, token) in text.split_ascii_whitespace().enumerate() {
            match token.split_once('=') {
                None => match unit_of(token).filter(|_| at == 0) {
                    Some(unit) => out.alone = Some(unit),
                    None => unread = unread.saturating_add(1),
                },
                Some((place, unit)) => match (Place::parse(place), unit_of(unit)) {
                    (Some(place), Some(unit)) => out.cells.push((place, unit)),
                    _ => unread = unread.saturating_add(1),
                },
            }
        }
        (out, unread)
    }

    /// Puts `unit` for each cell of `changes`, in place of a token that named it before. A frame cell of the unit alone needs no token of its own.
    pub(crate) fn set(&mut self, changes: &[(Place, Unit)], of: Of) {
        if changes.is_empty() {
            return;
        }
        let named: std::collections::HashSet<&Place> = changes.iter().map(|(place, _)| place).collect();
        self.cells.retain(|(place, _)| !named.contains(place));
        for (place, unit) in changes {
            let said = match place {
                Place::Cell(name) => lengths::stands_alone(of, name) && self.alone.as_ref().is_some_and(|alone| lengths::same(alone, unit)),
                Place::Row { .. } => false,
            };
            if !said {
                self.cells.push((place.clone(), unit.clone()));
            }
        }
    }

    /// Puts the units on `sheet`, whose values and formulas are not touched. A token for a cell, a row or a section the sheet does not hold is passed over.
    pub(crate) fn apply(&self, sheet: &mut Sheet, of: Of) {
        let Ok(()) = self.apply_where(sheet, of, |_| true, copied);
    }

    /// [`Units::apply`] for a shape whose `Geometry` sections are its master's: they are the counterpart's, units and all. **One copy of them is held for every shape
    /// that says the same**, so a unit put on a cell would give the shape a copy of its own that nothing has charged.
    pub(crate) fn apply_beside_the_masters(&self, sheet: &mut Sheet) {
        let Ok(()) = self.apply_where(sheet, Of::Shape, |section| section.name.as_str() != "Geometry", copied);
    }

    /// [`Units::apply`] on the sheet that a read made, where **what a unit copies is charged before it is copied**, and shapes that say the same units of a section they share go on sharing it
    /// ([`shared_units`]). One that `stays` says the shape does not keep is let be, and nothing of it is copied.
    pub(crate) fn apply_charged(&self, r: &mut Reader<'_>, sheet: &mut Sheet, of: Of, stays: impl Fn(&Section) -> bool) -> Result<(), OdgError> {
        self.apply_where(sheet, of, stays, |section, changes| shared_units::put_shared(r, section, changes))
    }

    /// [`Units::apply`] on the sheet's cells and on the sections `takes` says, whose rows' changes `put` makes.
    fn apply_where<E>(
        &self,
        sheet: &mut Sheet,
        of: Of,
        takes: impl Fn(&Section) -> bool,
        mut put: impl FnMut(&mut Arc<Section>, Vec<RowChange>) -> Result<(), E>,
    ) -> Result<(), E> {
        if self.is_empty() {
            return Ok(());
        }
        let mut own: HashMap<&str, &Unit> = HashMap::new();
        let mut rows: RowTokens<'_> = HashMap::new();
        for (at, (place, unit)) in self.cells.iter().enumerate() {
            match place {
                Place::Cell(name) => {
                    own.insert(name.as_str(), unit);
                }
                Place::Row { section, ix, row, cell } => {
                    rows.insert((section.as_str(), *ix, *row, cell.as_str()), (at, unit));
                }
            }
        }
        for (name, cell) in sheet.cells.iter_mut() {
            let alone = self.alone.as_ref().filter(|_| lengths::stands_alone(of, name.as_str()));
            if let Some(unit) = own.get(name.as_str()).copied().or(alone) {
                cell.unit.clone_from(unit);
            }
        }
        for section in sheet.sections.iter_mut().filter(|section| takes(section)) {
            let changes = self.row_changes(section, &rows, of);
            if !changes.is_empty() {
                put(section, changes)?;
            }
        }
        Ok(())
    }

    /// Whether the list may stand for `other` on `sheet`: each of its words is true of the sheet, and it gives back every unit that `other` does.
    pub(crate) fn says_for(&self, other: &Units, sheet: &Sheet) -> bool {
        let put = |list: &Units, mut on: Sheet| {
            list.apply(&mut on, Of::Shape);
            on
        };
        if put(self, sheet.clone()) != *sheet {
            return false;
        }
        // With a unit on every cell that no word of a list can say, a cell that only `other` names shows.
        let none = no_unit_that_is_said(sheet);
        put(self, put(other, none.clone())) == put(self, none)
    }

    /// The cells of `section`'s rows whose unit the list changes, rows in order.
    fn row_changes(&self, section: &Section, rows: &RowTokens<'_>, of: Of) -> Vec<RowChange> {
        let name = section.name.as_str();
        let alone = self.alone.as_ref().filter(|_| of == Of::Shape && lengths::is_outline(name));
        let mut out = Vec::new();
        for (at, row) in section.rows.iter().enumerate() {
            let place = u32::try_from(at).ok().map(|at| at.saturating_add(1));
            for (cell_name, cell) in &row.cells {
                let one = rows.get(&(name, section.ix, place, cell_name.as_str()));
                let every = rows.get(&(name, section.ix, None, cell_name.as_str()));
                // The later of the two tokens goes over the earlier one.
                let said = match (one, every) {
                    (Some(a), Some(b)) => Some(if a.0 > b.0 { a.1 } else { b.1 }),
                    (a, b) => a.or(b).map(|token| token.1),
                };
                let unit = said.or_else(|| alone.filter(|_| lengths::row_length(name, row.row_type.as_deref(), cell_name.as_str(), cell)));
                if let Some(unit) = unit
                    && cell.unit != *unit
                {
                    out.push((at, cell_name.clone(), unit.clone()));
                }
            }
        }
        out
    }
}

/// Puts `changes` on `section`, which is copied where another shape holds it too.
fn copied(section: &mut Arc<Section>, changes: Vec<RowChange>) -> Result<(), Infallible> {
    shared_units::put(section, &changes);
    Ok(())
}

/// Whether the attributes of a style hold more of DiaCraft's data than `units`: `units` alone makes no shape of a file one that carries data.
pub(crate) fn more_than_units(pairs: &[(String, String)]) -> bool {
    pairs.iter().any(|(local, _)| local != ATTR)
}

/// Puts the list the attributes of a style hold on the sheet the markup gave: for a shape whose style holds no other data of DiaCraft's, and for a
/// group of a flat drawing.
pub(crate) fn on_styled(r: &mut Reader<'_>, pairs: &[(String, String)], sheet: &mut Sheet) -> Result<(), OdgError> {
    if let Some((_, value)) = pairs.iter().find(|(local, _)| local == ATTR) {
        read_units(r, value)?.apply_charged(r, sheet, Of::Shape, |_| true)?;
    }
    Ok(())
}

/// `sheet` with a unit on every cell that no token spells ([`unit_of`]).
fn no_unit_that_is_said(sheet: &Sheet) -> Sheet {
    let unsaid: Unit = Some(Arc::from("?"));
    let mut out = sheet.clone();
    for cell in out.cells.values_mut() {
        cell.unit.clone_from(&unsaid);
    }
    for section in out.sections.iter_mut() {
        for row in Arc::make_mut(section).rows.iter_mut() {
            for cell in Arc::make_mut(row).cells.values_mut() {
                cell.unit.clone_from(&unsaid);
            }
        }
    }
    out
}

fn unit_text(unit: &Unit) -> &str {
    unit.as_deref().unwrap_or("-")
}

/// The unit a token's text says: `-` for none, else ASCII letters, digits and `_`.
fn unit_of(text: &str) -> Option<Unit> {
    if text == "-" {
        return Some(None);
    }
    lengths::is_word(text).then(|| Some(Arc::from(text)))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/ext/units/tests.rs"]
mod tests;
