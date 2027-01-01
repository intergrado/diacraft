//! Which places a carry of the page leaves to their formulas.
//!
//! A shape whose place a formula takes from another shape (a joined part, a shape that a person tied to another) goes where that shape goes, and a number in its place would cut it loose.
//! No reading of the formula says whether it goes all the way, so **the carry is tried on a copy of the drawing** with every such formula kept: a cell that comes out where the carry puts its
//! shape keeps its formula, and any other gets its number, as a drag gives it. A place that a formula takes from the size of the page (the frame of a title block stands on the middle of the
//! page) is the page's, whatever the carry puts elsewhere: it keeps its formula, and so does what follows it.
//!
//! A page with no such formula makes no copy and works nothing out twice.

use std::collections::HashSet;

use diacraft_calc::{Budget, Changes};
use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, SheetRef};
use diacraft_formula::{CellRef, Qualifier};

use crate::calc_index::commit_changed;
use crate::draw::arrange::SAME_PLACE;
use crate::draw::lift::{Kept, Lift, lift_keeping, parent_coordinate_point};
use crate::draw::pin_glue::PinGlue;
use crate::draw::read::Reader;
use crate::draw::remap::cells;
use crate::draw::route::P;
use crate::draw::{Problem, sheet_refs};
use crate::snap::hold::any_ref;

/// How often the carry is tried, each time with fewer formulas kept. The last try but one makes all that missed numbers, and a drawing whose formulas still miss then keeps none.
const MAX_TRIES: usize = 4;

/// A cell that comes out within this many drawing units of where the carry puts it has followed: a file may hold a value with fewer digits than its formula gives.
const FOLLOWED: f64 = 1.0e-3;

/// The cell of a place that a formula with a reference in it gives.
struct Follower {
    id: u32,
    sheet: SheetRef,
    name: &'static str,
    /// The number that the carry puts there.
    to: f64,
    /// The formula reads the size of the page.
    by_page: bool,
    /// The shapes that the formulas of the shape name.
    names: HashSet<u32>,
}

/// The shapes a carry lifts, and the ends among them that are glued.
#[derive(Clone, Copy)]
pub(super) struct Carried<'a> {
    pub items: &'a [Lift],
    pub glued: &'a HashSet<(u32, bool)>,
}

impl Follower {
    fn key(&self) -> (u32, &'static str) {
        (self.id, self.name)
    }
}

/// The cells of the shapes `carried` whose formulas a carry by `by` keeps. `written` holds the cells of the page that were written before the shapes are lifted.
pub(super) fn kept_by_formula(doc: &Document, page: u32, carried: Carried<'_>, by: P, written: &[(SheetRef, CellAddr)]) -> Result<Kept, Problem> {
    let mut followers = read(&Reader::new(doc), carried, by);
    for left in (0..MAX_TRIES).rev() {
        let kept: Kept = followers.iter().map(Follower::key).collect();
        if kept.is_empty() {
            return Ok(kept);
        }
        let loose = loose(&followers, &missed(doc, page, carried, &kept, &followers, written)?, left <= 1);
        if loose.is_empty() {
            return Ok(kept);
        }
        followers.retain(|follower| !loose.contains(&follower.key()));
    }
    Ok(Kept::new())
}

/// The cells of the places of the shapes `carried` that have a formula which reads a cell, along the axes the carry goes. Left out are the cells that a lift leaves to their formulas itself:
/// a glued end, and a pin that stands on a point of another shape.
fn read(reader: &Reader<'_>, carried: Carried<'_>, by: P) -> Vec<Follower> {
    let mut found = Vec::new();
    for item in carried.items {
        let sheet = SheetRef::Shape(item.at.clone());
        let shape = reader.doc().shape(&item.at);
        let places: &[(&'static str, f64)] = if reader.is_one_d(&sheet) {
            &[("BeginX", by.0), ("BeginY", by.1), ("EndX", by.0), ("EndY", by.1)]
        } else if shape.is_some_and(|shape| PinGlue::of(shape).is_some()) {
            &[]
        } else {
            &[("PinX", by.0), ("PinY", by.1)]
        };
        let mut names: Option<HashSet<u32>> = None;
        for &(name, along) in places {
            if along.abs() <= SAME_PLACE || carried.glued.contains(&(item.id, name.starts_with("End"))) {
                continue;
            }
            let Some(cell) = reader.resolver().resolve(&sheet, &CellAddr::direct(name)).and_then(|found| found.formula.cell) else { continue };
            if !any_ref(Some(cell), |_| true) || parent_coordinate_point(&cell.formula, name).is_some() {
                continue;
            }
            let names = names
                .get_or_insert_with(|| shape.map(|shape| named(cells(&shape.sheet).into_iter().map(|(_, cell)| cell))).unwrap_or_default())
                .clone();
            found.push(Follower {
                id: item.id,
                sheet: sheet.clone(),
                name,
                to: reader.number(&sheet, name) + along,
                by_page: reads_page_size(cell),
                names,
            });
        }
    }
    found
}

/// The shapes that the formulas of `cells` name.
fn named<'a>(cells: impl Iterator<Item = &'a Cell>) -> HashSet<u32> {
    let formulas = cells.filter_map(|cell| if let FormulaSlot::Local(formula) = &cell.formula { Some(&formula.source) } else { None });
    formulas.flat_map(|source| sheet_refs(source)).map(|(_, _, id)| id).collect()
}

