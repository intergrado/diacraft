//! What an Update does: the shapes of the window go into the master (made plain first, as the shapes of a copy are), the instances follow the master, the connectors glued to its points follow
//! the points, and the pages that use the master are worked out again. It is worked out before it is written ([`plan`] reads, [`apply`] writes), so that a refusal changes nothing.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_calc::Budget;
use diacraft_doc::{CellAddr, Connects, Document, MAX_SHAPE_DEPTH, Owner, Section, SectionKey, ShapeList, ShapeRef, Sheet};

use super::UpdateCaps;
use super::gone::{Gone, holds_own, key_of};
use super::open::WINDOW_PAGE;
use super::points::{self, PointChange};
use super::refresh::{self, Plan};
use super::taken::Taken;
use crate::calc_index::SharedSteps;
use crate::draw::conn_points::{follow_rows, shapes_with_glued_points};
use crate::draw::conn_refs::ScanWork;
use crate::draw::{Problem, below, drop_markers, drop_scale, settle, shape_mut, unlink_master};
use crate::stencil::bring_shapes;
use crate::stencil::document_stencil::MAX_SCANNED_SHAPES;

/// The words of an Update of a master that is no longer in the document.
const GONE: &str = "The master is no longer in the drawing: close the window without updating.";

/// The words of an Update of a window with no shape in it.
const NO_SHAPE: &str = "A master needs at least one shape: draw one in the window, or close the window without updating.";

/// The most cells of the master that hold another literal than they did, and rows and sections it no longer has, which one Update follows on the instances.
const MOST_LITERALS: usize = 200_000;

/// The most saved values one Update looks at on instances: the cells that changed, for each instance.
const MOST_REFRESHES: usize = 4_000_000;

/// What an Update is going to do, worked out and not yet written.
pub(crate) struct Update {
    master: u32,
    /// The window's document with every master it holds made plain: where the styles, colours and faces of the shapes are brought from.
    window: Document,
    sheet: Arc<Sheet>,
    shapes: ShapeList,
    connects: Connects,
    /// Whether the window holds other styles, colours or faces than the drawing.
    brings: bool,
    instances: Plan,
    points: Vec<PointChange>,
    /// What changed in the cells of the shapes of the master, which the instances' saved values follow.
    changed: Changed,
    /// The shapes whose connection points could not be followed (a row with no `IX`).
    unreadable: Vec<u32>,
}

/// For each shape of the master, the cells that hold a literal where they held a formula or another literal, and the rows and sections it no longer has.
#[derive(Default)]
struct Changed {
    literals: HashMap<u32, Vec<CellAddr>>,
    gone: HashMap<u32, Gone>,
}

/// What an Update did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Done {
    /// Whether the document is not as it was.
    pub changed: bool,
    /// The instances of the master.
    pub instances: usize,
    /// The instances whose members or kind changed.
    pub updated: usize,
    pub added: usize,
    pub removed: usize,
    /// The ends of connectors put on the whole shape because their point is gone.
    pub reglued: usize,
    /// The ends of connectors that came off a member the Update took away and are plain points where they were.
    pub unglued: usize,
    /// The shapes of the master whose connection points could not be followed.
    pub unreadable: Vec<u32>,
    /// For each page that got new members, the highest `ID` given on it.
    pub highest: Vec<(u32, u32)>,
}

