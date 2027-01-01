//! The rows that a section of letters, paragraphs or tabs is written with, once the runs of the words have their numbers.

use std::cell::{Cell as Counter, RefCell};
use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use diacraft_doc::lang::{KeptStyles, LineLetters, Tag};
use diacraft_doc::whole_row::{Unsaid, is_whole_row, make_whole_row, names_no_face};
use diacraft_doc::{Cell, CellName, FormulaSlot, Resolver, Row, RowKey, Section, SectionKey, Shape, SheetRef, Value};

use super::kind::Kind;
use super::of_master::OfMaster;
use super::takes;

/// The cell of the face of the letters.
const FACE: &str = "Font";

/// Why the rows of a section are not made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NotMade {
    /// A row of stops would be put over one of the master or of a style that has more of them, which no row takes away.
    Stops,
    /// The work or the cells that a save may give are used up.
    Bound,
}

/// The rows of one section that a shape is written with in place of what it holds.
#[derive(Clone, Debug, Default)]
pub(super) struct NewRows {
    /// The rows to put, by their number.
    pub(super) puts: BTreeMap<u32, Arc<Row>>,
    /// The numbers of the rows that go.
    pub(super) gone: BTreeSet<u32>,
}

/// What the rows of one shape are made from.
pub(super) struct RowMaker<'m, 'd> {
    /// The drawing as it was given: what the runs look like.
    pub(super) given: &'m Resolver<'d>,
    /// The drawing with the masters as they are written: what stands under a row of the shape.
    pub(super) under: &'m Resolver<'m>,
    pub(super) sheet: SheetRef,
    pub(super) shape: &'m Shape,
    /// The master shape that it stands for, as it is written.
    pub(super) master: Option<&'m Shape>,
    pub(super) of_master: Option<&'m OfMaster>,
    /// It shows the words of its master, in the master's own text style: a row that it does not hold is the master's.
    pub(super) shows_the_master: bool,
    /// Whether a style holds a row past the first, which none does in the files of another program.
    pub(super) styles_past_first: bool,
    /// What a row says for its face and its language where the drawing says none.
    pub(super) unsaid: Unsaid<'m>,
    /// The runs of the words whose letters are Japanese or Chinese, by the rows that they stand on, and the drawing's language.
    pub(super) letters: LineLetters,
    pub(super) language: &'m Tag,
    /// The kept styles of the drawing, for the language of Asian letters.
    pub(super) kept: &'m KeptStyles,
    /// What is left of the looks, and of the cells that rows may be given.
    pub(super) looks: &'m Counter<usize>,
    pub(super) cells: &'m Counter<usize>,
    /// The rows made so far, by the row that they stand for.
    pub(super) made: RefCell<HashMap<(Kind, u32), Row>>,
}

impl RowMaker<'_, '_> {
    /// The rows of `kind` for runs that stood on the rows `runs`: each has the number of its place where `anew` says so, and the number it had where not. `None` where the shape holds them as they are.
    pub(super) fn rows(&self, kind: Kind, runs: &[u32], anew: bool) -> Result<Option<NewRows>, NotMade> {
        let Ok(section) = section_of(self.shape, kind) else { return Ok(None) };
        let held = by_number(section);
        let old: BTreeSet<u32> = runs.iter().copied().collect();
        let mut out = NewRows::default();
        let mut news = BTreeSet::new();
        let kept = || old.iter().map(|row| (*row, *row));
        let moved = || (0u32..).zip(runs.iter().copied());
        let places: &mut dyn Iterator<Item = (u32, u32)> = if anew { &mut moved() } else { &mut kept() };
        for (new, old) in places {
            news.insert(new);
            self.row(kind, (new, old), &held, runs.len() == 1, &mut out)?;
        }
        for (ix, row) in held.iter().filter(|(ix, _)| !news.contains(ix)) {
            if old.contains(ix) || (row.del && self.master.is_some() && !self.master_has(kind, *ix)) {
                out.gone.insert(*ix);
            } else if self.lacks_cells(kind, *ix, row) {
                out.puts.insert(*ix, Arc::new(self.whole(kind, (*ix, *ix), &held)?));
            }
        }
        Ok((!out.puts.is_empty() || !out.gone.is_empty()).then_some(out))
    }