/// Whether the formula of the cell reads the width or the height of the page its shape is on.
fn reads_page_size(cell: &Cell) -> bool {
    any_ref(Some(cell), |CellRef { qualifiers, path }| {
        let ([Qualifier::Path(page)], [size]) = (qualifiers.as_slice(), path.as_slice()) else { return false };
        let is_page = matches!(page.as_slice(), [page] if page.index.is_none() && page.name.eq_ignore_ascii_case("ThePage"));
        is_page && ["PageWidth", "PageHeight"].iter().any(|name| size.name.eq_ignore_ascii_case(name))
    })
}

/// Tries the carry with the formulas of `kept`. → the places in `followers` of those that do not come out where the carry puts them.
fn missed(
    doc: &Document,
    page: u32,
    carried: Carried<'_>,
    kept: &Kept,
    followers: &[Follower],
    written: &[(SheetRef, CellAddr)],
) -> Result<Vec<usize>, Problem> {
    let mut trial = doc.clone();
    let names = lift_keeping(&mut trial, carried.items, carried.glued, kept)?;
    let lifted = carried.items.iter().zip(&names).flat_map(|(item, names)| {
        let sheet = SheetRef::Shape(item.at.clone());
        names.iter().map(move |name| (sheet.clone(), CellAddr::direct(name)))
    });
    let changes = Changes { cells: written.iter().cloned().chain(lifted).collect(), ..Changes::default() };
    let report = commit_changed(&mut trial, &Budget::default(), crate::measure::eval_options(), page, &changes);
    if report.budget_exhausted || report.memory_exhausted {
        return Err(Problem::past_steps());
    }
    let reader = Reader::new(&trial);
    let far = |follower: &Follower| (reader.number(&follower.sheet, follower.name) - follower.to).abs();
    // A number that is none has not followed either.
    Ok(followers
        .iter()
        .enumerate()
        .filter(|(_, follower)| far(follower).partial_cmp(&FOLLOWED).is_none_or(std::cmp::Ordering::is_gt))
        .map(|(at, _)| at)
        .collect())
}

/// The cells of `missed` that get a number: none for the page's places and for what names a shape that is at one. Unless `all` are asked for, only those that name no other that missed,
/// for the rest may follow once these are where they belong.
fn loose(followers: &[Follower], missed: &[usize], all: bool) -> Kept {
    let (mut held, mut rest): (Vec<&Follower>, Vec<&Follower>) =
        missed.iter().filter_map(|at| followers.get(*at)).partition(|follower| follower.by_page);
    let mut ids: HashSet<u32> = held.iter().map(|follower| follower.id).collect();
    while !held.is_empty() {
        (held, rest) = rest.into_iter().partition(|follower| !follower.names.is_disjoint(&ids));
        ids.extend(held.iter().map(|follower| follower.id));
    }
    let missing: HashSet<u32> = rest.iter().map(|follower| follower.id).collect();
    let waits = |follower: &Follower| follower.names.iter().any(|id| *id != follower.id && missing.contains(id));
    let first: Kept = rest.iter().filter(|follower| !waits(follower)).map(|follower| follower.key()).collect();
    if all || first.is_empty() { rest.iter().map(|follower| follower.key()).collect() } else { first }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/page/page_fit/followers/tests.rs"]
mod tests;
