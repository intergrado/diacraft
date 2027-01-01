//! What goes along with a timeline and with the frame of a Gantt chart, in the undo step of the edit that moved them (`docs/commands/diagrams.md`).
//!
//! After an edit that changed the ends of a timeline, the shapes that name it (`User.Timeline`) stand where their dates stand on it, each as far from the line as it was, and an
//! interval is as long as its dates are (`mark`). The parts of a Gantt chart (`User.GanttChart`) go by the distance that the frame went, as long as the frame kept its size and its
//! turn (`part`).
//!
//! After an edit that moved a milestone or an interval along its timeline, or drew an interval out, it has the dates of its place (`dragged`). A person who drags the
//! handle of the words of a milestone has chosen Manual Caption Position, and Automatic takes them back (`handle`).
//!
//! The marks of a timeline are drawn anew for its length, its form and the choices of its menu, so that no line crosses a date (`dress`), and the caption of a milestone or an interval
//! says what its menu shows (`words`).
//!
//! Every place is a number that the edit writes. No formula ties a mark to its line: a move lock could not hold such a mark, a copy without its timeline would go on following the first one, and an
//! `.odg` holds no formula of one shape that reads another. A shape whose place is a formula of its own is left to the evaluator.

mod band;
mod dragged;
mod dress;
mod handle;
mod leader;
mod lie;
mod mark;
mod moved;
mod part;
mod stand;
mod stays;
mod step;
mod tied;
mod words;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{CellAddr, CellEdit, Document, MAX_SHAPE_DEPTH, Owner, Shape, ShapeRef, SheetRef, Value};

use crate::draw::layers::Locks;
use crate::draw::{self, Problem, Reader, page_index};
use crate::schedule::parts::{held_number, id_of, user};
use crate::session::Followed;
pub(super) use dress::dress;
use leader::Leader;
use stays::Stays;
pub(crate) use stays::is_about_a_lock;
use step::Step;
use words::Worded;

/// How far apart, in inches of paper, two places may be that count as one: more than the last digits of the numbers that files hold.
const NEAR: f64 = 1e-6;

/// A shape that the edit changed, a timeline or a frame for one: its `ID`, what it is, and its places before and after the edit.
struct Led<T> {
    id: u32,
    leader: T,
    was: ShapeRef,
    is: ShapeRef,
}

/// Moves what goes along with the timelines and the chart frames that the edit changed, on each page, and writes what their marks, milestones and intervals show. `before` is the drawing as the edit
/// found it. A drawing with no such master costs a look at its masters, a page the edit did not change nothing, and any other page the shapes that the edit wrote and the chunks that hold marks or
/// parts.
pub(crate) fn follow(after: &mut Document, before: &Document) -> Result<Followed, Problem> {
    let (masters, worded) = (Leader::masters(after), Worded::masters(after));
    if masters.is_empty() && worded.is_empty() {
        return Ok(Followed::default());
    }
    let pages: Vec<u32> = after.pages.iter().map(|page| page.id).collect();
    let mut notes = Vec::new();
    for page in pages {
        let (led, worded) = (changed(after, before, page, &masters), changed(after, before, page, &worded));
        dragged::follow(after, before, page, &worded)?;
        handle::follow(after, before, page, &worded)?;
        if !led.is_empty() {
            notes.extend(follow_page(after, before, page, &led)?);
        }
        let mut timelines = words::follow(after, before, page, &worded)?;
        resized_timelines(after, before, page, &worded, &mut timelines);
        timelines.extend(led.into_iter().filter(|led| led.leader == Leader::Timeline).map(|led| (led.id, led.is)));
        dress(after, page, &timelines.into_iter().collect::<Vec<_>>())?;
    }
    Ok(Followed { notes, ..Followed::default() })
}