/// The window's document with every shape that came from a master made a plain shape: a master dropped in the window is the window's own and is not carried into the drawing, so a shape
/// that stands for it is given what it gave, deepest first. The deleted-member markers go: a group that stands for no shape of a master is given no part of one, so
/// a marker in it would keep nothing out.
pub(crate) fn plain_window(window: &Document) -> Result<Document, Problem> {
    let mut doc = window.clone();
    let owner = Owner::Page(WINDOW_PAGE);
    let tops = doc.page(WINDOW_PAGE).map_or(0, |page| page.shapes.len());
    let mut linked: Vec<ShapeRef> = Vec::new();
    let mut markers: Vec<Vec<u32>> = Vec::new();
    for k in 0..tops {
        let top = ShapeRef::top(owner, u32::try_from(k).map_err(|_| Problem::failed(NO_SHAPE))?);
        for at in std::iter::once(top.clone()).chain(below(&doc, &top)) {
            let Some(shape) = doc.shape(&at) else { continue };
            if shape.del {
                markers.push(at.path);
            } else if shape.master.is_some() || shape.master_shape.is_some() {
                linked.push(at);
            }
        }
    }
    let mut written = Vec::new();
    for at in linked.iter().rev() {
        written.extend(unlink_master(&mut doc, WINDOW_PAGE, at)?);
    }
    drop_scale::recalculate(&mut doc, WINDOW_PAGE, written)?;
    // Last: the places of the other shapes hold until a marker leaves its list.
    drop_markers(&mut doc, WINDOW_PAGE, markers);
    Ok(doc)
}

/// The cells of `now` that hold a literal where `was` held a formula or another literal (`diacraft_calc::holds_new_literal`, the rule a write to a stored master follows too): those directly
/// under the shape and those of its sections and rows.
fn changed_literals(was: &Sheet, now: &Sheet) -> Vec<CellAddr> {
    let direct = now.cells.iter().filter(|&(name, cell)| diacraft_calc::holds_new_literal(was.cell(name.as_str()), cell));
    direct.map(|(name, _)| CellAddr::direct(name.as_str())).chain(section_literals(was, now)).collect()
}

/// [`changed_literals`] for the cells in sections.
fn section_literals(was: &Sheet, now: &Sheet) -> Vec<CellAddr> {
    let mut before: HashMap<SectionKey, &Section> = HashMap::new();
    for section in was.sections.iter().filter(|section| !section.del) {
        before.entry(key_of(section)).or_insert(section);
    }
    let mut out = Vec::new();
    for section in now.sections.iter().filter(|section| !section.del) {
        let key = key_of(section);
        let old = before.get(&key).copied();
        if old.is_some_and(|old| std::ptr::eq(old, &**section)) {
            continue;
        }
        for (name, cell) in section.cells.iter() {
            if diacraft_calc::holds_new_literal(old.and_then(|old| old.cells.get(name)), cell) {
                out.push(CellAddr { section: Some(key.clone()), row: None, cell: name.clone() });
            }
        }
        for row in section.rows.iter().filter(|row| !row.del) {
            let Some(row_key) = row.key(section.name.as_str()) else { continue };
            let held = old.and_then(|old| old.row(&row_key)).filter(|row| !row.del);
            for (name, cell) in row.cells.iter() {
                if diacraft_calc::holds_new_literal(held.and_then(|row| row.cells.get(name)), cell) {
                    out.push(CellAddr { section: Some(key.clone()), row: Some(row_key.clone()), cell: name.clone() });
                }
            }
        }
    }
    out
}

/// For each shape of `new` that `old` held with other cells, what changed: what an instance that kept the result of the old cell is given, and what it no longer has.
fn changes_of(old: &ShapeList, new: &ShapeList) -> Result<Changed, Problem> {
    let was = points::shapes_by_id(old)?;
    let mut out = Changed::default();
    let (mut read, mut cells) = (0_usize, 0_usize);
    let mut stack: Vec<(&ShapeList, usize)> = vec![(new, 0)];
    while let Some(frame) = stack.last_mut() {
        let (list, at) = *frame;
        let Some(shape) = list.get(at) else {
            stack.pop();
            continue;
        };
        frame.1 = at.saturating_add(1);
        read = read.saturating_add(1);
        if read > MAX_SCANNED_SHAPES || cells > MOST_LITERALS {
            return Err(Problem::failed("The master is too large to work out the instances' values: nothing was changed."));
        }
        let before = was.get(&shape.id).filter(|before| !shape.del && !Arc::ptr_eq(&before.sheet, &shape.sheet));
        if let Some(before) = before {
            let literals = changed_literals(&before.sheet, &shape.sheet);
            let gone = Gone::between(&before.sheet, &shape.sheet);
            cells = cells.saturating_add(literals.len()).saturating_add(gone.len());
            if !literals.is_empty() {
                out.literals.entry(shape.id).or_default().extend(literals);
            }
            if !gone.is_empty() {
                out.gone.insert(shape.id, gone);
            }
        }
        if stack.len() < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
            stack.push((&shape.children, 0));
        }
    }
    Ok(out)
}

