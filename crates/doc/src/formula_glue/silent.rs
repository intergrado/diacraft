//! The rows of a file's list of connections that glue nothing: a row for an end of a line that no formula places, neither the shape's own nor one it
//! inherits, but for a connector of DiaCraft's (one with the route marker), whose rows are its own word for its glue. No reader of a drawing's rows sees such a row, so no end follows by it. The row stays the file's: it is held where the file had it, as the element it is, with what the
//! list keeps that the model has no field for (the [`CONNECTS_KEY`] entry of the page's or master's VSDX slot), and the VSDX writer writes it back there.
//!
//! An edit can make such a row wrong, and a wrong row is worse than none. [`drop_stale`] takes out the rows of a shape that went or came and of an end that is glued now, and
//! [`drop_naming`] those of shapes that are given other `ID`s.

use std::collections::HashSet;
use std::sync::Arc;

use super::{Glued, refs_in};
use crate::parts::document::Document;
use crate::parts::package::{Ext, Kept};
use crate::parts::part::{Connect, Connects};
use crate::parts::shape::ShapeList;
use crate::sheet::cell::FormulaSlot;
use crate::sheet::raw::{Passthrough, Placed, RawNode};
use crate::sheet::resolve::Resolver;
use crate::sheet::sheet_ref::{Owner, ShapeRef, SheetRef};
use crate::sheet::{CellAddr, RowKey};

/// The key of the VSDX slot under which what a list of connections keeps is held.
pub const CONNECTS_KEY: &str = "Connects";

/// Which list of connections: that of the page, or of the master, at this place among them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListAt {
    Page(usize),
    Master(usize),
}

/// What the pages, or the masters, that lose a row keep from now on, by their places.
type Stale = Vec<(usize, Passthrough)>;

/// The rows of `doc`'s lists that glue nothing, as their places in their lists, in order, for each list that has some.
pub fn silent_rows(doc: &Document) -> Vec<(ListAt, Vec<usize>)> {
    let res = Resolver::new(doc);
    let pages = doc.pages.iter().enumerate().map(|(at, page)| (ListAt::Page(at), Owner::Page(page.id), &page.shapes, &page.connects));
    let masters = doc.masters.iter().enumerate().map(|(at, master)| (ListAt::Master(at), Owner::Master(master.id), &master.shapes, &master.connects));
    pages
        .chain(masters)
        .map(|(at, owner, shapes, connects)| (at, places(&res, owner, shapes, connects)))
        .filter(|(_, places)| !places.is_empty())
        .collect()
}

/// The places in `connects` of the rows that glue nothing. A row of a shape that is not in `shapes` is left as it is.
fn places(res: &Resolver<'_>, owner: Owner, shapes: &ShapeList, connects: &Connects) -> Vec<usize> {
    if connects.iter().all(|row| end_of(row).is_none()) {
        return Vec::new();
    }
    let refs = refs_in(owner, shapes);
    let silent = |row: &Connect| {
        !row.derived
            && end_of(row)
                .zip(refs.get(&row.from_sheet))
                .is_some_and(|(end, at)| is_line(res, at, end) && !has_formula(res, at, end) && !is_routed(res, at))
    };
    connects.iter().enumerate().filter(|(_, row)| silent(row)).map(|(place, _)| place).collect()
}

/// The end of a line that `row` is for; `None` for the row of a pin, an angle, a handle or a guide's alignment.
fn end_of(row: &Connect) -> Option<Glued> {
    Glued::of_record(row).filter(|glued| matches!(glued, Glued::Begin | Glued::End))
}

/// Whether the shape at `at` has the end `end`: it holds or inherits the cell of its x, so it is a one-dimensional shape.
fn is_line(res: &Resolver<'_>, at: &ShapeRef, end: Glued) -> bool {
    res.resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct(end.cell_name())).is_some_and(|found| found.value.cell.is_some())
}

/// Whether a cell of the end `end` of the shape at `at` has a formula, its own or one it inherits from a master or a style.
fn has_formula(res: &Resolver<'_>, at: &ShapeRef, end: Glued) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    let names = if end == Glued::Begin { ["BeginX", "BeginY"] } else { ["EndX", "EndY"] };
    names.iter().any(|name| {
        let found = res.resolve(&sheet, &CellAddr::direct(name));
        found.is_some_and(|found| found.formula.cell.is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_))))
    })
}

/// Whether the shape at `at` is a connector of DiaCraft's: it has the route marker, a `User` row `DiaCraftRoute`, its own or inherited.
fn is_routed(res: &Resolver<'_>, at: &ShapeRef) -> bool {
    let marker = CellAddr::in_row("User", None, RowKey::name("DiaCraftRoute"), "Value");
    res.resolve(&SheetRef::Shape(at.clone()), &marker).is_some_and(|found| found.formula.cell.is_some() || found.value.cell.is_some())
}

