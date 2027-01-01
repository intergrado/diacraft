//! The phases of reading a page's shapes after numbering: connector names, group sides, connector glues, carried glue and drawing order, and what of them a shape needs that is let go of before the
//! page is read.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Connect, MAX_SHAPE_DEPTH, Shape};

use super::super::connectors;
use super::super::onto;
use super::{Built, Pass1, Scope};
use crate::error::OdgError;
use crate::index::{PageShapes, PageSource};
use crate::read::scope::PageNotes;
use crate::read::{Reader, cost};
use crate::write::elements::groups::GroupGlue;

/// The two names of groups that the file holds under another name than they were given, by the group's `ID`.
pub(super) type GivenNames = HashMap<u32, crate::GivenName>;

/// What reading the shapes of the page `source` keeps as it goes, before the first is read.
pub(super) fn scope_of<'p, 't>(r: &mut Reader, pass: &'p Pass1<'t>, source: PageSource) -> Scope<'p, 't> {
    Scope {
        numbers: &pass.numbers,
        links: &pass.links,
        ids: connector_ids(pass),
        index: PageShapes::new(source).with_group_glue(group_glue(pass)),
        connects: Vec::new(),
        glued: Vec::new(),
        modelled: None,
        depth: 0,
        group_ordinal: None,
        onto: resolve_onto(r, pass),
        given: group_given(pass),
        notes: PageNotes::new(source),
    }
}

/// The names and ids connectors on the page can use.
fn connector_ids<'t>(pass: &Pass1<'t>) -> connectors::Ids<'t> {
    // A connector names a shape the page models.
    let mut ids = connectors::Ids::default();
    for (name, key) in &pass.names {
        if let Some(n) = pass.numbers.get(key).filter(|n| n.modelled) {
            ids.by_name.insert(*name, n.id);
            if pass.flipped.contains(key) {
                ids.flipped.insert(n.id);
            }
            // A copy is read without DiaCraft's data, so its rows are the reader's: the standard four and the listed points from 4.
            if pass.own.contains(key) && !n.copy {
                ids.own.insert(n.id);
            }
            // A copy is read without DiaCraft's data, so what names a group's points is the entry's of the group itself.
            match pass.bound.glue.get(key).filter(|_| !n.copy) {
                Some(GroupGlue::Sides(sides)) => {
                    ids.sides.insert(n.id, *sides);
                }
                Some(GroupGlue::Own) => {
                    ids.own.insert(n.id);
                }
                None => {}
            }
            if let Some(placed) = pass.placed.get(key).filter(|_| !n.copy) {
                ids.placed.insert(n.id, *placed);
            }
        }
    }
    ids
}

/// The page's index holds what names the points of **every** group whose entry says it, glued to or not (a save compares it with what it writes).
fn group_glue(pass: &Pass1<'_>) -> HashMap<u32, GroupGlue> {
    pass.bound.glue.iter().filter_map(|(key, glue)| pass.numbers.get(key).filter(|n| n.modelled && !n.copy).map(|n| (n.id, *glue))).collect()
}

/// The two names of each group the page models that the file holds under another name than it was given, by the group's `ID`. A copy is read without DiaCraft's data.
fn group_given(pass: &Pass1<'_>) -> GivenNames {
    pass.bound
        .given
        .iter()
        .filter_map(|(key, names)| pass.numbers.get(key).filter(|n| n.modelled && !n.copy).map(|n| (n.id, names.clone())))
        .collect()
}

/// The ends that name another connector are glued to a row at the place the file draws them.
fn resolve_onto<'t>(r: &mut Reader, pass: &Pass1<'t>) -> onto::Onto {
    let onto = onto::resolve(&pass.seen, &pass.names, |key| pass.numbers.get(&key).filter(|n| n.modelled).map(|n| n.id));
    r.ring_steps(onto.steps);
    onto
}

/// The rows of the page for the glued ends of the shapes that are on it.
pub(super) fn finish_glue(r: &mut Reader, sc: &mut Scope<'_, '_>) -> Vec<Connect> {
    rows_since(r, sc, (0, 0))
}