/// Works out what an Update of the master `master` of `doc` by `window` does, and refuses it, in words, when it is more than `caps` allow. `ids` says, for a page, the highest `ID` the page has
/// had and how many shapes it holds. Nothing is written.
pub(crate) fn plan(doc: &Document, window: &Document, master: u32, caps: &UpdateCaps, ids: &dyn Fn(u32) -> (u32, usize)) -> Result<Update, Problem> {
    let _shared = SharedSteps::enter(Budget::DEFAULT_STEPS);
    let old = doc.master(master).ok_or_else(|| Problem::failed(GONE))?;
    let plain = plain_window(window)?;
    let page = plain.page(WINDOW_PAGE).ok_or_else(|| Problem::failed(NO_SHAPE))?;
    if page.shapes.iter().all(|shape| shape.del) {
        return Err(Problem::failed(NO_SHAPE));
    }
    let (sheet, shapes, connects) = (Arc::clone(&page.sheet), page.shapes.clone(), page.connects.clone());
    let found = refresh::find(doc, old, caps)?;
    let changed = if found.is_empty() { Changed::default() } else { changes_of(&old.shapes, &shapes)? };
    let followed = changed.literals.values().map(Vec::len).chain(changed.gone.values().map(Gone::len)).sum::<usize>();
    if found.len().saturating_mul(followed) > MOST_REFRESHES {
        return Err(refresh::too_many(old));
    }
    let instances = refresh::plan(doc, old, &shapes, found, ids, caps)?;
    let (points, unreadable) = points::diff(&old.shapes, &shapes)?;
    let brings = window.styles != doc.styles || window.colors != doc.colors || window.fonts != doc.fonts;
    Ok(Update { master, window: plain, sheet, shapes, connects, brings, instances, points, changed, unreadable })
}

/// Makes the connectors glued to the points of the shapes that stand for a shape of the master follow what became of the points. → the ends put on the whole shape.
fn follow_points(doc: &mut Document, update: &Update) -> Result<usize, Problem> {
    if update.points.is_empty() {
        return Ok(0);
    }
    let wanted: HashSet<u32> = update.points.iter().map(|change| change.shape).collect();
    let mut standing: HashMap<u32, Vec<(u32, ShapeRef, u32)>> = HashMap::new();
    for at in &update.instances.instances {
        for stand in refresh::standing(doc, at, update.instances.top) {
            if wanted.contains(&stand.stands_for) {
                standing.entry(stand.stands_for).or_default().push((at.page, stand.at, stand.id));
            }
        }
    }
    let (mut work, mut glued_on, mut whole) = (ScanWork::new(), HashMap::<u32, HashSet<u32>>::new(), 0_usize);
    let own = SectionKey::new("Connection", None);
    for change in &update.points {
        for (page, at, id) in standing.get(&change.shape).map_or(&[][..], Vec::as_slice) {
            let glued = glued_on.entry(*page).or_insert_with(|| shapes_with_glued_points(doc, *page));
            if !glued.contains(id) || doc.shape(at).is_none_or(|shape| shape.sheet.section(&own).is_some_and(|points| holds_own(points))) {
                continue;
            }
            whole = whole.saturating_add(follow_rows(doc, *page, *id, &change.map, &change.lost, &mut work)?);
        }
    }
    Ok(whole)
}

