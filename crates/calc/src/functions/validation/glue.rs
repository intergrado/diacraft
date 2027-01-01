//! What the shapes of a page are glued to, as `GLUEDSHAPES` and `CONNECTEDSHAPES` read it: the index of a page's `Connect` records, and the
//! shapes a direction names.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, ShapeList, ShapeRef, ShapeType, SheetRef};

use super::{MAX_SET, reference};
use crate::eval::Evaluator;
use crate::eval::values::value::Value;
use crate::propagate::affected::page_of;
use crate::rules::LOOP_ERROR;

/// What a page's `Connect` records say, by the shape each names: built once for a page, charged by the count of the records and of the page's shapes.
#[derive(Default)]
pub(crate) struct GlueIndex {
    /// By the shape glued to (`ToSheet`): each connector (`FromSheet`) and whether its begin is the glued end.
    to: HashMap<u32, Vec<Link>>,
    /// By the connector (`FromSheet`): each shape it is glued to and whether it is at its begin.
    from: HashMap<u32, Vec<Link>>,
    /// The records of any other cell (a pin, a control handle), the derived ones included, by the shape glued to: each shape glued to it and whether its pin is.
    held_to: HashMap<u32, Vec<Link>>,
    /// The same records by the shape that is glued: each shape it is glued to and whether by its pin.
    held_from: HashMap<u32, Vec<Link>>,
    /// The first shape of each `ID`, wherever it is on the page.
    ids: HashMap<u32, ShapeRef>,
}

/// A record as one of its two shapes sees it: the `ID` of the other shape, and what the map it stands in says of it.
type Link = (u32, bool);

impl GlueIndex {
    /// The records a direction of `GLUEDSHAPES` reads for the shape `id`: up to two lists, each with what the flag of a record must say (`None`: either). `line` says that the
    /// shape is one-dimensional: directions 3 to 5 are then its two ends, and for any other shape the glue of pins and handles, to it (4), from it (5) or both (3).
    fn records(&self, id: u32, direction: u32, line: bool) -> [(&[Link], Option<bool>); 2] {
        let none: (&[Link], Option<bool>) = (&[], None);
        match (direction, line) {
            // A connector whose own point the shape's pin is glued to is glued to the shape, by neither of its ends.
            (0, false) => [(links(&self.to, id), None), (links(&self.held_from, id), Some(true))],
            (0, true) => [(links(&self.to, id), None), none],
            // Incoming is glued by its end, outgoing by its begin.
            (1, _) => [(links(&self.to, id), Some(false)), none],
            (2, _) => [(links(&self.to, id), Some(true)), none],
            // The shape at the begin of a connector is the incoming one, the shape at its end the outgoing one.
            (3, true) => [(links(&self.from, id), None), none],
            (4, true) => [(links(&self.from, id), Some(true)), none],
            (_, true) => [(links(&self.from, id), Some(false)), none],
            (3, false) => [(links(&self.held_to, id), None), (links(&self.held_from, id), None)],
            (4, false) => [(links(&self.held_to, id), None), none],
            (_, false) => [(links(&self.held_from, id), None), none],
        }
    }
}

impl Evaluator<'_, '_> {
    /// The index of a page's glue, made on first use. `None` when the budget ran out while it was made.
    fn glue_of(&mut self, page: u32) -> Option<Arc<GlueIndex>> {
        if let Some(known) = self.glue.get(&page) {
            return Some(Arc::clone(known));
        }
        let mut index = GlueIndex::default();
        let doc = self.doc;
        if let Some(p) = doc.page(page) {
            if !self.steps(p.connects.len()) {
                return None;
            }
            for c in p.connects.iter() {
                let name = c.from_cell.as_deref().unwrap_or("");
                let begin = name.starts_with("Begin");
                let (to, from, flag) = if begin || name.starts_with("End") {
                    (&mut index.to, &mut index.from, begin)
                } else if name.is_empty() {
                    continue;
                } else {
                    (&mut index.held_to, &mut index.held_from, name.starts_with("Pin"))
                };
                to.entry(c.to_sheet).or_default().push((c.from_sheet, flag));
                from.entry(c.from_sheet).or_default().push((c.to_sheet, flag));
            }
            // The page's shapes by `ID`, found by a walk with a stack of its own, down to the depth a model holds.
            let owner = Owner::Page(page);
            let mut stack: Vec<(&ShapeList, usize, Vec<u32>)> = vec![(&p.shapes, 0, Vec::new())];
            let mut seen = 0_usize;
            while let Some((list, at, path)) = stack.pop() {
                let Some(shape) = list.get(at) else { continue };
                seen += 1;
                if seen > MAX_SHAPES_PER_PAGE || !self.steps(1) {
                    return None;
                }
                let mut mine = path.clone();
                mine.push(u32::try_from(at).unwrap_or(u32::MAX));
                stack.push((list, at + 1, path));
                if !shape.del {
                    index.ids.entry(shape.id).or_insert_with(|| ShapeRef { owner, path: mine.clone() });
                }
                if !shape.children.is_empty() && mine.len() < MAX_SHAPE_DEPTH {
                    stack.push((&shape.children, 0, mine));
                }
            }
        }
        let index = Arc::new(index);
        self.glue.insert(page, Arc::clone(&index));
        Some(index)
    }

    /// The `ID` of the shape a sheet is.
    fn shape_id(&self, sheet: &SheetRef) -> Option<u32> {
        match sheet {
            SheetRef::Shape(at) => self.res.shape(at).map(|s| s.id),
            _ => None,
        }
    }
}

/// The links a map holds for a shape.
fn links(map: &HashMap<u32, Vec<Link>>, id: u32) -> &[Link] {
    map.get(&id).map_or(&[], Vec::as_slice)
}

/// The shapes a connector or a shape is glued to or by, as `GLUEDSHAPES` says: see [`DEFS`](super::DEFS). Directions 0 to 2 name one-dimensional shapes and 3 to 5
/// two-dimensional ones, each once, and never the shape itself.
pub(super) fn glued(ev: &mut Evaluator<'_, '_>, me: &SheetRef, direction: u32) -> Result<Vec<SheetRef>, Value> {
    let Some(page) = page_of(me) else { return Err(reference()) };
    let Some(id) = ev.shape_id(me) else { return Err(reference()) };
    let Some(index) = ev.glue_of(page) else { return Err(Value::Error(LOOP_ERROR)) };
    let line = ev.has_ends(me);
    let want_1d = direction <= 2;
    let records = index.records(id, direction, line);
    // The records are read again at each call (64 to a step), and each shape they name is a step.
    if !ev.work(records.iter().map(|(list, _)| list.len()).sum()) {
        return Err(Value::Error(LOOP_ERROR));
    }
    let mut out: Vec<SheetRef> = Vec::new();
    let mut seen: HashSet<u32> = HashSet::from([id]);
    for (list, wanted) in records {
        for (other, flag) in list {
            if wanted.is_some_and(|w| w != *flag) || !seen.insert(*other) {
                continue;
            }
            let Some(at) = index.ids.get(other) else { continue };
            // A guide a shape is held to is an aid of the page, and no shape it is glued to.
            if !want_1d && !line && ev.res.shape(at).is_some_and(|shape| shape.kind == ShapeType::Guide) {
                continue;
            }
            let target = SheetRef::Shape(at.clone());
            if ev.has_ends(&target) != want_1d {
                continue;
            }
            if out.len() >= MAX_SET || !ev.steps(1) {
                return Err(Value::Error(LOOP_ERROR));
            }
            out.push(target);
        }
    }
    Ok(out)
}