    /// The row `new` for the run that stood on the row `old`, in `out` where the shape does not hold it so. `is_alone` says that no other run of the kind is there.
    fn row(&self, kind: Kind, (new, old): (u32, u32), held: &BTreeMap<u32, &Arc<Row>>, is_alone: bool, out: &mut NewRows) -> Result<(), NotMade> {
        if self.shows_the_master && !held.contains_key(&old) {
            if new != old && held.contains_key(&new) {
                out.gone.insert(new);
            }
            return Ok(());
        }
        let is_another = new != old || self.of_master.is_some_and(|master| master.others.get(kind).contains(&new));
        let made = match held.get(&new).filter(|_| !is_another) {
            Some(row) if !self.lacks_cells(kind, new, row) => return Ok(()),
            None if !is_another && self.master_has(kind, new) => return Ok(()),
            // The only run of a text takes what stands under a first row that is not there, as in the files of the other program.
            None if !is_another && is_alone && new == 0 => return Ok(()),
            // The first row states what differs from what stands under it, and is empty where nothing does.
            None if !is_another && (new == 0 || !kind.has_whole_rows()) => {
                let mut row = Row { ix: Some(new), ..Row::default() };
                self.say_language(kind, old, &mut row);
                self.counted(row)?
            }
            _ => self.whole(kind, (new, old), held)?,
        };
        out.puts.insert(new, Arc::new(made));
        Ok(())
    }

    /// Says in `row`, for the run that stood on the row `old`, the language of its letters where no one gave it one, and not the drawing's: read back, the run would end its lines by the drawing's.
    fn say_language(&self, kind: Kind, old: u32, row: &mut Row) {
        if kind == Kind::Letters
            && let Some(language) = self.letters.language_to_give(self.given, &self.sheet, old, self.language, self.kept)
        {
            put(row, &CellName::new("LangID"), Cell::constant(Value::from_text(&language)));
        }
    }

    /// The row, once its cells are taken from what is left of them.
    fn counted(&self, row: Row) -> Result<Row, NotMade> {
        if takes(self.cells, row.cells.len().saturating_add(1)) { Ok(row) } else { Err(NotMade::Bound) }
    }

    /// Whether the row `ix` that the shape holds has to state more cells than it does.
    fn lacks_cells(&self, kind: Kind, ix: u32, row: &Row) -> bool {
        ix > 0 && kind.has_whole_rows() && !row.del && !is_whole_row(kind.section(), &self.unsaid, &row.cells)
    }

    /// Whether the master shape is written with the row `ix`.
    fn master_has(&self, kind: Kind, ix: u32) -> bool {
        let section = self.master.and_then(|master| section_of(master, kind).ok().flatten());
        section.is_some_and(|section| section.row(&RowKey::Ix(ix)).is_some_and(|row| !row.del))
    }

    /// A row of the number `new` that says all that the row `old` said here, whatever stands under it.
    fn whole(&self, kind: Kind, (new, old): (u32, u32), held: &BTreeMap<u32, &Arc<Row>>) -> Result<Row, NotMade> {
        let mut row = match self.made.borrow_mut().entry((kind, old)) {
            Entry::Occupied(made) => made.get().clone(),
            Entry::Vacant(slot) => slot.insert(self.standing_for(kind, old, held.get(&old).copied())?).clone(),
        };
        row.ix = Some(new);
        self.say_language(kind, old, &mut row);
        let under = self.names_under(kind, new)?;
        if kind == Kind::Tabs {
            if under.iter().all(|name| row.cells.contains_key(name.as_str())) {
                return self.counted(row);
            }
            // A paragraph with no stops says so with the row marked as deleted; a part of another's stops cannot be taken away.
            return if row.cells.is_empty() { self.counted(Row { ix: Some(new), del: true, ..Row::default() }) } else { Err(NotMade::Stops) };
        }
        for name in under {
            if !row.cells.contains_key(name.as_str()) {
                // What no row of the run gave reads as 0.
                put(&mut row, &name, Cell::constant(Value::from_text("0")));
            }
        }
        self.counted(row)
    }

    /// The row `old` of the shape with every cell that it reads there, as cells of its own.
    fn standing_for(&self, kind: Kind, old: u32, held: Option<&Arc<Row>>) -> Result<Row, NotMade> {
        let mut row = held.filter(|row| !row.del).map(|row| Row::clone(row)).unwrap_or_default();
        let mut cells: BTreeMap<CellName, Cell> =
            row.cells.iter().filter(|(_, cell)| !says_nothing(cell)).map(|(name, cell)| (name.clone(), cell.clone())).collect();
        let key = SectionKey::new(kind.section(), None);
        let looked = if held.is_some_and(|row| row.del) { 0 } else { self.given.row_as_own_cells(&self.sheet, &key, old, &mut cells) };
        if !takes(self.looks, looked.saturating_add(cells.len())) {
            return Err(NotMade::Bound);
        }
        if kind.has_whole_rows() {
            make_whole_row(kind.section(), &self.unsaid, &mut cells);
        }
        if kind == Kind::Letters
            && self.given.group_colour_is_unchosen(&self.sheet, old)
            && let Some(colour) = cells.get_mut("Color")
        {
            colour.formula = FormulaSlot::Inherit;
        }
        for (name, cell) in cells {
            if row.cells.get(name.as_str()) != Some(&cell) {
                put(&mut row, &name, cell);
            }
        }
        Ok(row)
    }

