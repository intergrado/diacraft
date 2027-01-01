//! `docs/commands/connectors.md` "The shape between two others goes": when the shape between two others goes by Delete or Cut, one connector leads on from the first to the
//! last: the one with words of its own, else the one that ends at the shape. It keeps its `ID`, words and look and is glued to the whole of the shape at the other's far end, or to the other's
//! point where that shape is a line or where the connector may not glue to a whole shape. The other goes. With words on both nothing is joined.
//!
//! **Several shapes that go at once count as one where connectors join them**, so a chain of them is one shape. It is joined when exactly two connectors are glued to it from outside, one that ends
//! there and one that begins there, both of them taken along (no lock or layer keeps one), both connectors or pipelines, the far ends glued to two shapes, the one that stays with no lock on
//! the end that moves, and no rule of the drawing against the joined connector. Else both do what they do at a delete: one with words of its own stays where a shape of it stays.
//!
//! **A delete is never refused for a join, nor for words.** A join that the drawing refuses to write is not made, and a connector with words whose end a `GUARD` holds does not stay.

use std::collections::{BTreeMap, HashMap, HashSet};

use diacraft_doc::{CellAddr, CellEdit, Document, Resolver, ShapeRef, SheetRef};

use crate::draw::connect::connector_split::goes_as_connector;
use crate::draw::connectors::reconnect_unsettled;
use crate::draw::pen::oned::follow_written_ends;
use crate::draw::read::Reader;
use crate::draw::routable::{GLUE_TYPE, is_static_only};
use crate::draw::scan::find_named;
use crate::draw::shapes::{is_held, subtree_ids};
use crate::draw::text::worded::has_words;
use crate::draw::{End, EndGlue, Problem, Which, connector_info, require_shape_indexed, walkglue, write_cells};
use crate::solutions::process::flow_gate;

/// One pair joined: the connector that stays, the one that goes, and the end of the one that stays that is glued anew, and where.
pub(crate) struct Join {
    pub(crate) kept: u32,
    pub(crate) gone: u32,
    which: Which,
    target: End,
}

/// Where a step that glued connectors anew began: the drawing as it was, and the connectors that lead on. The delete that follows settles the page from there, once for the glue and for what goes.
#[derive(Clone, Copy)]
pub(crate) struct Since<'a> {
    pub(crate) before: &'a Document,
    pub(crate) kept: &'a [u32],
}

/// The page read once for all the joins: the cells, the calculation, and the places of the connectors that could be joined.
struct Page<'d> {
    doc: &'d Document,
    page: u32,
    reader: Reader<'d>,
    res: Resolver<'d>,
    places: HashMap<u32, ShapeRef>,
    /// The connectors that the delete would take with the shapes.
    taken: &'d HashSet<u32>,
}

/// The shape that the chain of shapes that go and are joined by connectors counts as, for the shape `id`: the one that stands for them all.
fn top_of(parents: &HashMap<u32, u32>, mut id: u32) -> u32 {
    for _ in 0..parents.len() {
        match parents.get(&id) {
            Some(&parent) if parent != id => id = parent,
            _ => break,
        }
    }
    id
}

/// For each shape that goes, and each shape inside one, the shape of `going` it is in; and the `ID`s of them all.
fn gone_shapes(doc: &Document, page: u32, going: &[u32]) -> Result<HashMap<u32, u32>, Problem> {
    let found = find_named(doc, page, &going.iter().copied().collect())?;
    let mut roots = HashMap::new();
    for (root, at) in &found {
        let Some(shape) = doc.shape(at) else { continue };
        for id in subtree_ids(shape) {
            roots.entry(id).or_insert(*root);
        }
    }
    Ok(roots)
}

/// The shapes that each connector of the page is glued to, begin and end.
fn ends_of(doc: &Document, page: u32) -> BTreeMap<u32, [Option<u32>; 2]> {
    let mut ends: BTreeMap<u32, [Option<u32>; 2]> = BTreeMap::new();
    let Some(held) = doc.page(page) else { return ends };
    for row in held.connects.iter().filter(|row| row.is_an_end()) {
        let slot = match row.from_cell.as_deref() {
            Some("BeginX" | "BeginY") => 0,
            _ => 1,
        };
        if let Some(end) = ends.entry(row.from_sheet).or_default().get_mut(slot) {
            *end = Some(row.to_sheet);
        }
    }
    ends
}

