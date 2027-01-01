//! What an Update does: the shapes of the window go into the master (made plain first, as the shapes of a copy are), the instances follow the master, the connectors glued to its points follow
//! the points, and the pages that use the master are worked out again. It is worked out before it is written ([`plan`] reads, [`apply`] writes), so that a refusal changes nothing.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use diacraft_calc::Budget;
use diacraft_doc::{CellAddr, Connects, Document, MAX_SHAPE_DEPTH, Owner, Section, SectionKey, ShapeList, ShapeRef, Sheet};

use super::UpdateCaps;
use super::gone::{Gone, key_of};
use super::open::{WINDOW_PAGE, as_the_master_holds};
use super::places::{Places, Written};
use super::points::{self, PointChange};
use super::recast::Recast;
use super::refresh::{self, Change, Plan};
use super::taken::Taken;
use crate::calc_index::SharedSteps;
use crate::draw::conn_points::numbers::close_own;
use crate::draw::conn_points::{Followers, reworded};
use crate::draw::conn_refs::ScanWork;
use crate::draw::{Problem, settle, shape_mut, unlink_trees};
use crate::stencil::bring_shapes;
use crate::stencil::document_stencil::MAX_SCANNED_SHAPES;
use crate::stencil::store::icon::IconMaker;

/// The words of an Update of a master that is no longer in the document.
pub(crate) const GONE: &str = "The master is no longer in the drawing: close the window without updating.";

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
    /// What the instances of a master of several loose shapes are given for the places and sizes of its shapes.
    places: Option<Places>,
    /// The change of form of the instances of a master that is one shape on one side of the Update.
    recast: Option<Recast>,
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
    /// Whether the master's icon could not be drawn again, so the one before stays.
    pub icon_kept: bool,
}

/// The window's document with every shape that came from a master made a plain shape: a master dropped in the window is the window's own and is not carried into the drawing, so a shape
/// that stands for it is given what it gave. The deleted-member markers go: a group that stands for no shape of a master is given no part of one, so
/// a marker in it would keep nothing out.
pub(crate) fn plain_window(window: &Document) -> Result<Document, Problem> {
    let mut doc = window.clone();
    let owner = Owner::Page(WINDOW_PAGE);
    let tops = doc.page(WINDOW_PAGE).map_or(0, |page| page.shapes.len());
    let tops =
        (0..tops).map(|k| u32::try_from(k).map(|k| ShapeRef::top(owner, k)).map_err(|_| Problem::failed(NO_SHAPE))).collect::<Result<Vec<_>, _>>()?;
    unlink_trees(&mut doc, WINDOW_PAGE, &tops, None)?;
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
    let (sheet, shapes, connects) = (as_the_master_holds(&page.sheet, &old.sheet), page.shapes.clone(), page.connects.clone());
    let found = refresh::find(doc, old, caps)?;
    let changed = if found.is_empty() { Changed::default() } else { changes_of(&old.shapes, &shapes)? };
    let followed = changed.literals.values().map(Vec::len).chain(changed.gone.values().map(Gone::len)).sum::<usize>();
    let places = if found.is_empty() { None } else { Places::of(doc, &plain, old, &shapes) };
    let mut recast = if found.is_empty() { None } else { Recast::of(doc, &plain, old, &shapes) };
    let new_work = places.as_ref().map_or(0, Places::values).saturating_add(recast.as_ref().map_or(0, Recast::values));
    if found.len().saturating_mul(followed.saturating_add(new_work)) > MOST_REFRESHES {
        return Err(refresh::too_many(old));
    }
    let instances = match &mut recast {
        Some(recast) => recast.plan(doc, old, found, ids, caps)?,
        None => refresh::plan(doc, old, &shapes, found, ids, caps)?,
    };
    let (points, unreadable) = points::diff(&old.shapes, &shapes)?;
    let brings = window.styles != doc.styles || window.colors != doc.colors || window.fonts != doc.fonts;
    Ok(Update { master, window: plain, sheet, shapes, connects, brings, instances, places, recast, points, changed, unreadable })
}

/// Makes the instances of the shapes of the master follow what became of their points, and the connectors glued to those points; `followers` is what each
/// change found before the master was written. → the ends put on the whole shape.
fn follow_points(doc: &mut Document, update: &Update, followers: &[Followers]) -> Result<usize, Problem> {
    let mut work = ScanWork::new();
    let mut whole = 0_usize;
    for (change, followers) in update.points.iter().zip(followers) {
        whole = whole.saturating_add(followers.follow(doc, &change.map, &change.lost, &mut work).map_err(reworded)?);
    }
    Ok(whole)
}

