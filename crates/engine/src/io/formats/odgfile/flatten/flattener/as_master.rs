//! **Which `Geometry` sections of a shape are its master's, and what its copy holds for them**.
//!
//! A section is the master's when the shape holds none of its number, or holds the master's rows with every cell inherited or equal to the master's constant. The copy
//! then holds the shape's own section, or one made once for all the shapes of the master that show the same values, and its cells stay inherited: the writer says in a
//! few words that the section is the master's. Any other section is merged with the master's as it was ([`Flattener::merged_section`]).

mod answer;

pub(super) use answer::says_nothing;

use super::{Flattener, MAX_ROWS};
use crate::io::formats::odgfile::flatten::Work;
use answer::{Answer, inherited, judged};
use diacraft_doc::{Cell, CellAddr, CellName, Cells, FormulaSlot, Row, RowKey, Section, SectionKey, Shape, Sheet, SheetRef};
use diacraft_formula::Expr;
use std::collections::hash_map::{DefaultHasher, Entry};
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::sync::Arc;

/// The name of the sections of an outline.
pub(super) const GEOMETRY: &str = "Geometry";

/// What one save has found of the sections that are a master's.
#[derive(Default)]
pub(in crate::io::formats::odgfile::flatten) struct OfMasters {
    /// The answers, by the shape's section and the master's.
    answers: HashMap<(usize, usize), (Answer, Held)>,
    /// The sections made, by the master's and the values they hold.
    made: HashMap<(usize, u64), (Arc<Section>, Arc<Section>)>,
    /// The sections the copies hold and their shapes do not, by the `ID` of the page and of the shape and the number of the section.
    shown: Vec<(u32, u32, Option<u32>)>,
    /// Whether a master's section is worked out from more than the size of its shape, by the section.
    by_other_cells: HashMap<usize, (bool, Arc<Section>)>,
}

/// Two sections, held so that no other is ever at the address of one of them.
type Held = [Arc<Section>; 2];

impl OfMasters {
    /// The sections the copies made so far hold and their shapes do not, by the `ID` of the page and of the shape and the number of the section.
    pub(in crate::io::formats::odgfile::flatten) fn shown(&self) -> &[(u32, u32, Option<u32>)] {
        &self.shown
    }

    /// Notes that the copy of the shape `shape` of the page `page` holds the section `ix`, and the shape does not.
    pub(super) fn leaves(&mut self, page: u32, shape: u32, ix: Option<u32>) {
        self.shown.push((page, shape, ix));
    }

    /// `section`, or the one made before it that holds the same for the master's section `theirs`.
    fn shared(&mut self, theirs: &Arc<Section>, section: Section) -> Arc<Section> {
        let mut values = DefaultHasher::new();
        for cell in section.cells.values().chain(section.rows.iter().flat_map(|row| row.cells.values())) {
            cell.value.hash(&mut values);
        }
        match self.made.entry((Arc::as_ptr(theirs) as usize, values.finish())) {
            Entry::Occupied(known) if *known.get().1 == section => Arc::clone(&known.get().1),
            // Two lists of values may come to one number.
            Entry::Occupied(_) => Arc::new(section),
            Entry::Vacant(free) => Arc::clone(&free.insert((Arc::clone(theirs), Arc::new(section))).1),
        }
    }
}

impl Work {
    /// Whether a cell of the section of a master has a formula that reads anything but the width and the height of its shape. Each section is looked at once, a step for each row and cell.
    pub(super) fn is_drawn_by_other_cells(&mut self, section: &Arc<Section>) -> Result<bool, String> {
        let key = Arc::as_ptr(section) as usize;
        if let Some((known, _)) = self.of_masters.by_other_cells.get(&key) {
            return Ok(*known);
        }
        let cells = section.rows.iter().map(|row| row.cells.len()).fold(section.cells.len(), usize::saturating_add);
        self.tick((section.rows.len() as u64).saturating_add(cells as u64))?;
        let found = section.cells.values().chain(section.rows.iter().flat_map(|row| row.cells.values())).any(reads_other_cells);
        self.of_masters.by_other_cells.insert(key, (found, Arc::clone(section)));
        Ok(found)
    }
}

