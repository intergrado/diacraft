//! Shapes on pages follow the connection points of a master's own shape when those are numbered again. What a shape holds itself says what it does,
//! so each is looked at before the master's rows change ([`Followers::of`]) and written after ([`Followers::follow`]):
//!
//! * a shape with no rows of its own shows the master's;
//! * rows that override cells of a point of the master move with that point and go with it, and a point the shape added stays behind the master's last;
//! * a shape that took a copy of rows to number them again has points of its own: it takes a copy of the rest too, and none of its points moves.
//!
//! Every formula and `Connect` row of a page that names a point of a shape that moves is written again, and an end glued to a point that went goes on the whole shape.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{CellName, Document, FormulaSlot, MAX_SHAPE_DEPTH, Owner, Row, Section, SectionKey, ShapeList, ShapeRef};

use super::local::{self, ELEMENT};
use super::lost::glue_lost_rows;
use crate::draw::conn_points::numbers::close_own;
use crate::draw::conn_refs::{Fate, RowEntry, RowMap, ScanWork, renumber_connects_for, renumber_shapes_on_page};
use crate::draw::sheet_copy::MAX_COPIED_CELLS;
use crate::draw::{Problem, Reader};
use crate::stencil::document_stencil::MAX_SCANNED_SHAPES;

/// What the shapes on pages that stand for one shape of a master do when its points are numbered again.
pub(crate) struct Followers {
    master: u32,
    shape: u32,
    /// The shapes that hold rows of their own, by page and `ID`. Every other one shows the master's rows.
    stances: HashMap<(u32, u32), Stance>,
}

/// What a shape that holds rows of its own does.
enum Stance {
    /// Its points are its own: none of them moves.
    Keeps,
    /// Its rows move with the master's, and the points it holds behind them, by their numbers, rising, stay behind.
    Follows(Vec<u32>),
}

impl Followers {
    /// Looks at the shapes that stand for the shape `shape` of `master` before its rows change, and has each that took a copy of some of them take a copy of all.
    /// `written` counts the cells and deleted rows that one change writes into such shapes, over all the shapes of the master it looks at, and is held to
    /// [`MAX_COPIED_CELLS`] before any is written.
    pub(crate) fn of(doc: &mut Document, master: u32, shape: u32, written: &mut usize) -> Result<Followers, Problem> {
        let (numbers, cells) = master_points(doc, master, shape);
        let (mut stances, mut copying) = (HashMap::new(), Vec::new());
        for (page, shapes) in standing(doc, master, shape)? {
            for (at, id) in shapes {
                let Some(section) = own_section(doc, &at) else { continue };
                let (stance, copies) = if section.del { (Stance::Keeps, false) } else { stance(section, &numbers, &cells) };
                if matches!(stance, Stance::Keeps) {
                    // At most a deleted row for each point of the master, and where the shape takes a copy, the cells of each.
                    let copied = if copies { numbers.len().saturating_mul(cells.len()) } else { 0 };
                    *written = written.saturating_add(numbers.len()).saturating_add(copied);
                    if *written > MAX_COPIED_CELLS {
                        return Err(Problem::failed(format!(
                            "too many shapes of the master hold connection points of their own: the change would write more than {MAX_COPIED_CELLS} cells into them, and nothing was changed"
                        )));
                    }
                }
                stances.insert((page, id), stance);
                if copies {
                    copying.push(at);
                }
            }
        }
        for at in &copying {
            take_whole_copy(doc, at)?;
        }
        Ok(Followers { master, shape, stances })
    }

