//! The connectors a command carries along with the shapes they join (DiaCraft's own choice): every shape one is glued to was moved by one distance, with no change
//! of size, turn or flip. Its ends, those glued to the whole of a shape too, stand where they stood, moved by that distance, and its route is not made again.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use diacraft_doc::{CachedUnit, CellAddr, CellEdit, CellWrite, Connect, Document, Owner, Page, Shape, ShapeRef, SheetRef, Value, WriteOrigin};

use super::ToRoute;
use crate::draw::Problem;
use crate::draw::arrange::same_angle;
use crate::draw::connector_split::is_connector;
use crate::draw::connectors::Which;
use crate::draw::glue::{AT_POINT, WHOLE_SHAPE};
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::scan::Located;
use crate::stencil::number_text;

/// How far two distances, or two places, may differ and be one, in inches: far above what rounding numbers to nine places leaves, and far below anything a person sees. Lanes that are stacked again
/// come out a hair off their places, which is no move: the lines that join what is on them are not made again.
pub(crate) const SAME_WAY: f64 = 1.0e-6;

/// The connectors an edit carried along, and what is to be written for them.
#[derive(Default)]
pub(crate) struct WentAlong {
    /// Each of them, at its place in the drawing, which is the one it had before the edit.
    ids: BTreeMap<u32, ShapeRef>,
    /// The ends glued to the whole of a shape, and the place each takes in the frame of its connector's parent.
    ends: Vec<(ShapeRef, Which, P)>,
    /// Whether another line of the page did not go the same way, so that what these cross may be other than it was.
    rearranged: bool,
}

/// The drawing before the edit and as it is, with where the shapes were.
struct Sides<'a> {
    now: Reader<'a>,
    old: Reader<'a>,
    old_paths: HashMap<u32, ShapeRef>,
}

/// The glue of the two ends of a connector (begin, then end): the shape and the `ToPart` of each end's first `Connect` row.
type Glued = [Option<(u32, Option<u32>)>; 2];

impl WentAlong {
    /// The connectors of page `page` that went along: those glued to a shape in `reach` or in it, but for those `forced` to be routed. `before` is the drawing as the command found it.
    /// Read before the ends of any connector are placed anew.
    pub(crate) fn find(
        doc: &Document,
        before: &Document,
        page: u32,
        reach: &BTreeSet<u32>,
        located: &mut Located,
        forced: &[u32],
    ) -> Result<WentAlong, Problem> {
        let mut out = WentAlong::default();
        let (Some(p), Some(was)) = (doc.page(page), before.page(page)) else { return Ok(out) };
        let followers: BTreeSet<u32> =
            p.connects.iter().filter(|c| reach.contains(&c.to_sheet) || reach.contains(&c.from_sheet)).map(|c| c.from_sheet).collect();
        if followers.is_empty() {
            return Ok(out);
        }
        let (glue, old_glue) = (glue_of(p.connects.iter(), &followers), glue_of(was.connects.iter(), &followers));
        let wanted: HashSet<u32> = followers.iter().copied().chain(glue.values().flat_map(|ends| ends.iter().flatten().map(|(to, _)| *to))).collect();
        located.find(doc, page, wanted.iter().copied())?;
        // Where the shapes were: at the places they have now, as a move leaves them. One that is not at its place in the drawing before is not carried: the page before is not walked for it.
        let was_there = |id: &u32| located.get(id).filter(|at| before.shape(at).is_some_and(|shape| shape.id == *id));
        let old_paths = wanted.iter().filter_map(|id| was_there(id).map(|at| (*id, at.clone()))).collect();
        let sides = Sides { now: Reader::new(doc), old: Reader::new(before), old_paths };
        let mut moves: HashMap<u32, Option<P>> = HashMap::new();
        let mut distances = Vec::new();
        let forced: HashSet<u32> = forced.iter().copied().collect();
        for id in followers.iter().filter(|id| !forced.contains(id)) {
            let (Some(at), Some(old_at)) = (located.get(id), sides.old_paths.get(id)) else { continue };
            let Some(ends) = glue.get(id).filter(|ends| old_glue.get(id) == Some(*ends)) else { continue };
            let Some(by) = shared_move(&sides, located, ends, &mut moves) else { continue };
            let Some(whole) = ends_after(&sides, at, old_at, ends, by) else { continue };
            out.ids.insert(*id, at.clone());
            out.ends.extend(whole.into_iter().map(|(which, place)| (at.clone(), which, place)));
            distances.push(by);
        }
        drop_those_glued_to_routed_lines(&sides, &mut out.ids, &glue, located);
        let ids = &out.ids;
        out.ends.retain(|(at, ..)| doc.shape(at).is_some_and(|shape| ids.contains_key(&shape.id)));
        out.rearranged =
            distances.first().is_some_and(|by| distances.iter().any(|other| !same_way(*other, *by)) || !all_lines_moved(&sides, p, was, *by));
        Ok(out)
    }