impl Flattener<'_, '_, '_> {
    /// Puts into `sheet` the `Geometry` sections that the shape at `at` shows. → the numbers of those that are its master's, which are held as the file is to say them.
    ///
    /// **A line and a connector have none**: a line's element is chosen by the formulas of its outline, and what a connector draws is its route. Nor has a shape of a flat file, which
    /// holds no masters.
    pub(super) fn geometry(
        &self,
        shape: &Shape,
        at: &SheetRef,
        one_d: bool,
        sheet: &mut Sheet,
        work: &mut Work,
    ) -> Result<HashSet<Option<u32>>, String> {
        let mut masters = HashSet::new();
        let Some(master) = self.counterpart(at).filter(|_| !one_d && !work.flat_file) else {
            self.sections(at, GEOMETRY, sheet, work)?;
            return Ok(masters);
        };
        let (own, theirs) = (by_number(&shape.sheet), by_number(&master.sheet));
        for key in self.section_keys(at, GEOMETRY)? {
            work.tick(1)?;
            let of_master = match (own.get(&key.ix), theirs.get(&key.ix)) {
                // A number that two sections have says neither of them.
                (Some(None), _) | (_, None | Some(None)) => None,
                (Some(Some(own)), Some(Some(theirs))) => self.of_master(at, &key, Some(own), theirs, work)?,
                (None, Some(Some(theirs))) => {
                    let made = self.of_master(at, &key, None, theirs, work)?;
                    if made.is_some() {
                        work.of_masters.leaves(self.page, shape.id, key.ix);
                    }
                    made
                }
            };
            match of_master {
                Some(section) => {
                    masters.insert(key.ix);
                    sheet.sections.push(section);
                }
                None => sheet.sections.push(Arc::new(self.merged_section(at, &key, work)?)),
            }
        }
        Ok(masters)
    }

    /// The shape of a master that the shape at `at` stands for.
    pub(super) fn counterpart(&self, at: &SheetRef) -> Option<&Arc<Shape>> {
        let SheetRef::Shape(place) = at else { return None };
        let step = self.look.res.master_step(place).ok()??;
        self.look.res.shape(&step.shape)
    }

    /// What the copy holds for the section `key` of the shape when it is the master's section `theirs`: `own`, the shape's, when that has every value, and else one with
    /// the values the cells work out to. `None` when the section is the shape's own, or a cell of it comes to no value.
    pub(super) fn of_master(
        &self,
        at: &SheetRef,
        key: &SectionKey,
        own: Option<&Arc<Section>>,
        theirs: &Arc<Section>,
        work: &mut Work,
    ) -> Result<Option<Arc<Section>>, String> {
        // One of more rows than a shape may have is refused where it is merged.
        if theirs.rows.len() > MAX_ROWS {
            return Ok(None);
        }
        // A master's section is held to the same rules by itself, for a shape that holds none.
        let answer = answer(own.unwrap_or(theirs), theirs, own.is_none(), work)?;
        match (answer, own) {
            (Answer::Own, _) => return Ok(None),
            (Answer::Whole, Some(own)) => return Ok(Some(Arc::clone(own))),
            _ => {}
        }
        let mut section = Section::new(GEOMETRY, theirs.ix);
        let Some(cells) = self.shown_cells(at, (key, None), (own.map(|own| &own.cells), &theirs.cells), work)? else { return Ok(None) };
        section.cells = cells;
        for (place, row) in theirs.rows.iter().enumerate() {
            let held = own.and_then(|own| own.rows.get(place)).map(|row| &row.cells);
            let Some(cells) = self.shown_cells(at, (key, row.ix.map(RowKey::Ix)), (held, &row.cells), work)? else { return Ok(None) };
            section.rows.push(Arc::new(Row { ix: row.ix, row_type: row.row_type.clone(), cells, ..Row::default() }));
        }
        Ok(Some(work.of_masters.shared(theirs, section)))
    }

    /// The cells of a section or of a row of the shape, each as an instance holds the master's: a formula is inherited and has the value of the shape's own cell, or
    /// what it works out to, and any other cell is the master's constant. `None` when a formula comes to no value.
    fn shown_cells(
        &self,
        at: &SheetRef,
        (key, row): (&SectionKey, Option<RowKey>),
        (own, theirs): (Option<&Cells>, &Cells),
        work: &mut Work,
    ) -> Result<Option<Cells>, String> {
        let mut out = Cells::new();
        for (name, master) in theirs.iter() {
            work.tick(1)?;
            if says_nothing(master) {
                continue;
            }
            let mut cell = Cell { formula: master.formula.clone(), value: master.value.clone(), unit: master.unit.clone(), ..Cell::default() };
            if inherited(master) {
                let held = own.and_then(|cells| cells.get(name)).and_then(|cell| cell.value.clone());
                cell.formula = FormulaSlot::Inherit;
                cell.value = held.or_else(|| self.value_shown(at, &CellAddr { section: Some(key.clone()), row: row.clone(), cell: name.clone() }));
                if cell.value.is_none() {
                    return Ok(None);
                }
            }
            out.insert(CellName::clone(name), cell);
        }
        Ok(Some(out))
    }

    /// The value the cell `addr` of the shape shows: what it works out to, or the one saved nearest.
    fn value_shown(&self, at: &SheetRef, addr: &CellAddr) -> Option<diacraft_doc::Value> {
        let found = self.look.res.resolve(at, addr)?;
        self.look.worked(at, addr, &found).or_else(|| found.value.cell.and_then(|cell| cell.value.clone()))
    }
}