/// Adds to `timelines` the timelines of the marks among `changed` that the edit gave another height on the paper.
fn resized_timelines(after: &Document, before: &Document, page: u32, changed: &[Led<Worded>], timelines: &mut BTreeMap<u32, ShapeRef>) {
    let (was, is) = (Reader::new(before), Reader::new(after));
    for led in changed.iter().filter(|led| led.leader == Worded::Mark) {
        let sheets = (SheetRef::Shape(led.was.clone()), SheetRef::Shape(led.is.clone()));
        let (old, new) = (was.number(&sheets.0, "Height"), is.number(&sheets.1, "Height"));
        if (old - new).abs() <= NEAR * is.units_per_inch(page) {
            continue;
        }
        let named = held_number(&is, &sheets.1, &user("Timeline")).and_then(id_of);
        if let Some(id) = named
            && let Some(at) = page_index::find_shape(after, page, id)
        {
            timelines.insert(id, at);
        }
    }
}

/// The shapes of `page` that go along when the shapes at `moved` are moved, each with its place: what the picture of a drag shows with them. A shape that is moved itself, alone or in its group, and
/// one that a locked layer holds are not in it; a move lock holds a shape on its axes, which the reader of the locks says.
pub(crate) fn along(doc: &Document, page: u32, moved: &[(u32, ShapeRef)]) -> Vec<(u32, ShapeRef)> {
    let masters = Leader::masters(doc);
    if masters.is_empty() {
        return Vec::new();
    }
    let mut leaders = Vec::new();
    for (_, at) in moved {
        if let Some(shape) = doc.shape(at) {
            leaders_in(shape, at, &masters, &mut leaders);
        }
    }
    let reader = Reader::new(doc);
    let paths: HashSet<&[u32]> = moved.iter().map(|(_, at)| at.path.as_slice()).collect();
    let (mut locks, mut seen) = (Locks::default(), HashSet::new());
    let mut out = Vec::new();
    for (id, leader, at) in leaders {
        for (tied, place) in tied::tied(doc, page, &at, id, leader) {
            let goes_by_itself = (1..=place.path.len()).any(|depth| place.path.get(..depth).is_some_and(|up| paths.contains(up)));
            if goes_by_itself || !step::is_free(&reader, &place) || step::locked_layer(&reader, &mut locks, page, &place).is_some() {
                continue;
            }
            if seen.insert(tied) {
                out.push((tied, place));
            }
        }
    }
    out
}

/// The instances of `masters` on `page`, timelines and frames for one, among the shapes that the edit wrote and the members of those. One that the edit made is not in it: what stands on it stands where
/// the edit put it.
fn changed<T: Copy>(after: &Document, before: &Document, page: u32, masters: &HashMap<u32, T>) -> Vec<Led<T>> {
    let (Some(now), Some(then)) = (after.page(page), before.page(page)) else { return Vec::new() };
    if masters.is_empty() || now.shapes.is_same_list_as(&then.shapes) {
        return Vec::new();
    }
    let mut found = Vec::new();
    for (place, shape) in page_index::unshared(&now.shapes, Some(&then.shapes)) {
        if then.shapes.get(place).is_some_and(|old| Arc::ptr_eq(old, shape)) {
            continue;
        }
        let Ok(place) = u32::try_from(place) else { continue };
        leaders_in(shape, &ShapeRef { owner: Owner::Page(page), path: vec![place] }, masters, &mut found);
    }
    found.into_iter().filter_map(|(id, leader, is)| Some(Led { id, leader, was: place_of(before, page, id, &is)?, is })).collect()
}

/// Adds to `found` the instances of `masters` among `shape`, which stands at `at`, and its members.
fn leaders_in<T: Copy>(shape: &Shape, at: &ShapeRef, masters: &HashMap<u32, T>, found: &mut Vec<(u32, T, ShapeRef)>) {
    let mut left: Vec<(&Shape, Vec<u32>)> = vec![(shape, at.path.clone())];
    while let Some((shape, path)) = left.pop() {
        if shape.del {
            continue;
        }
        if path.len() < MAX_SHAPE_DEPTH {
            for (step, member) in shape.children.iter().enumerate() {
                let Ok(step) = u32::try_from(step) else { break };
                left.push((member, path.iter().copied().chain([step]).collect()));
            }
        }
        if let Some(leader) = shape.master.and_then(|master| masters.get(&master)) {
            found.push((shape.id, *leader, ShapeRef { owner: at.owner, path }));
        }
    }
}

