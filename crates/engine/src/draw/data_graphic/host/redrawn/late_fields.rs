//! A field that a shape gets, or loses, once it has its data graphic: the items that show it are drawn, or go, in the step of the edit.
//!
//! [`follow_fields`] runs after an edit, on the copy the edit made, whatever the edit was. It compares the copy with the drawing before it: only a shape that named its data graphic before
//! the edit, and whose items read other rows of its Shape Data now, is drawn again. A change of a value alone reads the same rows, and the members follow it by their own formulas.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, Section, SectionKey, Shape, ShapeList, ShapeRef};

use super::super::super::definition::{self, Definition, Item, ItemType, OperandKind};
use super::super::super::page::{self, Definitions};
use super::super::super::{bar_styles, settings};
use super::super::{braced, field_named, locked};
use super::{Had, draw_again};
use crate::draw::fields;
use crate::draw::page_index::unshared;
use crate::draw::shapedata::{self, Field};
use crate::session::Followed;

/// A shape of the page before the edit and after it, each with its place.
struct Pair<'a> {
    was: (ShapeRef, &'a Shape),
    now: (ShapeRef, &'a Shape),
    /// The master the shape after the edit takes its cells from: its own, or that of the instance it is a part of.
    master: Option<u32>,
}

/// Draws again the data graphics of the shapes that the edit from `before` to `after` gave a field one of their items shows, or took one from. New ids are above what `floor`
/// gives for the page. A shape on a locked layer, and one that holds an item a person locked, stays as it is. Where the drawing cannot be made, the graphics stay as they were and the
/// answer says why: the edit of the data is not lost for them.
pub(crate) fn follow_fields(after: &mut Document, before: &Document, floor: &dyn Fn(u32) -> u32) -> Followed {
    let mut followed = Followed::default();
    if !after.masters.iter().any(|m| definition::is_definition(m)) {
        return followed;
    }
    let remade = remade_masters(after, before);
    let pages: Vec<u32> = after.pages.iter().map(|p| p.id).collect();
    for page_id in pages {
        let (ids, had) = concerned(after, before, page_id, &remade);
        let mut hosts = Vec::new();
        keep_free(after, page_id, &ids, &mut hosts);
        if hosts.is_empty() {
            continue;
        }
        let was = after.clone();
        match draw_again(after, page_id, &hosts, &had, floor(page_id)) {
            Ok(highest) => followed.ids.push((page_id, highest)),
            Err(problem) => {
                *after = was;
                followed.notes.push(format!(
                    crate::said!("The data graphics were not drawn again for the fields of their shapes: {problem}"),
                    problem = problem.message
                ));
            }
        }
    }
    followed
}

/// The masters of the drawing that the edit changed, the data graphics aside: an instance takes the Shape Data of its master.
fn remade_masters(after: &Document, before: &Document) -> HashSet<u32> {
    if after.masters.is_same_list_as(&before.masters) {
        return HashSet::new();
    }
    let was: HashMap<u32, _> = before.masters.iter().map(|m| (m.id, m)).collect();
    let changed = after.masters.iter().filter(|m| was.get(&m.id).is_some_and(|old| !Arc::ptr_eq(old, m)));
    changed.filter(|m| !definition::is_definition(m)).map(|m| m.id).collect()
}

/// The shapes of a page whose data graphic reads other rows of their Shape Data than before the edit, in document order, and the data each had when its items were drawn. A page the edit did
/// not write costs a look, and one it wrote a look at each shape it wrote.
fn concerned(after: &Document, before: &Document, page_id: u32, remade: &HashSet<u32>) -> (Vec<u32>, Had) {
    let (mut found, mut data) = (Vec::new(), Had::new());
    let (Some(now), Some(was)) = (after.page(page_id), before.page(page_id)) else { return (found, data) };
    if remade.is_empty() && now.shapes.is_same_list_as(&was.shapes) {
        return (found, data);
    }
    let known = Definitions::of(after.masters.iter());
    let mut read: HashMap<u32, Option<Definition>> = HashMap::new();
    let root = ShapeRef { owner: Owner::Page(page_id), path: Vec::new() };
    let mut stack = pairs((&was.shapes, &root), (&now.shapes, &root), None, !remade.is_empty());
    let mut visits = 0_usize;
    while let Some(pair) = stack.pop() {
        visits += 1;
        if visits > MAX_SHAPES_PER_PAGE {
            break;
        }
        let ((was_at, was), (now_at, now)) = (&pair.was, &pair.now);
        // A shape that got its graphic in this edit was drawn with the fields it has.
        if page::is_host(was)
            && page::is_host(now)
            && (pair.master.is_some_and(|m| remade.contains(&m)) || !same_rows(data_of(was), data_of(now)))
            && let Some(master) = known.named_by(now)
            && let Some(definition) = read.entry(master.id).or_insert_with(|| definition::read(master))
            // A shape with more data than is read has no graphic drawn on it either, and the edit is not refused for it.
            && let (Ok(had), Ok(has)) = (shapedata::read_at(before, was_at), shapedata::read_at(after, now_at))
            && rows_read(definition, &had.fields) != rows_read(definition, &has.fields)
        {
            found.push(now.id);
            // Items that the edit itself drew were drawn for the data the shape has now.
            if items_of(before, was) == items_of(after, now) {
                data.insert(now.id, had.fields);
            }
        }
        if now_at.path.len() < MAX_SHAPE_DEPTH && !now.children.is_empty() {
            stack.extend(pairs((&was.children, was_at), (&now.children, now_at), pair.master, !remade.is_empty()));
        }
    }
    (found, data)
}

/// The `ID`s of the items of its data graphic that a shape holds.
fn items_of(doc: &Document, shape: &Shape) -> Vec<u32> {
    shape.children.iter().filter(|c| page::is_member(doc, c)).map(|c| c.id).collect()
}

/// The shapes that two lists of one page hold under one `ID`, the last first: those the edit wrote, or every one with `all`. `master` is the master of the instance that holds the lists.
fn pairs<'a>(was: (&'a ShapeList, &ShapeRef), now: (&'a ShapeList, &ShapeRef), master: Option<u32>, all: bool) -> Vec<Pair<'a>> {
    let place = |at: &ShapeRef, index: usize| u32::try_from(index).ok().map(|index| at.child(index));
    let mut old: HashMap<u32, (usize, &'a Arc<Shape>)> = HashMap::new();
    for (index, shape) in unshared(was.0, (!all).then_some(now.0)) {
        old.entry(shape.id).or_insert((index, shape));
    }
    let mut found: Vec<Pair<'a>> = unshared(now.0, (!all).then_some(was.0))
        .into_iter()
        .filter_map(|(index, shape)| {
            let &(held, before) = old.get(&shape.id).filter(|(_, before)| all || !Arc::ptr_eq(before, shape))?;
            let master = if shape.master_shape.is_some() { shape.master.or(master) } else { shape.master };
            Some(Pair { was: (place(was.1, held)?, before), now: (place(now.1, index)?, shape), master })
        })
        .collect();
    found.reverse();
    found
}

fn data_of(shape: &Shape) -> Option<&Arc<Section>> {
    shape.sheet.section(&SectionKey::new("Property", None))
}

/// Whether two sections of Shape Data hold the same rows under the same labels in the same order, whatever their values: a change of values alone, which most edits of data are, is told
/// without reading what the rows inherit.
fn same_rows(was: Option<&Arc<Section>>, now: Option<&Arc<Section>>) -> bool {
    match (was, now) {
        (None, None) => true,
        (Some(was), Some(now)) => {
            Arc::ptr_eq(was, now)
                || (was.del == now.del
                    && was.rows.len() == now.rows.len()
                    && was.rows.iter().zip(now.rows.iter()).all(|(a, b)| {
                        Arc::ptr_eq(a, b)
                            || (a.name == b.name
                                && a.del == b.del
                                && ["Label", "SortKey"].iter().all(|cell| a.cells.get(*cell) == b.cells.get(*cell)))
                    }))
        }
        _ => false,
    }
}

/// The row of `listed` that each text of the items reads, in their order: the item's field, the further values of a data bar and the operands of an icon set. `None` for a field that is not
/// there, and nothing for an expression.
fn rows_read<'f>(definition: &Definition, listed: &'f [Field]) -> Vec<Option<&'f str>> {
    let row = |label: &str| field_named(listed, label).filter(|f| fields::writable(&f.row)).map(|f| f.row.as_str());
    definition.items.iter().flat_map(labels).map(|label| row(&label)).collect()
}