/// Takes off the instances the rows and sections that the master no longer has, where a shape holds nothing of its own in them.
fn take_gone(doc: &mut Document, update: &Update) -> Result<(), Problem> {
    if update.changed.gone.is_empty() {
        return Ok(());
    }
    for at in &update.instances.instances {
        for stand in refresh::standing(doc, at, update.instances.top) {
            let Some(gone) = update.changed.gone.get(&stand.stands_for) else { continue };
            if doc.shape(&stand.at).is_some_and(|shape| gone.holds(&shape.sheet)) {
                let shape =
                    shape_mut(doc, at.page, &stand.at.path).ok_or_else(|| Problem::failed("An instance went away while the update was written."))?;
                gone.take_off(shape)?;
            }
        }
    }
    Ok(())
}

/// Gives the cells an instance holds as inherited the literal the master holds now: the instance kept the result of what the master held in the cell, and would read that. The rule is the
/// one a write to a stored master follows (`diacraft_calc::refresh_inherited_literals`), run over the master as the Update left it.
fn refresh_held(doc: &mut Document, update: &Update) -> Result<(), Problem> {
    let sources: Vec<(ShapeRef, CellAddr)> = update
        .changed
        .literals
        .iter()
        .filter_map(|(id, addrs)| {
            let at = doc.find_shape(Owner::Master(update.master), *id)?;
            Some(addrs.iter().map(move |addr| (at.clone(), addr.clone())))
        })
        .flatten()
        .collect();
    if sources.is_empty() {
        return Ok(());
    }
    let finished = crate::calc_index::ask(|_, budget, options| diacraft_calc::refresh_inherited_literals(doc, &sources, budget, options))?;
    if finished {
        Ok(())
    } else {
        Err(Problem::failed(
            "The drawing is too large to give the instances the values of the master within the recalculation budget: nothing was changed.",
        ))
    }
}

/// Writes an Update into `doc`, which the caller edits as a copy and drops on an error: the master, the instances' members, the connectors, and every page that uses the master worked out again.
/// The master's `Icon` and `IconUpdate` stay as they were: an Update draws no icon, and a save draws the icon of a changed master in the file it writes.
pub(crate) fn apply(doc: &mut Document, mut update: Update) -> Result<Done, Problem> {
    let _shared = SharedSteps::enter(Budget::DEFAULT_STEPS);
    let before = doc.clone();
    let at = doc.masters.iter().position(|m| m.id == update.master).ok_or_else(|| Problem::failed(GONE))?;
    let shapes = if update.brings {
        bring_shapes(doc, &update.window, &update.shapes)
            .map_err(|why| Problem::failed(format!("The styles, colors or faces of the window cannot be brought into the drawing: {why}")))?
    } else {
        update.shapes.clone()
    };
    let tables = doc.styles != before.styles || doc.colors != before.colors || doc.fonts != before.fonts;
    let master_changed =
        before.master(update.master).is_none_or(|old| old.sheet != update.sheet || old.shapes != shapes || old.connects != update.connects);
    if master_changed {
        let slot = doc.masters.get_mut(at).ok_or_else(|| Problem::failed(GONE))?;
        let master = Arc::make_mut(slot);
        master.sheet = Arc::clone(&update.sheet);
        master.edit_shapes(|list| *list = shapes);
        master.connects = update.connects.clone();
    }
    let changes = update.instances.take_changes();
    let updated = changes.list().len();
    let taken = Taken::forget(doc, changes.list())?;
    refresh::write(doc, changes)?;
    take_gone(doc, &update)?;
    let reglued = follow_points(doc, &update)?;
    refresh_held(doc, &update)?;
    taken.take_out_extras(doc)?;
    for (page, ids) in &update.instances.touched {
        settle(doc, &before, *page, ids, taken.unglued(*page))?;
    }
    taken.refresh_jumps(doc, &before)?;
    let highest = update.instances.highest.iter().map(|(page, id)| (*page, *id)).collect();
    Ok(Done {
        changed: master_changed || tables || updated > 0,
        instances: update.instances.instances.len(),
        updated,
        added: update.instances.added,
        removed: update.instances.removed,
        reglued,
        unglued: taken.ends(),
        unreadable: update.unreadable,
        highest,
    })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/master_window/update/tests.rs"]
mod tests;