    /// Writes the shapes after the master's rows changed: `map` says what became of each and `lost` which went. → the ends put on the whole shape.
    pub(crate) fn follow(&self, doc: &mut Document, map: &RowMap, lost: &[u32], work: &mut ScanWork) -> Result<usize, Problem> {
        let count = u32::try_from(master_points(doc, self.master, self.shape).0.len()).unwrap_or(u32::MAX);
        let moved: BTreeSet<u32> = map
            .rows()
            .iter()
            .filter_map(|entry| match entry.fate {
                Fate::Kept(to) if to != entry.index => Some(to),
                _ => None,
            })
            .collect();
        let lost: HashSet<u32> = lost.iter().copied().collect();
        let mut whole = 0_usize;
        for (page, shapes) in standing(doc, self.master, self.shape)? {
            // The shapes that move alike, by the points they hold behind the master's.
            let mut alike: BTreeMap<&[u32], Vec<(&ShapeRef, u32)>> = BTreeMap::new();
            for (at, id) in &shapes {
                match self.stances.get(&(page, *id)) {
                    Some(Stance::Keeps) => hide(doc, at, &moved)?,
                    Some(Stance::Follows(behind)) => alike.entry(behind).or_default().push((at, *id)),
                    None => alike.entry(&[]).or_default().push((at, *id)),
                }
            }
            for (behind, movers) in alike {
                let own = with_behind(map, behind, count)?;
                let mut targets = HashSet::with_capacity(movers.len());
                for (at, id) in movers {
                    move_own_rows(doc, at, &own)?;
                    whole = whole.saturating_add(glue_lost_rows(doc, page, id, &lost)?);
                    targets.insert(id);
                }
                renumber_shapes_on_page(doc, page, &targets, &own, work)?;
                renumber_connects_for(doc, page, &targets, &own, work)?;
            }
            close_own(doc, page, shapes.iter().map(|(at, _)| at), work)?;
        }
        Ok(whole)
    }
}

/// The shapes on pages that stand for the shape `target` of `master`, with the `ID` of each, by page: an instance of a master of one shape, and each member of an
/// instance that names it.
fn standing(doc: &Document, master: u32, target: u32) -> Result<BTreeMap<u32, Vec<(ShapeRef, u32)>>, Problem> {
    let single = doc.master(master).and_then(|held| {
        let mut live = held.shapes.iter().filter(|shape| !shape.del);
        let only = live.next()?;
        live.next().is_none().then_some(only.id)
    });
    let mut found: BTreeMap<u32, Vec<(ShapeRef, u32)>> = BTreeMap::new();
    let mut read = 0_usize;
    for page in &doc.pages {
        // Each list with the master that the shapes in it take after, and the path to it.
        let mut lists: Vec<(&ShapeList, Option<u32>, Vec<u32>)> = vec![(&page.shapes, None, Vec::new())];
        while let Some((list, above, path)) = lists.pop() {
            for (at, shape) in list.iter().enumerate() {
                read = read.saturating_add(1);
                if read > MAX_SCANNED_SHAPES {
                    return Err(Problem::failed("The drawing has too many shapes to follow the connection points of a master: nothing was changed."));
                }
                if shape.del {
                    continue;
                }
                let mut here = path.clone();
                here.push(u32::try_from(at).map_err(|_| Problem::failed("a page holds more shapes than a path can number"))?);
                let stands = match shape.master {
                    Some(own) => own == master && single == Some(target),
                    None => above == Some(master) && shape.master_shape == Some(target),
                };
                if here.len() <= MAX_SHAPE_DEPTH && !shape.children.is_empty() {
                    lists.push((&shape.children, shape.master.or(above), here.clone()));
                }
                if stands {
                    found.entry(page.id).or_default().push((ShapeRef { owner: Owner::Page(page.id), path: here }, shape.id));
                }
            }
        }
    }
    Ok(found)
}

/// The `Connection` section a shape holds itself, deleted or not.
fn own_section<'a>(doc: &'a Document, at: &ShapeRef) -> Option<&'a Section> {
    doc.shape(at)?.sheet.section(&SectionKey::new(ELEMENT, None)).map(|section| &**section)
}

/// The rows a shape holds itself, where it holds a section that is not deleted.
fn own_rows(doc: &Document, at: &ShapeRef) -> Option<Vec<Arc<Row>>> {
    let section = own_section(doc, at).filter(|section| !section.del)?;
    Some(section.rows.iter().map(Arc::clone).collect())
}

/// The numbers of the points of the master's shape, and the cells their rows hold.
fn master_points(doc: &Document, master: u32, shape: u32) -> (BTreeSet<u32>, BTreeSet<CellName>) {
    let rows = doc.find_shape(Owner::Master(master), shape).and_then(|at| own_rows(doc, &at)).unwrap_or_default();
    let live = rows.iter().filter(|row| !row.del);
    (live.clone().filter_map(|row| row.ix).collect(), live.flat_map(|row| row.cells.keys().cloned()).collect())
}

