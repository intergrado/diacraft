//! The renames of one edit: what read the renamed shapes by name is made to read them by `ID`, with one walk of the drawing for the formulas that name shapes, one for the links
//! and one pass for the names read.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, FormulaSlot, ShapeRef, SheetRef};

use super::level_names::LevelNames;
use super::name_readers::{Name, NameReaders};
use super::named_links::NamedLinks;
use super::{Renaming, counts, holder_of, page_of};
use crate::draw::change_ids::{self, ListedSheets, Move};
use crate::draw::remap::cells;
use crate::draw::{Problem, settle_cells_on_pages};

/// The renames of one edit, a Replace All's or the one of `shape.rename`. [`Renames::plan`] looks at the drawing before a name is written, [`Renames::apply`] follows one rename once
/// its name is written, and [`Renames::finish`] does what the renames share.
#[derive(Default)]
pub(crate) struct Renames {
    /// The links of the drawing, found at the first plan.
    links: Option<NamedLinks>,
    /// The cells that read a name, found once, when the first rename is applied. A rename writes no formula that reads a name, so those of the later ones are among these.
    reading: Option<Reading>,
    /// The names of the shapes of each level asked about, corrected after each rename.
    levels: LevelNames,
    /// The sheets whose formulas name shapes, found at the first plan, and what following them shares.
    readers: Option<(NameReaders, ListedSheets)>,
}

/// The cells of each page, in the order of the pages, whose formulas read a name.
type Reading = Vec<(u32, Vec<(SheetRef, CellAddr)>)>;

impl Renames {
    /// Looks at `doc` as it is before the shape at `at` of page `page` is named `name`.
    pub(crate) fn plan(&mut self, doc: &Document, page: u32, at: &ShapeRef, name: &str) -> Result<Renaming, Problem> {
        let shape = doc.shape(at).ok_or_else(|| Problem::failed("the shape went away"))?;
        let old = shape.name_u.clone().or_else(|| shape.name.clone());
        let stem = change_ids::stem_of(doc, shape);
        let moved = Move { at: at.clone(), was: shape.id, now: shape.id, name: old, stem };
        let asked: Vec<&str> = [shape.name_u.as_deref(), shape.name.as_deref(), Some(name)].into_iter().flatten().collect();
        let mut links = match self.links.take() {
            Some(links) => links,
            None => NamedLinks::of(doc)?,
        };
        links.ask(doc, page, &asked);
        self.links = Some(links);
        if self.readers.is_none() {
            self.readers = Some((NameReaders::of(doc)?, ListedSheets::of(doc)));
        }
        Ok(Renaming { page, moved, captured: self.levels.captured(doc, at, name) })
    }

    /// Whether another shape of the level of `at` holds `name`, or one of these renames has given it.
    pub(crate) fn is_taken(&mut self, doc: &Document, at: &ShapeRef, name: &str) -> bool {
        self.levels.is_taken(doc, at, name)
    }

    /// Notes that `name` is given to the shape at `at`.
    pub(crate) fn give(&mut self, doc: &Document, at: &ShapeRef, name: &str) {
        self.levels.give(doc, at, name);
    }

    /// Makes the formulas that read the shape of `renaming` by name read it by `ID`, in `doc`, whose shape holds the new name. The links and the names read wait for [`Renames::finish`].
    pub(crate) fn apply(&mut self, doc: &mut Document, renaming: Renaming) -> Result<(), Problem> {
        let Renaming { page, moved, captured } = renaming;
        self.levels.renamed(doc, &moved.at);
        let standing = self.levels.standing(doc, &moved);
        let (readers, listed) = self.readers.as_ref().ok_or_else(|| Problem::failed("a rename is applied that was not planned"))?;
        let parent = moved.at.path.split_last().map(|(_, parent)| parent).unwrap_or_default();
        let sheets = readers.of_names(page, parent, &names_read_by(&moved, captured.as_ref()));
        change_ids::follow_by_id(doc, page, &moved, standing, captured, listed, &sheets)?;
        if self.reading.is_none() {
            self.reading = Some(reading_names(doc)?);
        }
        Ok(())
    }

    /// Makes the links that read a renamed shape by name read it by `ID`, and works out again the cells whose formulas read a name, with what reads them. `before` is the drawing
    /// before the first rename.
    pub(crate) fn finish(self, doc: &mut Document, before: &Document) -> Result<(), Problem> {
        let Some(mut reading) = self.reading else { return Ok(()) };
        if let Some(links) = &self.links {
            add(&mut reading, links.rewrite(doc)?);
        }
        reading.retain(|(_, found)| !found.is_empty());
        if reading.is_empty() { Ok(()) } else { settle_cells_on_pages(doc, before, reading) }
    }
}

/// The names by which a formula may have read the shape of `moved`, or reads the shape that the new name takes `captured` from.
fn names_read_by(moved: &Move, captured: Option<&(Arc<str>, u32)>) -> Vec<Name> {
    let mut names = Vec::new();
    if let Some(old) = &moved.name {
        names.push(Name::Whole(Arc::clone(old)));
        names.push(Name::Numbered(Arc::clone(old), moved.was));
    }
    if let Some(stem) = &moved.stem {
        names.push(Name::Numbered(Arc::clone(stem), moved.was));
    }
    if let Some((taken, _)) = captured {
        names.push(Name::Whole(Arc::clone(taken)));
    }
    names
}

/// The cells of the drawing whose formulas read a name (`NAME()`, `MASTERNAME()`), by page.
fn reading_names(doc: &Document) -> Result<Reading, Problem> {
    let mut pages = Vec::new();
    let owners: Vec<u32> = doc.pages.iter().map(|p| p.id).collect();
    for on in owners {
        let mut found: Vec<(SheetRef, CellAddr)> = Vec::new();
        change_ids::walk(doc, on, |path, sheet| {
            counts::name_read();
            let holder = holder_of(on, path);
            for (addr, cell) in cells(sheet) {
                if let FormulaSlot::Local(formula) = &cell.formula
                    && change_ids::holds(&formula.source, b"name(")
                {
                    found.push((holder.clone(), addr));
                }
            }
            None
        })?;
        pages.push((on, found));
    }
    Ok(pages)
}

/// Adds the links written as formulas (which read their page's name) to the cells of their pages that read a name.
fn add(reading: &mut Reading, written: Vec<(SheetRef, CellAddr)>) {
    if written.is_empty() {
        return;
    }
    let mut held: HashSet<(SheetRef, CellAddr)> = reading.iter().flat_map(|(_, found)| found.iter().cloned()).collect();
    for (sheet, addr) in written {
        let on = page_of(&sheet);
        if let Some((_, found)) = reading.iter_mut().find(|(page, _)| Some(*page) == on)
            && held.insert((sheet.clone(), addr.clone()))
        {
            found.push((sheet, addr));
        }
    }
}