/// Numbers with no gap the points of the shapes that hold points of their own, where what the master gives now leaves one, and what names them follows.
fn close_point_gaps(doc: &mut Document, update: &Update) -> Result<(), Problem> {
    let mut work = ScanWork::new();
    let mut by_page: BTreeMap<u32, Vec<ShapeRef>> = BTreeMap::new();
    for at in &update.instances.instances {
        by_page.entry(at.page).or_default().extend(refresh::standing(doc, at, update.instances.top).into_iter().map(|stand| stand.at));
    }
    for (page, shapes) in by_page {
        close_own(doc, page, &shapes, &mut work)?;
    }
    Ok(())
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

/// Gives the instances of a master of several loose shapes the places and sizes of its shapes.
fn write_places(doc: &mut Document, update: &Update) -> Result<Vec<Written>, Problem> {
    update.places.as_ref().map_or_else(|| Ok(Vec::new()), |places| places.write(doc, &update.instances.instances))
}

/// Writes an Update into `doc`, which the caller edits as a copy and drops on an error: the master, the instances' members, the connectors, and every page that uses the master worked out again.
/// A master that has an icon and whose `IconUpdate` is not 0 gets it drawn again; a master with no icon gets none, as its tile draws its shapes, and a save draws the icon of a
/// changed master in the file it writes.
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
    // What the instances hold of the points says what they do, and is read while the master still has the old ones.
    let mut into_instances = 0_usize;
    let followers =
        update.points.iter().map(|change| Followers::of(doc, update.master, change.shape, &mut into_instances)).collect::<Result<Vec<_>, _>>()?;
    if master_changed {
        let slot = doc.masters.get_mut(at).ok_or_else(|| Problem::failed(GONE))?;
        let master = Arc::make_mut(slot);
        master.sheet = Arc::clone(&update.sheet);
        master.edit_shapes(|list| *list = shapes);
        master.connects = update.connects.clone();
    }
    let changes = update.instances.take_changes();
    let mut updated: HashSet<(u32, Vec<u32>)> = changes.list().iter().map(Change::instance).collect();
    let taken = Taken::forget(doc, changes.list())?;
    refresh::write(doc, changes)?;
    let recast = update.recast.as_ref().map_or_else(|| Ok(Vec::new()), |recast| recast.write(doc, &before, &update.instances.instances))?;
    take_gone(doc, &update)?;
    let reglued = follow_points(doc, &update, &followers)?;
    let icon_kept = master_changed && redraw_icon(doc, at);
    refresh_held(doc, &update)?;
    if master_changed {
        close_point_gaps(doc, &update)?;
    }
    let mut written = write_places(doc, &update)?;
    written.extend(recast);
    updated.extend(written.iter().map(|one| (one.at.page, one.at.path.clone())));
    taken.take_out_extras(doc)?;
    for (page, ids) in &update.instances.touched {
        let moved = written.iter().filter(|one| one.at.page == *page).flat_map(|one| &one.shapes);
        let touched: Vec<u32> = ids.iter().chain(moved).copied().collect();
        settle(doc, &before, *page, &touched, taken.unglued(*page))?;
    }
    taken.refresh_jumps(doc, &before)?;
    let highest = update.instances.highest.iter().map(|(page, id)| (*page, *id)).collect();
    Ok(Done {
        changed: master_changed || tables || !updated.is_empty(),
        instances: update.instances.instances.len(),
        updated: updated.len(),
        added: update.instances.added,
        removed: update.instances.removed,
        reglued,
        unglued: taken.ends(),
        unreadable: update.unreadable,
        highest,
        icon_kept,
    })
}

/// Draws the icon of the master at `at` anew where it has one and it was not set by hand. → whether the old one was kept, as the master cannot be drawn.
fn redraw_icon(doc: &mut Document, at: usize) -> bool {
    let Some(master) = doc.masters.get(at) else { return false };
    if master.icon.is_none() || master.raw.get("IconUpdate") == Some("0") {
        return false;
    }
    let Some(icon) = IconMaker::new(doc).icon_of(master) else { return true };
    if let Some(slot) = doc.masters.get_mut(at) {
        Arc::make_mut(slot).icon = Some(Arc::from(icon));
    }
    false
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/master_window/update/tests.rs"]
mod tests;