/// The connectors glued to a shape that goes from outside it, by the chain of shapes they are at: each with whether it ends there (else it begins there).
fn at_the_chains(ends: &BTreeMap<u32, [Option<u32>; 2]>, roots: &HashMap<u32, u32>) -> Vec<Vec<(u32, bool)>> {
    let root_of = |end: Option<u32>| end.and_then(|id| roots.get(&id).copied());
    let mut parents: HashMap<u32, u32> = roots.values().map(|&root| (root, root)).collect();
    for [begin, end] in ends.values() {
        if let (Some(a), Some(b)) = (root_of(*begin), root_of(*end)) {
            let (a, b) = (top_of(&parents, a), top_of(&parents, b));
            parents.insert(a, b);
        }
    }
    let mut chains: BTreeMap<u32, Vec<(u32, bool)>> = BTreeMap::new();
    for (&connector, [begin, end]) in ends {
        let at = match (root_of(*begin), root_of(*end)) {
            (None, Some(root)) => Some((root, true)),
            (Some(root), None) => Some((root, false)),
            _ => None,
        };
        if let Some((root, ends_there)) = at {
            chains.entry(top_of(&parents, root)).or_default().push((connector, ends_there));
        }
    }
    chains.into_values().collect()
}

/// Whether shape `id` has a whole shape to glue to: a two-dimensional shape.
fn takes_whole_glue(read: &Page<'_>, id: u32) -> bool {
    let Some(at) = read.reader.find(read.page, id) else { return false };
    !read.reader.is_one_d(&SheetRef::Shape(at))
}

/// The join that the two connectors `first` (ending at the chain) and `second` (beginning there) make, when nothing forbids it. The one with words stays, else the first; with words on both
/// both stay as they are at a delete.
fn join_of(read: &Page<'_>, roots: &HashMap<u32, u32>, first: u32, second: u32) -> Option<Join> {
    let (one, two) = (read.places.get(&first)?, read.places.get(&second)?);
    let far = |glue: Option<EndGlue>| match glue {
        Some(EndGlue::Point { shape, index }) => Some((shape, Some(index))),
        Some(EndGlue::Whole { shape }) => Some((shape, None)),
        None => None,
    };
    let (a, at_a) = far(connector_info(read.doc, read.page, first).begin)?;
    let (c, at_c) = far(connector_info(read.doc, read.page, second).end)?;
    let second_says = has_words(&read.res, two);
    if second_says && has_words(&read.res, one) {
        return None;
    }
    let (kept, gone, which, point, far_end, lock) =
        if second_says { (second, first, Which::Begin, at_a, a, "LockBegin") } else { (first, second, Which::End, at_c, c, "LockEnd") };
    let stays = SheetRef::Shape(read.places.get(&kept)?.clone());
    // At the far shape the connector that stays is glued to the whole of it, though the one that goes had a connection point there. A connector that may not glue so takes the point.
    let whole = !is_static_only(read.reader.number(&stays, GLUE_TYPE)) && takes_whole_glue(read, far_end);
    let target = End::Shape { id: far_end, point: point.filter(|_| !whole) };
    let locked_end = read.reader.number(&stays, lock) != 0.0;
    // No connector leads on to a shape that goes, nor to a connector that the delete takes.
    let goes = |shape: u32| roots.contains_key(&shape) || read.taken.contains(&shape);
    if a == c || goes(a) || goes(c) || locked_end {
        return None;
    }
    // A rule of the drawing that forbids the joined connector forbids the drag of its end there too.
    if flow_gate::moved_end(read.doc, read.page, kept, which, Some(far_end), true).is_err() {
        return None;
    }
    Some(Join { kept, gone, which, target })
}

/// The joins that a delete or a cut of the shapes `going` makes, where `along` are the connectors it takes with them.
pub(crate) fn plan(doc: &Document, page: u32, going: &[u32], along: &[u32]) -> Result<Vec<Join>, Problem> {
    if along.len() < 2 {
        return Ok(Vec::new());
    }
    let roots = gone_shapes(doc, page, going)?;
    let taken: HashSet<u32> = along.iter().copied().collect();
    let places = find_named(doc, page, &taken)?;
    let read = Page { doc, page, reader: Reader::new(doc), res: Resolver::new(doc), places, taken: &taken };
    let mut joins = Vec::new();
    // Only connectors and pipelines make a chain: another line at a shape that goes stays, and is no third connector there.
    let mut ends = ends_of(doc, page);
    let lines = find_named(doc, page, &ends.keys().copied().collect())?;
    ends.retain(|id, _| lines.get(id).is_some_and(|at| goes_as_connector(&read.reader, &SheetRef::Shape(at.clone()))));
    for chain in at_the_chains(&ends, &roots) {
        let [(one, one_ends), (two, two_ends)] = chain.as_slice() else { continue };
        if one_ends == two_ends || !taken.contains(one) || !taken.contains(two) {
            continue;
        }
        let (first, second) = if *one_ends { (*one, *two) } else { (*two, *one) };
        joins.extend(join_of(&read, &roots, first, second));
    }
    Ok(writable(doc, page, joins))
}