/// The place of the shape `id` in `doc`: `like`, where it stands in the drawing an edit made of `doc` or was made of, when it stands there too.
fn place_of(doc: &Document, page: u32, id: u32, like: &ShapeRef) -> Option<ShapeRef> {
    if doc.shape(like).is_some_and(|shape| shape.id == id && !shape.del) {
        return Some(like.clone());
    }
    page_index::find_shape(doc, page, id)
}

/// Moves what goes along with the shapes `changed` of `page`. → the words about the shapes that a lock kept.
fn follow_page(after: &mut Document, before: &Document, page: u32, changed: &[Led<Leader>]) -> Result<Option<String>, Problem> {
    let (steps, stays) = steps_of(after, before, page, changed);
    if steps.is_empty() {
        return Ok(stays.words());
    }
    let edited = after.clone();
    let reader = Reader::new(&edited);
    let mut ids: Vec<u32> = steps.iter().map(|step| step.id).collect();
    ids.sort_unstable();
    let (mut lengths, mut turns) = (Vec::new(), Vec::new());
    for step in &steps {
        let sheet = SheetRef::Shape(step.at.clone());
        lengths.extend(step.lengths(&reader).into_iter().map(|(name, to)| (sheet.clone(), name, to)));
        turns.extend(step.angle.map(|to| (sheet, CellAddr::direct("Angle"), CellEdit::Value(Value::from_text(&draw::angle_text(to))))));
    }
    draw::pen::oned::write_planned(after, lengths)?;
    draw::write_cells(after, turns)?;
    draw::settle(after, &edited, page, &ids, &[])?;
    // A page with Auto Size on takes in what went along, as it takes in the shape that was moved. It is asked for those past its edge alone, since it looks for several shapes in a
    // walk of the page.
    let past = past_the_edge(after, page, &steps);
    if !past.is_empty() {
        draw::fit_page(after, page, &past)?;
    }
    Ok(stays.words())
}

/// The shapes of `steps` whose boxes are not wholly on the page.
fn past_the_edge(doc: &Document, page: u32, steps: &[Step]) -> Vec<u32> {
    let reader = Reader::new(doc);
    let [wide, high] = page_size(&reader, page);
    let is_past = |step: &&Step| reader.corners(&step.at).iter().any(|(x, y)| *x < 0.0 || *y < 0.0 || *x > wide || *y > high);
    steps.iter().filter(is_past).map(|step| step.id).collect()
}

/// The width and the height of the page `page`.
fn page_size(reader: &Reader<'_>, page: u32) -> [f64; 2] {
    ["PageWidth", "PageHeight"].map(|name| reader.number(&SheetRef::Page(page), name))
}

/// What each shape that goes along with one of `changed` is given, and those that a lock kept. A shape is moved once, whatever it names.
fn steps_of(after: &Document, before: &Document, page: u32, changed: &[Led<Leader>]) -> (Vec<Step>, Stays) {
    let (is, was) = (Reader::new(after), Reader::new(before));
    let near = NEAR * is.units_per_inch(page);
    // A page that grew carried every shape of it, so that a shape in another place says nothing of what the edit was asked for.
    let grew = page_size(&is, page) != page_size(&was, page);
    let mut locks = Locks::default();
    let (mut steps, mut stays, mut seen) = (Vec::new(), Stays::default(), HashSet::new());
    for led in changed {
        let Some(moved) = led.leader.moved((&was, &led.was), (&is, &led.is), near) else { continue };
        for (id, at) in tied::tied(after, page, &led.is, led.id, led.leader) {
            let Some(old) = place_of(before, page, id, &at) else { continue };
            if !step::is_free(&is, &at) {
                continue;
            }
            let Some(goal) = moved.goal((&was, &old), (&is, &at), grew, near) else { continue };
            let Some(wanted) = Step::to(&is, (id, &at), &goal, near) else { continue };
            if !seen.insert(id) {
                continue;
            }
            if let Some(layer) = step::locked_layer(&is, &mut locks, page, &at) {
                stays.on_layer(draw::move_lock::shown_name(after, &at, id), &layer);
                continue;
            }
            let (step, held) = wanted.held(&is, after);
            stays.held.extend(held);
            steps.extend(step);
        }
    }
    (steps, stays)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/schedule/follow/tests.rs"]
mod tests;