    /// The rows among `named` that the shape holds and that say all that its first row says and nothing else, by their numbers. `None` when there is none to look at, or the looks are used up.
    pub(super) fn copies_of_the_first(&self, kind: Kind, named: &[u32]) -> Option<BTreeMap<u32, &Arc<Row>>> {
        let held = by_number(section_of(self.shape, kind).ok()?);
        let later: Vec<(u32, &Arc<Row>)> =
            named.iter().filter(|ix| **ix > 0).filter_map(|ix| Some((*ix, *held.get(ix).filter(|row| !row.del)?))).collect();
        if later.is_empty() {
            return None;
        }
        let first = self.standing_for(kind, 0, held.get(&0).copied()).ok()?;
        // (A face that names none is that of a file whose root names none.)
        let is_alike = |((name, cell), (its_name, its_cell)): ((&CellName, &Cell), (&CellName, &Cell))| {
            name == its_name && (cell == its_cell || (names_no_face(name.as_str(), its_cell) && *cell == self.unsaid_face()))
        };
        // (A drawing opened from a file has not the default face that the file states in such a row, `root_face::taken_out_of_the_rows`.)
        let is_a_copy = |row: &Row| {
            let is_silent =
                |(name, cell): &(&CellName, &Cell)| name.as_str() == FACE && **cell == self.unsaid_face() && !row.cells.contains_key(FACE);
            let first = || first.cells.iter().filter(|held| !is_silent(held));
            first().count() == row.cells.len() && first().zip(&row.cells).all(is_alike)
        };
        let looked = takes(self.looks, first.cells.len().saturating_mul(later.len()));
        looked.then(|| later.into_iter().filter(|(_, row)| is_a_copy(row)).collect())
    }

    /// The face of the words that name none.
    fn unsaid_face(&self) -> Cell {
        Cell::constant(Value::from_text(self.unsaid.face))
    }

    /// The names of the cells that the row `ix` of `kind` finds under the shape: its master's, as it is written, and its styles'.
    fn names_under(&self, kind: Kind, ix: u32) -> Result<Vec<CellName>, NotMade> {
        if self.master.is_none() && ix > 0 && !self.styles_past_first {
            return Ok(Vec::new());
        }
        let own = section_of(self.shape, kind).ok().flatten();
        let layers = self.under.section_layers(&self.sheet, &SectionKey::new(kind.section(), None)).unwrap_or_default();
        let mut names = BTreeSet::new();
        for section in layers.into_iter().filter(|section| !own.is_some_and(|own| Arc::ptr_eq(own, section))) {
            let Some(row) = section.row(&RowKey::Ix(ix)) else { continue };
            if row.del {
                break;
            }
            names.extend(row.cells.keys().cloned());
        }
        if takes(self.looks, names.len()) { Ok(names.into_iter().collect()) } else { Err(NotMade::Bound) }
    }
}

/// The section of `kind` of `shape`: `Ok(None)` for none, and an error for one that is deleted, and for a shape that holds two.
pub(super) fn section_of(shape: &Shape, kind: Kind) -> Result<Option<&Arc<Section>>, ()> {
    let mut held = shape.sheet.sections.iter().filter(|section| section.name.as_str() == kind.section() && section.ix.is_none());
    match (held.next(), held.next()) {
        (None, _) => Ok(None),
        (Some(section), None) if !section.del => Ok(Some(section)),
        _ => Err(()),
    }
}

/// The rows of a section by their number, the first of each.
fn by_number(section: Option<&Arc<Section>>) -> BTreeMap<u32, &Arc<Row>> {
    let mut rows = BTreeMap::new();
    for row in section.into_iter().flat_map(|section| section.rows.iter()) {
        if let Some(ix) = row.ix {
            rows.entry(ix).or_insert(row);
        }
    }
    rows
}

/// Whether the cell says nothing of its own: it is told to inherit, or holds neither a formula nor a value.
fn says_nothing(cell: &Cell) -> bool {
    match &cell.formula {
        FormulaSlot::Inherit => !cell.is_automatic_colour(),
        FormulaSlot::Absent => cell.value.is_none(),
        FormulaSlot::Local(_) | FormulaSlot::NoFormula => false,
    }
}

/// Puts a cell in a row that is made here. One past what a row holds is left out.
fn put(row: &mut Row, name: &CellName, cell: Cell) {
    // (A row of the three sections has about twenty cells, and a refusal leaves the row as it was.)
    let _ = row.put_cell(name, cell);
}