    pub(crate) fn contains(&self, id: u32) -> bool {
        self.ids.contains_key(&id)
    }

    pub(crate) fn ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.ids.keys().copied()
    }

    /// The connectors whose line jumps are to be made again: these, when another line of the page did not go the same way.
    pub(crate) fn jumps_to_make(&self) -> Vec<u32> {
        if self.rearranged { self.ids().collect() } else { Vec::new() }
    }

    /// Those whose frame the edit turned, to follow from where they were. The line between two ends that stand at one place has no direction, so the last digits of two numbers say the angle of the
    /// frame: the path goes along as it is drawn, in rows written for the frame it has now. `doc` is the drawing with the ends in place, and `before` as the command found it.
    pub(crate) fn turned(&self, doc: &Document, before: &Document) -> Vec<ToRoute> {
        let (now, old) = (Reader::new(doc), Reader::new(before));
        let angle = |reader: &Reader<'_>, at: &ShapeRef| reader.pose(&SheetRef::Shape(at.clone())).angle;
        // A line that is no connector keeps its rows whatever its frame does.
        let routable = |at: &ShapeRef| is_connector(&now, &SheetRef::Shape(at.clone()));
        let turned = self.ids.iter().filter(|(_, at)| routable(at) && !same_angle(angle(&old, at), angle(&now, at)));
        turned.map(|(id, at)| ToRoute { id: *id, check: false, was: Some(at.clone()) }).collect()
    }

    /// Writes the places of the ends glued to the whole of a shape, as the cached values of their cells. → whether a cell was written.
    pub(crate) fn hold(&self, doc: &mut Document) -> Result<bool, Problem> {
        let writes: Vec<(SheetRef, CellWrite)> = {
            let reader = Reader::new(doc);
            let mut writes = Vec::new();
            for (at, which, place) in &self.ends {
                let sheet = SheetRef::Shape(at.clone());
                for (name, value) in [(which.x_cell(), place.0), (which.y_cell(), place.1)] {
                    if value.is_finite() && (reader.number(&sheet, name) - value).abs() > 1.0e-9 {
                        let edit = CellEdit::Cached { value: Value::from_text(&number_text(value)), error: None, unit: CachedUnit::Keep };
                        writes.push((sheet.clone(), CellWrite { addr: CellAddr::direct(name), edit, origin: WriteOrigin::Evaluation }));
                    }
                }
            }
            writes
        };
        if writes.is_empty() {
            return Ok(false);
        }
        doc.write_batch(writes)?;
        Ok(true)
    }
}

/// How far shape `id` moved, keeping its size, turn and flips: `None` for a shape that did not move so, and for one that was not there.
fn move_of(sides: &Sides<'_>, located: &Located, id: u32) -> Option<P> {
    let (was, is) = (sides.old.corners(sides.old_paths.get(&id)?), sides.now.corners(located.get(&id)?));
    let ([x0, ..], [x1, ..]) = (was, is);
    let by = (x1.0 - x0.0, x1.1 - x0.1);
    was.iter().zip(&is).all(|(a, b)| same_way((b.0 - a.0, b.1 - a.1), by)).then_some(by)
}

/// The one distance, not nothing, that every shape of `ends` moved by.
fn shared_move(sides: &Sides<'_>, located: &Located, ends: &Glued, moves: &mut HashMap<u32, Option<P>>) -> Option<P> {
    let mut shared: Option<P> = None;
    for (to, _) in ends.iter().flatten() {
        let by = (*moves.entry(*to).or_insert_with(|| move_of(sides, located, *to)))?;
        if shared.is_some_and(|other| !same_way(other, by)) {
            return None;
        }
        shared = Some(by);
    }
    shared.filter(|by| !same_way(*by, (0.0, 0.0)))
}

/// Whether both ends of the connector at `at` (at `old_at` before) are to stand `by` from where they stood: a free end does, and an end glued to a connection point is where the point is
/// now. → the places of the ends glued to the whole of a shape, in the frame of the connector's parent.
fn ends_after(sides: &Sides<'_>, at: &ShapeRef, old_at: &ShapeRef, ends: &Glued, by: P) -> Option<Vec<(Which, P)>> {
    let (sheet, old_sheet) = (SheetRef::Shape(at.clone()), SheetRef::Shape(old_at.clone()));
    if !sides.now.is_one_d(&sheet) {
        return None;
    }
    let mut whole = Vec::new();
    for (which, glue) in [Which::Begin, Which::End].into_iter().zip(ends) {
        let cells = |reader: &Reader<'_>, sheet: &SheetRef| (reader.number(sheet, which.x_cell()), reader.number(sheet, which.y_cell()));
        let was = sides.old.parent_to_page(old_at, cells(&sides.old, &old_sheet));
        let want = (was.0 + by.0, was.1 + by.1);
        let is = sides.now.parent_to_page(at, cells(&sides.now, &sheet));
        match glue {
            Some((_, Some(WHOLE_SHAPE))) => whole.push((which, sides.now.point_from_page(at, want))),
            Some(_) if (is.0 - want.0).hypot(is.1 - want.1) <= AT_POINT => {}
            None if same_way((is.0 - was.0, is.1 - was.1), by) => {}
            _ => return None,
        }
    }
    Some(whole)
}