/// The `Geometry` sections of `sheet` by their number, with none for a number that two have.
pub(super) fn by_number(sheet: &Sheet) -> HashMap<Option<u32>, Option<&Arc<Section>>> {
    let mut out = HashMap::new();
    for section in sheet.sections.iter().filter(|section| section.name.as_str() == GEOMETRY) {
        out.entry(section.ix).and_modify(|held| *held = None).or_insert(Some(section));
    }
    out
}

/// How `own` stands to the master's section `theirs`, looked at once for the two: a step for each row and cell the first time. With `itself` the two are one, and its own formulas are no
/// cells of the shape's.
fn answer(own: &Arc<Section>, theirs: &Arc<Section>, itself: bool, work: &mut Work) -> Result<Answer, String> {
    let key = (Arc::as_ptr(own) as usize, Arc::as_ptr(theirs) as usize);
    if let Some((known, _)) = work.of_masters.answers.get(&key) {
        return Ok(*known);
    }
    let answer = judged(own, theirs, itself, work)?;
    work.of_masters.answers.insert(key, (answer, [Arc::clone(own), Arc::clone(theirs)]));
    Ok(answer)
}

/// Whether the formula of the cell reads a cell that is not the width or the height of its own shape. One that does not parse may read any.
fn reads_other_cells(cell: &Cell) -> bool {
    let FormulaSlot::Local(formula) = &cell.formula else { return false };
    let Ok(ast) = &formula.ast else { return true };
    let mut stack: Vec<&Expr> = vec![ast];
    while let Some(expr) = stack.pop() {
        match expr {
            Expr::Ref(r) => {
                let [only] = r.path.as_slice() else { return true };
                let is_size = only.index.is_none() && ["Width", "Height"].iter().any(|size| only.name.eq_ignore_ascii_case(size));
                if !r.qualifiers.is_empty() || !is_size {
                    return true;
                }
            }
            Expr::Call(call) if !call.qualifiers.is_empty() => return true,
            Expr::Call(call) => stack.extend(call.args.iter().flatten()),
            Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
            Expr::Binary(_, a, b) => stack.extend([&**a, &**b]),
            _ => {}
        }
    }
    false
}

#[cfg(test)]
#[path = "../../../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/flatten/flattener/as_master/tests.rs"]
mod tests;
