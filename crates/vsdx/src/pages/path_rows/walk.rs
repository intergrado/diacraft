//! Which paths of a drawing get other numbers, and which: the masters' paths first, then the ones of the shapes on the pages, each beside its master's and beside the one the file holds.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use diacraft_doc::{Document, Owner, Resolver, Section, Shape, ShapeRef};

use super::looks::Looks;
use super::renumbered::Renumbered;
use super::row_numbers::RowNumbers;
use super::{Given, PATH, PathAt, path_key};
use crate::pages::filed::Filed;
use crate::pages::follow::each_shape;
use crate::pages::place::Place;

/// What becomes of a path of a master whose rows are not 1, 2, 3.
enum Odd {
    /// It keeps its numbers, and so does every shape of the master.
    Stays,
    Given(Given),
}

/// What a path on a page stands over.
enum Below {
    /// No path of a master: every row is the shape's own.
    Nothing,
    /// A path of a master that has the right numbers.
    InOrder(Rc<RowNumbers>),
    /// A path of a master that gets other numbers.
    Renumbered(PathAt, Rc<RowNumbers>),
    /// Nobody can tell, or the master keeps numbers that are not right.
    Unknown,
}

/// What the walk of a drawing's paths has found.
pub(super) struct Walk<'d> {
    resolver: Resolver<'d>,
    /// The drawing that the file saved into reads as.
    held: Option<Resolver<'d>>,
    /// The paths of masters whose rows are not 1, 2, 3.
    odd: HashMap<PathAt, Odd>,
    /// The paths of masters that are in order and that a path on a page was looked at beside.
    in_order: HashMap<PathAt, Rc<RowNumbers>>,
    /// The paths on pages that get other numbers, each with the path of its master that does too.
    on_pages: HashMap<PathAt, (Given, Option<PathAt>)>,
    /// The paths of masters that keep their numbers because of a shape that stands for one.
    refused: HashSet<PathAt>,
    looks: Looks,
}