/// The joins that the drawing lets be written. Each is tried on one copy of the drawing, and one that is refused there is not made: a connection point that is gone, an end that a `GUARD` holds,
/// and whatever else the write of an end refuses.
fn writable(doc: &Document, page: u32, mut joins: Vec<Join>) -> Vec<Join> {
    if !joins.is_empty() {
        let mut trial = doc.clone();
        joins.retain(|join| glue_anew(&mut trial, doc, page, join).is_ok());
    }
    joins
}

/// Glues the end of the connector that stays to where `join` says, and makes its frame follow. The caller settles.
fn glue_anew(doc: &mut Document, before: &Document, page: u32, join: &Join) -> Result<(), Problem> {
    let_the_trigger_go(doc, page, join)?;
    reconnect_unsettled(doc, page, join.kept, join.which, &join.target)?;
    follow_written_ends(doc, before, page, join.kept)
}

/// The trigger of the end that moves names no shape once that shape goes, as a delete writes it: a glue to a connection point writes no trigger of its own, and the delete that
/// follows finds no glue to the shape here any more.
fn let_the_trigger_go(doc: &mut Document, page: u32, join: &Join) -> Result<(), Problem> {
    let info = connector_info(doc, page, join.kept);
    let glue = match join.which {
        Which::Begin => info.begin,
        Which::End => info.end,
    };
    let Some(shape) = glue.map(EndGlue::shape) else { return Ok(()) };
    let at = require_shape_indexed(doc, page, join.kept)?;
    let name = walkglue::trigger_name(join.which);
    let held = doc.shape(&at).and_then(|connector| connector.sheet.cell(name));
    let Some(cell) = held.and_then(|cell| walkglue::trigger_after_delete(cell, shape)) else { return Ok(()) };
    write_cells(doc, vec![(SheetRef::Shape(at), CellAddr::direct(name), CellEdit::Cell(cell))])
}

/// Whether each end of the connector at `at` that is glued to a shape that goes can be made free, as a delete makes it: not one whose cells a `GUARD` holds.
fn can_be_let_go(reader: &Reader<'_>, at: &ShapeRef, ends: [Option<u32>; 2], roots: &HashMap<u32, u32>) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    [Which::Begin, Which::End]
        .into_iter()
        .zip(ends)
        .filter(|(_, end)| end.is_some_and(|shape| roots.contains_key(&shape)))
        .all(|(which, _)| !is_held(reader, &sheet, which.x_cell()) && !is_held(reader, &sheet, which.y_cell()))
}

/// Of the connectors `along` that a delete of the shapes `going` would take, those that go: not one that leads on, and not one with words of its own that is left at a shape that stays
/// and can be let go of the one that goes. A connector that a join takes goes with its words.
pub(crate) fn taken_along(doc: &Document, page: u32, going: &[u32], along: Vec<u32>, joins: &[Join]) -> Result<Vec<u32>, Problem> {
    // With no connector to take, the page is not walked for what goes.
    if along.is_empty() {
        return Ok(along);
    }
    let roots = gone_shapes(doc, page, going)?;
    let ends = ends_of(doc, page);
    let (reader, res) = (Reader::new(doc), Resolver::new(doc));
    let places = find_named(doc, page, &along.iter().copied().collect())?;
    let joined: HashSet<u32> = joins.iter().map(|join| join.gone).collect();
    let kept: HashSet<u32> = joins.iter().map(|join| join.kept).collect();
    let both_go = |id: u32| ends.get(&id).is_some_and(|ends| ends.iter().all(|end| end.is_some_and(|shape| roots.contains_key(&shape))));
    let stays_for_its_words = |id: u32| {
        let ends = ends.get(&id).copied().unwrap_or_default();
        places.get(&id).is_some_and(|at| has_words(&res, at) && can_be_let_go(&reader, at, ends, &roots))
    };
    Ok(along.into_iter().filter(|id| !kept.contains(id)).filter(|&id| joined.contains(&id) || both_go(id) || !stays_for_its_words(id)).collect())
}

/// Runs `take`, which takes the shapes off the page, with the joins round it. Each connector that stays is glued to where the one that goes is glued **before** the shapes go: a delete takes
/// what its last end leaves behind, as a connection point made for that end. `take` is given where the step began, so that the routes are made once for all, without the shapes that went.
pub(crate) fn leading_on<T>(
    doc: &mut Document,
    page: u32,
    joins: &[Join],
    take: impl FnOnce(&mut Document, Option<Since<'_>>) -> Result<T, Problem>,
) -> Result<T, Problem> {
    if joins.is_empty() {
        return take(doc, None);
    }
    let before = doc.clone();
    for join in joins {
        glue_anew(doc, &before, page, join)?;
    }
    let kept: Vec<u32> = joins.iter().map(|join| join.kept).collect();
    take(doc, Some(Since { before: &before, kept: &kept }))
}
