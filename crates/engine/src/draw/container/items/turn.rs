//! A classifier list that is turned or flipped, and the rows of any list that a turn takes along (`docs/commands/containers.md`, "A list turns with its rows"): the list and its
//! rows are one body. A classifier whose rows are turned and flipped as it is is laid out in **its own frame**, the page turned back about its pin, so that a new row stands under the
//! last one in the list's own direction; a turned classifier whose rows are not is left as it is.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::{CellAddr, Document, SheetRef};

use super::band::{Zone, hold_of};
use super::hold::Hold;
use super::{ListKind, kind_in, list_items};
use crate::draw::callouts::MAX_FOLLOWING;
use crate::draw::container::page::{Page, Rect};
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::{Pose, Problem, arrange, drop_scale, page_index};

/// How near two directions are to be one.
const SAME_WAY: f64 = 1.0e-6;

/// The turn and flips of a list, about its pin: what its rows are laid out in. A list that is neither turned nor flipped has the page's own frame.
#[derive(Clone, Copy, Debug)]
pub(super) struct ListFrame(Pose);

impl ListFrame {
    /// The frame of the list at `sheet`.
    pub(super) fn of(reader: &Reader<'_>, sheet: &SheetRef) -> ListFrame {
        let pose = reader.pose(sheet);
        ListFrame(Pose { loc: pose.pin, ..pose })
    }

    /// The page's own frame about the same pin.
    pub(super) fn upright(self) -> ListFrame {
        ListFrame(Pose { angle: 0.0, flip_x: false, flip_y: false, ..self.0 })
    }

    pub(super) fn is_turned(&self) -> bool {
        self.0.is_turned_or_flipped()
    }

    /// A point of the page, in the frame.
    pub(super) fn local(&self, p: P) -> P {
        if self.is_turned() { self.0.down(p) } else { p }
    }

    /// A point of the frame, on the page.
    pub(super) fn on_page(&self, p: P) -> P {
        if self.is_turned() { self.0.up(p) } else { p }
    }

    /// A step of the frame, on the page.
    pub(super) fn step_on_page(&self, v: P) -> P {
        if self.is_turned() { self.0.up_vector(v) } else { v }
    }

    /// The box in the frame round points of the page. `None` for no point, or one that is no number.
    pub(super) fn box_of(&self, points: &[P]) -> Option<Rect> {
        if !points.iter().all(|(x, y)| x.is_finite() && y.is_finite()) {
            return None;
        }
        let mut local = points.iter().map(|p| self.local(*p));
        let (x, y) = local.next()?;
        Some(local.fold(Rect { x0: x, y0: y, x1: x, y1: y }, |r, (x, y)| r.union(Rect { x0: x, y0: y, x1: x, y1: y })))
    }

    /// Whether the shape at `sheet` is turned and flipped as the list is.
    pub(super) fn holds(&self, reader: &Reader<'_>, sheet: &SheetRef) -> bool {
        let pose = reader.pose(sheet);
        [(1.0, 0.0), (0.0, 1.0)].into_iter().all(|v| {
            let (a, b) = (self.0.up_vector(v), pose.up_vector(v));
            (a.0 - b.0).abs() < SAME_WAY && (a.1 - b.1).abs() < SAME_WAY
        })
    }
}

/// The frame the classifier `list` with the rows `items` is laid out in: the page's for a list that is neither turned nor flipped, its own for one whose rows are turned and flipped
/// as it is, and `None` for a turned one whose rows are not, which is not laid out.
pub(super) fn working_frame(page: &Page<'_>, list: u32, items: &[u32]) -> Result<Option<ListFrame>, Problem> {
    let Some(sheet) = page.sheet(list) else { return Ok(None) };
    let frame = ListFrame::of(&page.reader, &sheet);
    if !frame.is_turned() {
        return Ok(Some(frame));
    }
    for item in items {
        page.work.charge(2)?;
        if !page.sheet(*item).is_some_and(|s| frame.holds(&page.reader, &s)) {
            return Ok(None);
        }
    }
    Ok(Some(frame))
}

/// The box of the shape `id` in `frame`; a line's is that of its two ends.
pub(super) fn bounds_in(page: &Page<'_>, frame: ListFrame, id: u32) -> Result<Option<Rect>, Problem> {
    if !frame.is_turned() {
        return page.bounds(id);
    }
    page.work.charge(8)?;
    let Some(at) = page.shape_ref(id) else { return Ok(None) };
    Ok(frame.box_of(&page.reader.corners(&at)))
}

/// How the classifier `list`, whose rows are `items`, holds the point `point` of the page. A turned list whose rows are not turned with it has no band below it, and its box is that round
/// it on the page.
pub(super) fn holding(page: &Page<'_>, list: u32, items: &[u32], point: P, zone: Zone) -> Result<Option<Hold>, Problem> {
    let working = working_frame(page, list, items)?;
    let zone = if working.is_none() { Zone::BoxOnly } else { zone };
    let (b, point) = match working {
        Some(frame) => (bounds_in(page, frame, list)?, frame.local(point)),
        None => (page.bounds(list)?, point),
    };
    Ok(b.and_then(|b| hold_of(page, list, &b, point, zone)))
}