impl<'d> Walk<'d> {
    /// The walk of the paths of `doc`, which is saved into the file that reads as `held`, with `most` looks.
    pub(super) fn of(doc: &'d Document, held: Option<&'d Document>, most: usize) -> Walk<'d> {
        let mut walk = Walk {
            resolver: Resolver::new(doc),
            held: held.map(Resolver::new),
            odd: HashMap::new(),
            in_order: HashMap::new(),
            on_pages: HashMap::new(),
            refused: HashSet::new(),
            looks: Looks::of(most),
        };
        // The pages come second: a shape's path is read with its master's.
        walk.masters();
        walk.pages();
        walk
    }

    /// The paths of the masters.
    fn masters(&mut self) {
        for (at, master) in self.resolver.document().masters.iter().enumerate() {
            // Of two masters with one number, a shape stands for the first.
            if !self.resolver.master(master.id).is_some_and(|first| Arc::ptr_eq(first, master)) {
                continue;
            }
            let filed = Filed::of(self.held.as_ref().and_then(|held| held.master(master.id)).map(|old| &old.shapes));
            each_shape(&master.shapes, |path, shape| {
                for (ix, section) in paths_of(shape) {
                    if !self.looks.take(section.rows.len().saturating_add(1)) || is_in_order(section) || !is_read(shape, ix, section) {
                        continue;
                    }
                    let rows = RowNumbers::of(section);
                    if rows.as_ref().is_some_and(RowNumbers::are_right) {
                        continue;
                    }
                    // (A shape inside a master takes no rows of another master, so what a gap says there is not known.)
                    let numbers = rows.filter(|rows| !is_linked(shape) && !self.stands_in_the_file(&filed, shape, ix, rows));
                    let odd = numbers
                        .map_or(Odd::Stays, |numbers| Odd::Given(Given { place: Place::MasterShape(at, path.to_vec()), numbers: Rc::new(numbers) }));
                    self.odd.insert((ShapeRef { owner: Owner::Master(master.id), path: path.to_vec() }, ix), odd);
                }
            });
        }
    }

    /// The paths of the shapes on the pages.
    fn pages(&mut self) {
        for (at, page) in self.resolver.document().pages.iter().enumerate() {
            let filed = Filed::of(self.held.as_ref().and_then(|held| held.page(page.id)).map(|old| &old.shapes));
            each_shape(&page.shapes, |path, shape| {
                for (ix, section) in paths_of(shape) {
                    let follows = is_linked(shape) && !self.odd.is_empty();
                    if !self.looks.take(section.rows.len().saturating_add(1)) || (is_in_order(section) && !follows) || !is_read(shape, ix, section) {
                        continue;
                    }
                    let here = (ShapeRef { owner: Owner::Page(page.id), path: path.to_vec() }, ix);
                    if let Some((numbers, master)) = self.numbers_on_a_page(&here, &filed, shape, section) {
                        let given = Given { place: Place::PageShape(at, path.to_vec()), numbers: Rc::new(numbers) };
                        self.on_pages.insert(here, (given, master));
                    }
                }
            });
        }
    }

    /// The numbers that the rows of `section`, the path `at` of `shape` on a page, are given, with the path of its master that they follow. `None` where it keeps its own.
    fn numbers_on_a_page(&mut self, at: &PathAt, filed: &Filed<'_>, shape: &Shape, section: &Section) -> Option<(RowNumbers, Option<PathAt>)> {
        let own = RowNumbers::of(section);
        let stands = own.as_ref().is_some_and(|own| self.stands_in_the_file(filed, shape, at.1, own));
        let numbers = match self.below(at, shape) {
            Below::Unknown => return None,
            Below::Nothing => own?,
            Below::InOrder(rows) => own?.over(&rows)?,
            // The master's rows get other numbers in this save, so the shape's follow, whatever the file holds.
            Below::Renumbered(master, rows) => {
                let Some(numbers) = own.and_then(|own| own.over(&rows)) else {
                    self.refused.insert(master);
                    return None;
                };
                let moves = section.rows.iter().any(|row| row.ix.and_then(|ix| numbers.after(ix)) != row.ix);
                return moves.then_some((numbers, Some(master)));
            }
        };
        (!stands && !numbers.are_right()).then_some((numbers, None))
    }

    /// The path of a master that the path `at` of `shape` on a page stands over.
    fn below(&mut self, at: &PathAt, shape: &Shape) -> Below {
        if !is_linked(shape) {
            return Below::Nothing;
        }
        let Some(step) = self.resolver.master_step(&at.0).ok().flatten() else { return Below::Unknown };
        let master = (step.shape, at.1);
        match self.odd.get(&master) {
            Some(Odd::Stays) => return Below::Unknown,
            Some(Odd::Given(given)) => return Below::Renumbered(master, Rc::clone(&given.numbers)),
            None => {}
        }
        if let Some(known) = self.in_order.get(&master) {
            return Below::InOrder(Rc::clone(known));
        }
        let held = self.resolver.shape(&master.0).and_then(|shape| shape.sheet.section(&path_key(at.1))).filter(|section| !section.del);
        let Some(section) = held else { return Below::Nothing };
        if !self.looks.take(section.rows.len()) {
            return Below::Unknown;
        }
        let Some(rows) = RowNumbers::of(section).map(Rc::new) else { return Below::Unknown };
        self.in_order.insert(master, Rc::clone(&rows));
        Below::InOrder(rows)
    }

    /// Whether the file saved into holds the path `ix` of `shape` with the same rows.
    fn stands_in_the_file(&self, filed: &Filed<'_>, shape: &Shape, ix: u32, rows: &RowNumbers) -> bool {
        let Some(old) = filed.shape(shape.id).and_then(|old| old.sheet.section(&path_key(ix))).filter(|old| !old.del) else { return false };
        self.looks.take(old.rows.len()) && RowNumbers::of(old).as_ref() == Some(rows)
    }

    /// The paths that get other numbers, without the ones of a master that keeps its own. `None` when there is none, or when the looks ended.
    pub(super) fn settled(self) -> Option<(Renumbered<'d>, Looks)> {
        let Walk { resolver, odd, on_pages, refused, looks, .. } = self;
        let mut paths = HashMap::new();
        for (at, odd) in odd {
            if let Odd::Given(given) = odd
                && !refused.contains(&at)
            {
                paths.insert(at, given);
            }
        }
        for (at, (given, master)) in on_pages {
            if master.is_none_or(|master| !refused.contains(&master)) {
                paths.insert(at, given);
            }
        }
        (looks.are_left() && !paths.is_empty()).then_some((Renumbered { resolver, paths }, looks))
    }
}

/// The paths that `shape` holds itself, each with the number of its section.
fn paths_of(shape: &Shape) -> impl Iterator<Item = (u32, &Section)> {
    let sections = if shape.del { &[][..] } else { &shape.sheet.sections[..] };
    sections.iter().filter(|section| section.name.as_str() == PATH && !section.del).filter_map(|section| Some((section.ix?, &**section)))
}

/// Whether `section` is the one that a read of the path `ix` of `shape` finds: a hostile file repeats a number.
fn is_read(shape: &Shape, ix: u32, section: &Section) -> bool {
    shape.sheet.section(&path_key(ix)).is_some_and(|first| std::ptr::eq(&**first, section))
}

/// Whether the rows of `section` are 1, 2, 3 and on as they stand in it, with none marked as deleted.
fn is_in_order(section: &Section) -> bool {
    section.rows.iter().zip(1_u32..).all(|(row, ix)| row.ix == Some(ix) && !row.del)
}

/// Whether `shape` says that it stands for a shape of a master.
fn is_linked(shape: &Shape) -> bool {
    shape.master.is_some() || shape.master_shape.is_some()
}
