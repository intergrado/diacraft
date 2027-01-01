//! What a style of a shape's own and the shape of its master say of one cell: the cells of the master that a style hides, for a shape that is to keep them, and the cells of a style
//! that a shape reads over its master, for a file that has no place for that order.
//!
//! **What it costs.** Which cells of a master's shape a style can hide is found once for the two, by a look at every cell that the shape holds, and each shape that stands for it costs a look at those
//! cells. A drawing may hold one great master and a great many shapes of it. So the cells are counted against an allowance before they are looked at, and past it nothing is read ([`TooManyCells`]).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use diacraft_formula::may_name_a_sheet;

use super::plan::{Step, StylePlan};
use super::{DefaultSpec, Resolved, Resolver, Source, Walk, Warnings};
use crate::catalogue::{CellClass, Family, cell_info};
use crate::sheet::cell::Cell;
use crate::sheet::sheet_ref::{ShapeRef, SheetRef};
use crate::sheet::{CellAddr, Links, Sheet};

/// The bytes of a formula that is written anew for a shape which count as one cell more.
const FORMULA_BYTES_PER_CELL: u64 = 32;

/// The most cells one command, one save or one open looks at so: 20 for each of 200,000 shapes, the most that a theme is given to at a time.
pub const MAX_MASTER_CELLS: u64 = 4_000_000;

const FAMILIES: [Family; 3] = [Family::Line, Family::Fill, Family::Text];

/// The allowance of a [`MasterCells`] is spent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooManyCells;

/// Reads such cells of the shapes of one drawing, within an allowance.
pub struct MasterCells<'r, 'a> {
    res: &'r Resolver<'a>,
    /// The cells that may still be looked at.
    left: u64,
    /// The cells of a master's shape that a style hides.
    hidden: HashMap<(ShapeRef, Family, u32), Rc<[CellAddr]>>,
    /// The cells that a shape's own style may say.
    said: HashMap<Said, Rc<[CellAddr]>>,
}

/// What the cells that a shape's own style may say depend on, beside the family: the shape of the master, the style of the shape's own link, that of the master's, and the one that the shape is to be on.
type Said = (Option<ShapeRef>, Family, [Option<u32>; 3]);

/// What is found of a cell: where it is, and what the shape reads there.
type Found<'a> = Vec<(CellAddr, Resolved<'a>)>;

impl<'r, 'a> MasterCells<'r, 'a> {
    /// A reader that looks at no more than `most` cells.
    pub fn new(res: &'r Resolver<'a>, most: u64) -> MasterCells<'r, 'a> {
        MasterCells { res, left: most, hidden: HashMap::new(), said: HashMap::new() }
    }

    /// How many cells it may still look at: what the next reader of the same command is given.
    pub fn left(&self) -> u64 {
        self.left
    }