/// The labels of the fields an item reads.
fn labels(item: &Item) -> Vec<String> {
    let mut texts: Vec<&str> = vec![&item.field];
    let captions = ["Field 2", "Field 3", "Field 4", "Field 5"];
    if item.kind == ItemType::DataBar && bar_styles::takes_fields(&item.style) {
        texts.extend(captions.iter().filter_map(|caption| settings::text(item, caption)));
    }
    let mut labels: Vec<String> = texts.into_iter().filter_map(braced).map(str::to_owned).collect();
    let operands = item.rules.iter().flat_map(|rule| [&rule.first, &rule.second]).flatten().filter(|o| o.kind == OperandKind::Field);
    labels.extend(operands.map(|o| braced(&o.text).unwrap_or_else(|| o.text.trim()).to_owned()));
    labels
}

/// Adds to `free` the shapes among `ids` that may be drawn on, in their order: neither one of them nor an item it holds is on a locked layer, that of data graphics aside, and no
/// item of it is locked against deletion. All are asked at once, and only where one is refused each half by itself.
fn keep_free(doc: &Document, page_id: u32, ids: &[u32], free: &mut Vec<u32>) {
    if ids.is_empty() {
        return;
    }
    if locked::unlocked_hosts(doc, page_id, ids).is_ok() && locked::refuse_locked_items(doc, page_id, ids).is_ok() {
        free.extend(ids);
    } else if ids.len() > 1 {
        let (first, rest) = ids.split_at(ids.len() / 2);
        keep_free(doc, page_id, first, free);
        keep_free(doc, page_id, rest, free);
    }
}