/// Takes out of `ids` those glued to a connector that is not in it: that one is routed again, and what is glued to it follows the route it gets.
fn drop_those_glued_to_routed_lines(sides: &Sides<'_>, ids: &mut BTreeMap<u32, ShapeRef>, glue: &BTreeMap<u32, Glued>, located: &Located) {
    let routed = |to: u32, ids: &BTreeMap<u32, ShapeRef>| {
        !ids.contains_key(&to) && glue.contains_key(&to) && located.get(&to).is_some_and(|at| sides.now.is_one_d(&SheetRef::Shape(at.clone())))
    };
    loop {
        let out: Vec<u32> =
            ids.keys().copied().filter(|id| glue.get(id).is_some_and(|ends| ends.iter().flatten().any(|(to, _)| routed(*to, ids)))).collect();
        if out.is_empty() {
            return;
        }
        for id in out {
            ids.remove(&id);
        }
    }
}

/// Whether every line of page `page`, before and after, moved its ends by `by`: the lines on the page itself, which are asked first, and those in its groups, each of which goes as far as its
/// group does.
fn all_lines_moved(sides: &Sides<'_>, page: &Page, before: &Page, by: P) -> bool {
    let top = |place: usize| u32::try_from(place).ok().map(|place| ShapeRef { owner: Owner::Page(page.id), path: vec![place] });
    let olds: HashMap<u32, usize> = before.shapes.iter().enumerate().map(|(place, shape)| (shape.id, place)).collect();
    let old_of = |shape: &Shape| olds.get(&shape.id).and_then(|place| top(*place));
    let on_the_page = page.shapes.iter().enumerate().all(|(place, shape)| {
        let Some(sheet) = top(place).map(SheetRef::Shape) else { return true };
        if !sides.now.is_one_d(&sheet) {
            return true;
        }
        let Some(old_sheet) = old_of(shape).map(SheetRef::Shape) else { return false };
        [("BeginX", "BeginY"), ("EndX", "EndY")].iter().all(|(x, y)| {
            let was = (sides.old.number(&old_sheet, x), sides.old.number(&old_sheet, y));
            let is = (sides.now.number(&sheet, x), sides.now.number(&sheet, y));
            same_way((is.0 - was.0, is.1 - was.1), by)
        })
    });
    on_the_page
        && page.shapes.iter().enumerate().filter(|(_, shape)| !shape.children.is_empty()).all(|(place, shape)| {
            let Some(at) = top(place) else { return true };
            let went = |old_at: ShapeRef| {
                let (was, is) = (sides.old.corners(&old_at), sides.now.corners(&at));
                was.iter().zip(&is).all(|(a, b)| same_way((b.0 - a.0, b.1 - a.1), by))
            };
            old_of(shape).is_some_and(went) || !holds_a_line(&sides.now, &at, shape)
        })
}

/// Whether a member of the group `shape` at `at`, at any depth, is a line.
fn holds_a_line(reader: &Reader<'_>, at: &ShapeRef, shape: &Shape) -> bool {
    let mut groups = vec![(at.clone(), shape)];
    while let Some((at, group)) = groups.pop() {
        for (place, member) in group.children.iter().enumerate() {
            let Ok(place) = u32::try_from(place) else { continue };
            let mut path = at.path.clone();
            path.push(place);
            let member_at = ShapeRef { owner: at.owner, path };
            if reader.is_one_d(&SheetRef::Shape(member_at.clone())) {
                return true;
            }
            if !member.children.is_empty() {
                groups.push((member_at, member.as_ref()));
            }
        }
    }
    false
}

/// Whether two distances are one.
pub(crate) fn same_way(a: P, b: P) -> bool {
    (a.0 - b.0).abs() <= SAME_WAY && (a.1 - b.1).abs() <= SAME_WAY
}

/// The glue of each of the connectors `of`, from one walk of the `Connect` rows `connects`.
fn glue_of<'c>(connects: impl Iterator<Item = &'c Connect>, of: &BTreeSet<u32>) -> BTreeMap<u32, Glued> {
    let mut out: BTreeMap<u32, Glued> = BTreeMap::new();
    for c in connects.filter(|c| of.contains(&c.from_sheet)) {
        let end = match c.from_cell.as_deref() {
            Some("BeginX" | "BeginY") => 0,
            Some("EndX" | "EndY") => 1,
            _ => continue,
        };
        if let Some(slot @ None) = out.entry(c.from_sheet).or_default().get_mut(end) {
            *slot = Some((c.to_sheet, c.to_part));
        }
    }
    out
}