/// Takes out of `doc` the rows kept apart that are wrong after the edit which made it of `before`: a row that names a shape which went, or a number that a shape newly has (the row
/// meant no such shape), and a row of an end that is glued now. A row that the file had for a number with no shape stays.
pub fn drop_stale(doc: &mut Document, before: &Document) {
    let (pages, masters) = stale(doc, before);
    for (at, left) in pages {
        if let Some(page) = doc.pages.get_mut(at) {
            put(&mut Arc::make_mut(page).ext, left);
        }
    }
    for (at, left) in masters {
        if let Some(master) = doc.masters.get_mut(at) {
            put(&mut Arc::make_mut(master).ext, left);
        }
    }
}

/// What the pages and the masters that lose a row keep from now on, by their places. Only a page or master that the edit wrote to is read.
fn stale(doc: &Document, before: &Document) -> (Stale, Stale) {
    let res = Resolver::new(doc);
    let (mut pages, mut masters) = (Vec::new(), Vec::new());
    for (at, page) in doc.pages.iter().enumerate() {
        let Some(kept) = kept_of(&page.ext) else { continue };
        let Some(old) = before.page(page.id).filter(|old| !std::ptr::eq(*old, &**page)) else { continue };
        if let Some(left) = left(&res, Owner::Page(page.id), (&old.shapes, &page.shapes), &page.connects, &kept.kept) {
            pages.push((at, left));
        }
    }
    for (at, master) in doc.masters.iter().enumerate() {
        let Some(kept) = kept_of(&master.ext) else { continue };
        let Some(old) = before.master(master.id).filter(|old| !Arc::ptr_eq(old, master)) else { continue };
        if let Some(left) = left(&res, Owner::Master(master.id), (&old.shapes, &master.shapes), &master.connects, &kept.kept) {
            masters.push((at, left));
        }
    }
    (pages, masters)
}

/// `kept` without the rows that are wrong now (see [`drop_stale`]); `None` when none is.
fn left(res: &Resolver<'_>, owner: Owner, shapes: (&ShapeList, &ShapeList), connects: &Connects, kept: &Passthrough) -> Option<Passthrough> {
    let numbers = |list: &ShapeList| -> HashSet<u32> { list.walk().filter(|(shape, _)| !shape.del).map(|(shape, _)| shape.id).collect() };
    let (had, have) = (numbers(shapes.0), numbers(shapes.1));
    let glued: HashSet<(u32, Glued)> = connects.iter().filter(|row| !row.derived).filter_map(|row| Some((row.from_sheet, end_of(row)?))).collect();
    let refs = refs_in(owner, shapes.1);
    let stays = |placed: &&Placed| {
        row_of(&placed.node).and_then(|row| Some((end_of(&row)?, row))).is_none_or(|(end, row)| {
            [row.from_sheet, row.to_sheet].iter().all(|id| had.contains(id) == have.contains(id))
                && !glued.contains(&(row.from_sheet, end))
                && refs.get(&row.from_sheet).is_none_or(|at| !has_formula(res, at, end))
        })
    };
    let left: Vec<Placed> = kept.iter().filter(stays).cloned().collect();
    (left.len() != kept.iter().count()).then(|| Passthrough::from_nodes(left))
}

/// Takes out of the rows kept apart in `ext` those that name a shape which `renumbered` says yes to: its number now names another shape, or none.
pub fn drop_naming<T: Default + Clone + PartialEq>(ext: &mut Ext<T>, renumbered: &dyn Fn(u32) -> bool) {
    let Some(kept) = kept_of(ext) else { return };
    let stays = |placed: &&Placed| row_of(&placed.node).is_none_or(|row| !renumbered(row.from_sheet) && !renumbered(row.to_sheet));
    let left: Vec<Placed> = kept.kept.iter().filter(stays).cloned().collect();
    if left.len() != kept.kept.iter().count() {
        put(ext, Passthrough::from_nodes(left));
    }
}

/// What the kept element `node` says of a row: its two shapes and which end it is for. `None` for anything else.
fn row_of(node: &RawNode) -> Option<Connect> {
    let RawNode::Element(el) = node else { return None };
    if &*el.name != "Connect" {
        return None;
    }
    let number = |name: &str| el.attrs.get(name).and_then(|text| text.parse::<u32>().ok());
    Some(Connect {
        from_sheet: number("FromSheet")?,
        to_sheet: number("ToSheet")?,
        from_cell: el.attrs.get("FromCell").map(Arc::from),
        from_part: number("FromPart"),
        ..Connect::default()
    })
}

fn kept_of<T: Default + Clone + PartialEq>(ext: &Ext<T>) -> Option<&Kept> {
    ext.get()?.vsdx.0.iter().find(|(key, _)| &**key == CONNECTS_KEY).map(|(_, kept)| kept)
}

/// Makes `left` the nodes that the list of `ext` keeps, and takes the entry away when nothing is kept.
fn put<T: Default + Clone + PartialEq>(ext: &mut Ext<T>, left: Passthrough) {
    let rest = &mut ext.make_mut().vsdx.0;
    if let Some(at) = rest.iter().position(|(key, _)| &**key == CONNECTS_KEY) {
        let empty = rest.get_mut(at).is_some_and(|(_, kept)| {
            kept.kept = left;
            kept.raw.is_empty() && kept.kept.iter().next().is_none()
        });
        if empty {
            rest.remove(at);
        }
    }
    ext.tidy();
}