/// Turns and flips the upright shapes among `joined` as the classifier they have just joined is, so that a new row is one body with its list: the list's other rows must be turned as it is,
/// or there is nothing to say which way the new one stands.
pub(in crate::draw::container) fn turn_joined(doc: &mut Document, page: u32, list: u32, joined: &[u32]) -> Result<(), Problem> {
    let writes = {
        let p = Page::read(doc, page)?;
        let others: Vec<u32> = list_items(doc, page, list)?.into_iter().filter(|id| !joined.contains(id)).collect();
        let Some(frame) = working_frame(&p, list, &others)? else { return Ok(()) };
        if !frame.is_turned() {
            return Ok(());
        }
        let mut writes = Vec::new();
        for id in joined {
            p.work.charge(2)?;
            let Some(sheet) = page_index::find_shape(doc, page, *id).map(SheetRef::Shape) else { continue };
            if !p.reader.pose(&sheet).is_turned_or_flipped() {
                writes.extend(turned_as(&frame, &sheet));
            }
        }
        writes
    };
    let changed: Vec<(SheetRef, CellAddr)> = writes.iter().map(|w| (w.sheet.clone(), CellAddr::direct(w.name))).collect();
    if changed.is_empty() {
        return Ok(());
    }
    arrange::apply(doc, writes)?;
    drop_scale::recalculate(doc, page, changed)
}

/// The rows that a turn or a flip of the lists `lists` takes along, by the list: its items tied both ways, and theirs at any depth, when it is a classifier or any other list but one of
/// lanes or phases, whose structure holds them. A list that is a row of another one named goes with that one and has no entry of its own, and of two that hold each other the first
/// named has it. A shape is taken along once. The page is read once.
pub(crate) fn rows_that_turn(doc: &Document, page: u32, lists: &[u32]) -> Result<BTreeMap<u32, Vec<u32>>, Problem> {
    let p = Page::read(doc, page)?;
    let mut found: Vec<(u32, BTreeSet<u32>, Vec<u32>)> = Vec::with_capacity(lists.len());
    let mut all = 0_usize;
    for list in lists {
        let (mut seen, mut queue, mut rows) = (BTreeSet::from([*list]), vec![*list], Vec::new());
        while let Some(at) = queue.pop() {
            if !matches!(kind_in(&p, at)?, Some(ListKind::Classifier | ListKind::Other)) {
                continue;
            }
            for row in list_items(doc, page, at)? {
                if seen.insert(row) {
                    all = all.saturating_add(1);
                    if all > MAX_FOLLOWING {
                        return Err(Problem::failed(format!("the lists named hold more than {MAX_FOLLOWING} rows, too many to turn at once")));
                    }
                    rows.push(row);
                    queue.push(row);
                }
            }
        }
        found.push((*list, seen, rows));
    }
    Ok(once_each(&found))
}

/// The rows of each list of `found` (the list, the list and its rows, its rows in order), a list that is in another one named left to that one.
fn once_each(found: &[(u32, BTreeSet<u32>, Vec<u32>)]) -> BTreeMap<u32, Vec<u32>> {
    let order: BTreeMap<u32, usize> = found.iter().enumerate().map(|(n, (list, _, _))| (*list, n)).collect();
    let mut holders: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for (list, _, rows) in found {
        for row in rows.iter().filter(|row| order.contains_key(row)) {
            holders.entry(*row).or_default().push(*list);
        }
    }
    let mut claimed: BTreeSet<u32> = BTreeSet::new();
    let mut out = BTreeMap::new();
    for (list, body, rows) in found {
        let held = holders.get(list).is_some_and(|by| by.iter().any(|other| !body.contains(other) || order.get(other) < order.get(list)));
        if !held {
            out.insert(*list, rows.iter().copied().filter(|row| claimed.insert(*row)).collect());
        }
    }
    out
}

/// The writes that give the upright shape at `sheet` the turn and flips of `frame`.
fn turned_as(frame: &ListFrame, sheet: &SheetRef) -> Vec<arrange::Write> {
    let pose = frame.0;
    let flags = [("FlipX", pose.flip_x), ("FlipY", pose.flip_y)];
    let mut out: Vec<arrange::Write> = flags
        .into_iter()
        .filter(|(_, on)| *on)
        .map(|(name, _)| arrange::Write { sheet: sheet.clone(), name, kind: arrange::Kind::Flag, value: 1.0 })
        .collect();
    if pose.angle != 0.0 {
        out.push(arrange::Write { sheet: sheet.clone(), name: "Angle", kind: arrange::Kind::Angle, value: pose.angle });
    }
    out
}