/// What the rows of `section` say the shape does, and whether it takes a copy of the rows it still reads from the master first. A row is a whole copy when it holds
/// every cell the master's rows hold, none of them inherited.
fn stance(section: &Section, numbers: &BTreeSet<u32>, cells: &BTreeSet<CellName>) -> (Stance, bool) {
    let (mut whole, mut deleted, mut behind) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    for row in &section.rows {
        let Some(ix) = row.ix else { continue };
        if !numbers.contains(&ix) {
            if !row.del {
                behind.insert(ix);
            }
        } else if row.del {
            deleted.insert(ix);
        } else if cells.iter().all(|name| row.cells.get(name).is_some_and(|cell| cell.formula != FormulaSlot::Inherit)) {
            whole.insert(ix);
        }
    }
    // Each point of the master is held whole or deleted: no point of the shape is the master's.
    if !numbers.is_empty() && numbers.iter().all(|ix| whole.contains(ix) || deleted.contains(ix)) {
        (Stance::Keeps, false)
    } else if !whole.is_empty() && !(deleted.is_empty() && behind.is_empty()) {
        (Stance::Keeps, true)
    } else {
        (Stance::Follows(behind.into_iter().collect()), false)
    }
}

/// Writes every point the shape shows as a row of its own, with every cell.
fn take_whole_copy(doc: &mut Document, at: &ShapeRef) -> Result<(), Problem> {
    let (rows, inherited) = {
        let reader = Reader::new(doc);
        (local::current_rows(&reader, at, usize::MAX), local::inherited(&reader, at))
    };
    local::write_own(doc, at, rows, &inherited)
}

/// Has no point of the master show anew in a shape that keeps its own: a deleted row stands at each number in `moved` where the shape holds none.
fn hide(doc: &mut Document, at: &ShapeRef, moved: &BTreeSet<u32>) -> Result<(), Problem> {
    let Some(mut rows) = own_rows(doc, at) else { return Ok(()) };
    let held: HashSet<u32> = rows.iter().filter_map(|row| row.ix).collect();
    let before = rows.len();
    rows.extend(moved.iter().filter(|&ix| !held.contains(ix)).map(|&ix| Arc::new(Row { del: true, ix: Some(ix), ..Row::default() })));
    if rows.len() == before {
        return Ok(());
    }
    local::put_section(doc, at, rows)
}

/// `map`, with the points a shape holds behind the master's `count` points taking the numbers after them in their order.
fn with_behind(map: &RowMap, behind: &[u32], count: u32) -> Result<RowMap, Problem> {
    let listed = |ix: u32| map.rows().binary_search_by_key(&ix, |entry| entry.index).is_ok();
    let mut entries = map.rows().to_vec();
    let own = behind.iter().copied().filter(|&ix| !listed(ix));
    entries.extend(own.zip(count..).map(|(index, to)| RowEntry { index, name: None, fate: Fate::Kept(to) }));
    RowMap::new(entries)
}

/// Moves the rows a shape holds to the numbers `map` gives, and drops those of points that went. A deleted row at a number the map does not name hides nothing and
/// goes too.
fn move_own_rows(doc: &mut Document, at: &ShapeRef, map: &RowMap) -> Result<(), Problem> {
    if map.is_identity() {
        return Ok(());
    }
    let Some(held) = own_rows(doc, at) else { return Ok(()) };
    let mut rows = Vec::with_capacity(held.len());
    for row in &held {
        let Some(ix) = row.ix else {
            rows.push(Arc::clone(row));
            continue;
        };
        let entry = map.rows().binary_search_by_key(&ix, |entry| entry.index).ok().and_then(|at| map.rows().get(at));
        match entry.map(|entry| &entry.fate) {
            Some(Fate::Kept(to)) if *to != ix => {
                let mut moved = (**row).clone();
                moved.ix = Some(*to);
                rows.push(Arc::new(moved));
            }
            Some(Fate::Removed(_)) => {}
            None if row.del => {}
            _ => rows.push(Arc::clone(row)),
        }
    }
    if rows.len() == held.len() && rows.iter().zip(&held).all(|(new, old)| Arc::ptr_eq(new, old)) {
        return Ok(());
    }
    local::put_section(doc, at, rows)
}