    /// The cells of `family` that the shape at `at` reads from the shape of its master, and that it would read from the style `style` or one that it is based on once it has a link of its own to it, each
    /// with what the shape reads now. None for a shape with no master, and for a style that leaves the family out.
    pub fn hidden_by_style(&mut self, at: &ShapeRef, family: Family, style: u32) -> Result<Found<'a>, TooManyCells> {
        let Some((of, master)) = self.master(at).filter(|_| !self.res.leaves_out(style, family)) else { return Ok(Vec::new()) };
        let hidden = self.hidden_of((of, master), family, style)?;
        self.take(hidden.len() as u64)?;
        let sheet = SheetRef::Shape(at.clone());
        let read = |addr: &CellAddr| {
            let found = self.res.resolve(&sheet, addr)?;
            matches!(found.formula.source, Source::Master(_)).then(|| (addr.clone(), found))
        };
        Ok(hidden.iter().filter_map(read).collect())
    }

    /// The cells of `family` that the shape `of` of a master holds, and that the style `style` or one that it is based on says too: found once for the two.
    fn hidden_of(&mut self, (of, master): (ShapeRef, &'a Sheet), family: Family, style: u32) -> Result<Rc<[CellAddr]>, TooManyCells> {
        let key = (of, family, style);
        if let Some(known) = self.hidden.get(&key) {
            return Ok(Rc::clone(known));
        }
        self.take(cells_held(master))?;
        let hidden: Rc<[CellAddr]> = cells_of(master, family).into_iter().filter(|addr| self.gives(style, family, addr)).collect();
        self.hidden.insert(key, Rc::clone(&hidden));
        Ok(hidden)
    }

    /// The cells of every family that `links` names a style for, which the shape at `at` would lose to it ([`MasterCells::hidden_by_style`]), as cells of the shape's own: a shape that holds them and has
    /// the links reads what it reads now, but for what its master says nothing of.
    pub fn hidden_by(&mut self, at: &ShapeRef, links: Links) -> Result<Vec<(CellAddr, Cell)>, TooManyCells> {
        let mut out = Vec::new();
        for family in FAMILIES {
            let Some(style) = links.get(family) else { continue };
            for (addr, found) in self.hidden_by_style(at, family, style)? {
                self.take_formula(&found)?;
                out.extend(self.res.own_cell_of(&found).map(|cell| (addr, cell)));
            }
        }
        Ok(out)
    }

    /// The cells of `family` that the style of the shape's own link gives the shape at `at` where the shape of its master says something too, as cells of the shape's own. With `instead` also those where a
    /// style says something: one of either link, or the style `instead` or one that it is based on, but for the root. A shape that holds them all reads the same with no link of its own, or with one to
    /// `instead`. None for a shape with no such link.
    pub fn said_by_own_style(&mut self, at: &ShapeRef, family: Family, instead: Option<u32>) -> Result<Vec<(CellAddr, Cell)>, TooManyCells> {
        let (sheet, mut warnings) = (SheetRef::Shape(at.clone()), Warnings::default());
        let Some(local) = self.res.sheet(&sheet).filter(|sheet| sheet.links.get(family).is_some()) else { return Ok(Vec::new()) };
        let plan = self.res.plan(&sheet, local, class_of(family), &mut warnings);
        // (A shape of no master asks its own style where one of a master asks the master's.)
        let Some(own) = plan.own.or(plan.styles.filter(|_| plan.master.is_none())) else { return Ok(Vec::new()) };
        let addresses = self.said_of(plan.master.map(|(step, master)| (step.shape, master)), [Some(own), plan.styles], family, instead)?;
        self.take(addresses.len() as u64)?;
        let is_of_a_style = |found: &Resolved<'_>| matches!(found.formula.source, Source::Style { .. });
        let read = |addr: &CellAddr| {
            let found = self.res.resolve(&sheet, addr).filter(is_of_a_style)?;
            Some((addr.clone(), self.res.own_cell_of(&found)?))
        };
        Ok(addresses.iter().filter_map(read).collect())
    }

    /// The cells of `family` that the shape `of` of a master holds, and with `instead` those of the styles along `links` and of the style `instead` too, each once: found once for them all.
    fn said_of(
        &mut self,
        of: Option<(ShapeRef, &'a Sheet)>,
        links: [Option<StylePlan>; 2],
        family: Family,
        instead: Option<u32>,
    ) -> Result<Rc<[CellAddr]>, TooManyCells> {
        let [own, theirs] = links.map(|along| along.and_then(|along| along.start));
        let key: Said = (of.as_ref().map(|(at, _)| at.clone()), family, [own, theirs, instead]);
        if let Some(known) = self.said.get(&key) {
            return Ok(Rc::clone(known));
        }
        let mut sheets: Vec<&Sheet> = of.into_iter().map(|(_, master)| master).collect();
        if instead.is_some() {
            let other = StylePlan { family, start: instead, check_flags: true };
            let chains = links.into_iter().flatten().chain([other]).flat_map(|along| self.res.style_chain(along));
            sheets.extend(chains.filter(|style| style.id != 0).map(|style| &*style.sheet));
        }
        let mut addresses = Vec::new();
        for sheet in sheets {
            self.take(cells_held(sheet))?;
            addresses.extend(cells_of(sheet, family));
        }
        let mut seen: HashSet<CellAddr> = HashSet::new();
        addresses.retain(|addr| seen.insert(addr.clone()));
        let addresses: Rc<[CellAddr]> = addresses.into();
        self.said.insert(key, Rc::clone(&addresses));
        Ok(addresses)
    }

    /// The shape of a master that the shape at `at` stands for, and its sheet.
    fn master(&self, at: &ShapeRef) -> Option<(ShapeRef, &'a Sheet)> {
        let step = self.res.master_step(at).ok()??;
        self.res.shape(&step.shape).map(|shape| (step.shape, &*shape.sheet))
    }

    /// Takes `cells` of the allowance, and one for the look itself.
    fn take(&mut self, cells: u64) -> Result<(), TooManyCells> {
        self.left = self.left.checked_sub(cells.saturating_add(1)).ok_or(TooManyCells)?;
        Ok(())
    }

    /// Takes what the formula of `found` costs where it is written anew for the shape: one that names a shape of its master.
    fn take_formula(&mut self, found: &Resolved<'_>) -> Result<(), TooManyCells> {
        let text = found.formula.cell.filter(|_| found.rebind.is_some()).and_then(|cell| cell.formula.text());
        text.filter(|text| may_name_a_sheet(text)).map_or(Ok(()), |text| self.take(text.len() as u64 / FORMULA_BYTES_PER_CELL))
    }

    /// Whether the style `style`, or one that it is based on, says the cell at `addr` of `family`: its row or its section deleted is an answer too.
    fn gives(&self, style: u32, family: Family, addr: &CellAddr) -> bool {
        let sheet = SheetRef::Style(style);
        let Some(held) = self.res.sheet(&sheet) else { return false };
        let info = cell_info(addr.section.as_ref().map(|key| key.name.as_str()), addr.cell.as_str());
        let mut walk = Walk::new(DefaultSpec::of(self.res, &sheet, held, addr, &info), info.listed);
        !matches!(self.res.look_along(StylePlan { family, start: Some(style), check_flags: true }, addr, &mut walk), Step::On)
    }
}

/// The class of the cells of `family`.
fn class_of(family: Family) -> CellClass {
    match family {
        Family::Line => CellClass::LineFamily,
        Family::Fill => CellClass::FillFamily,
        Family::Text => CellClass::TextFamily,
    }
}

/// How many cells `sheet` holds, directly and in its rows, and how many rows and sections: each is looked at.
fn cells_held(sheet: &Sheet) -> u64 {
    let rows = sheet.sections.iter().flat_map(|section| section.rows.iter());
    let start = (sheet.cells.len() as u64).saturating_add(sheet.sections.len() as u64);
    rows.fold(start, |held, row| held.saturating_add(row.cells.len() as u64).saturating_add(1))
}

/// The cells of `family` that `sheet` holds, directly and in the rows of its sections, each address once.
fn cells_of(sheet: &Sheet, family: Family) -> Vec<CellAddr> {
    let is_of = |section: Option<&str>, name: &str| cell_info(section, name).class.family() == Some(family);
    let direct = sheet.cells.keys().filter(|name| is_of(None, name.as_str()));
    let mut found: Vec<CellAddr> = direct.map(|name| CellAddr::direct(name.as_str())).collect();
    let mut seen: HashSet<(&str, Option<u32>)> = HashSet::new();
    for section in sheet.sections.iter() {
        let name = section.name.as_str();
        // The first section of a name and `IX` is the one that counts.
        if !seen.insert((name, section.ix)) {
            continue;
        }
        for row in &section.rows {
            let Some(key) = row.key(name) else { continue };
            let cells = row.cells.keys().filter(|cell| is_of(Some(name), cell.as_str()));
            found.extend(cells.map(|cell| CellAddr::in_row(name, section.ix, key.clone(), cell.as_str())));
        }
    }
    found
}