/// Takes the rows of the glued ends that were found after the first `connects` that the markup states and the first `glued` that DiaCraft's data carries. **The glue DiaCraft's data carries is a `Connect`
/// row of the page when the shape it names is on the page**, and none when it is not (a shape of the file the data was made for is gone, or the data was written by hand): one look in a set of the page's
/// modelled `ID`s, made when there is any such glue.
pub(super) fn rows_since(r: &mut Reader, sc: &mut Scope<'_, '_>, (connects, glued): (usize, usize)) -> Vec<Connect> {
    let mut rows = sc.connects.split_off(connects.min(sc.connects.len()));
    let carried = sc.glued.split_off(glued.min(sc.glued.len()));
    if carried.is_empty() {
        return rows;
    }
    let held = sc.modelled_ids();
    let found = rows.len().saturating_add(carried.len());
    rows.extend(carried.into_iter().filter(|connect| held.contains(&connect.to_sheet)));
    let missing = found.saturating_sub(rows.len());
    if missing > 0 {
        r.warn_counted("diacraft_glue_target_missing", missing as u64, || {
            "a segment's glue in DiaCraft's data names a shape the page does not hold, and is left out".to_owned()
        });
    }
    rows
}

/// The shapes of the page in their order ([`sort_shapes`]), each as it stands on the page. In a read in parts they are outlines, which are that already, and deleted-member markers.
pub(super) fn sorted_on_the_page(r: &mut Reader, sc: &Scope<'_, '_>, shapes: Vec<Built>) -> Result<Vec<Arc<Shape>>, OdgError> {
    let sorted = sort_shapes(shapes);
    let in_parts = r.scope.taking().as_mut().map(|taking| taking.in_order(sc.index.source, numbers_met(&sorted))).is_some();
    sorted.into_iter().map(|(_, shape)| if in_parts && !shape.del { Ok(shape) } else { as_on_the_page(r, sc, shape) }).collect()
}

/// Of each shape of `sorted` that is no marker, its number among those, in the order they were met in.
fn numbers_met(sorted: &[(usize, Arc<Shape>)]) -> Vec<usize> {
    let mut order: Vec<(usize, usize)> =
        sorted.iter().filter(|(_, shape)| !shape.del).map(|(at, _)| *at).enumerate().map(|(n, at)| (at, n)).collect();
    order.sort_unstable();
    let mut numbers = vec![0; order.len()];
    for (met, (_, n)) in order.into_iter().enumerate() {
        if let Some(slot) = numbers.get_mut(n) {
            *slot = met;
        }
    }
    numbers
}

/// The shape `shape`, read whole, as it stands on its page. **The groups that the file holds under another name than they were given have their own again**, now that everything that the file finds by
/// the name of a group in `shape` is found. A shape of a master page says that it was read from `styles.xml`.
pub(super) fn as_on_the_page(r: &mut Reader, sc: &Scope<'_, '_>, mut shape: Arc<Shape>) -> Result<Arc<Shape>, OdgError> {
    crate::members::given::put_back(std::slice::from_mut(&mut shape), &sc.given);
    if matches!(sc.index.source, PageSource::MasterPage(_)) {
        say_in_styles(r, &mut shape, MAX_SHAPE_DEPTH)?;
    }
    Ok(shape)
}

/// Says of `shape`, and of its members down to `levels` levels, that it was read from `styles.xml` ([`diacraft_doc::OdfShape::in_styles`]), where it holds what the file said: a shape that holds
/// nothing of the file names no style.
fn say_in_styles(r: &mut Reader, shape: &mut Arc<Shape>, levels: usize) -> Result<(), OdgError> {
    let shape = Arc::make_mut(shape);
    if shape.holds_odf() {
        if shape.ext.is_empty() {
            r.take_items(cost::EXT_SHAPE)?;
        }
        shape.ext.make_mut().odf.in_styles = true;
    }
    if levels > 0 {
        for at in 0..shape.children.len() {
            if let Some(member) = shape.children.get_mut(at) {
                say_in_styles(r, member, levels.saturating_sub(1))?;
            }
        }
    }
    Ok(())
}

/// By `draw:z-index` where present, a shape without one at its document position, document order breaking ties. Each with its place in the document.
fn sort_shapes(mut shapes: Vec<Built>) -> Vec<(usize, Arc<Shape>)> {
    let mut order: Vec<(i64, usize)> = shapes.iter().enumerate().map(|(at, b)| (b.z.unwrap_or(at as i64), at)).collect();
    order.sort_unstable();
    let mut taken: Vec<Option<Built>> = shapes.drain(..).map(Some).collect();
    order.iter().filter_map(|(_, at)| Some((*at, Arc::new(taken.get_mut(*at)?.take()?.shape)))).collect()
}
