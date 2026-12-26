//! **A picture new to a page part the file has**: one inserted from a file into a drawing saved as a VSDX type, or one that an undo brought back after a save. It is given what a new page's picture is
//! given: **a row of the page part's relationships to a part that holds the picture** (one of the file's that holds its bytes, else one made from the model's bytes, shared: [`Leads::picture`]), and
//! its `ForeignData` names the row and says the `CompressionType` of its type, as the model writer writes it.
//!
//! **A frame of an `.odg` is no other picture for the markup it keeps**: that rides in DiaCraft's own part, as the markup of every shape does. A frame whose object goes into an embedding
//! (`objects.rs`) names the object instead, as on a new page, and one whose object the file holds since an earlier save (`held_frames.rs`) says what the file says. An embedded object that says it
//! is one and names no relationship is left as it is, and refused where its element is made; so is a picture of a master.
//!
//! The shapes a picture is given to are the ones `patch_shapes` makes new: a shape of a list whose key (`ID`, type and master) no shape of the file's list at that place has, and the members of one.
//! Shapes of the page that lead to one part name one row.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{ForeignData, MAX_SHAPE_DEPTH, RawAttrs, Shape, ShapeList};

use super::super::held_frames::Said;
use super::{Lead, Leads};
use crate::write::from_model::picture_shown::attrs_of;
use crate::write::trees::parts::relative_target;
use crate::write::trees::patch::{ShapeKey, shape_key};
use crate::write::{Plan, R, WriteError};

/// What the `ForeignData` of a shape new to a part says there: the place of its row among those made, and its attributes.
struct Given {
    row: usize,
    attrs: RawAttrs,
}

/// What the shapes of a page are given, by the allocation of the shape.
struct Dress {
    given: HashMap<usize, Given>,
    /// The `Id`s of the rows made.
    ids: Vec<String>,
    /// What the file says of the frames whose object it holds.
    said: Arc<Said>,
}

impl Dress {
    /// The `ForeignData` that `shape` is written with instead of its own, which is `is_new` to the part or not.
    fn of(&self, shape: &Arc<Shape>, is_new: bool) -> Option<Arc<ForeignData>> {
        let at = Arc::as_ptr(shape).addr();
        if let Some(said) = self.said.get(&at) {
            return Some(Arc::clone(said));
        }
        let (foreign, Given { row, attrs }) = (shape.foreign.as_ref()?, self.given.get(&at).filter(|_| is_new)?);
        let mut data = ForeignData::clone(foreign);
        data.attrs = attrs.clone();
        data.rel_id = Some(Arc::from(self.ids.get(*row)?.as_str()));
        Some(Arc::new(data))
    }
}

impl Plan<'_> {
    /// `now`, the shapes the page part `part` is patched to from `base`, with each picture new to the part given a row: `None` when there is none (and no walk but one look at each shape).
    /// **The rows' ids are taken in one walk of the part's ids** (`RelsTree::next_ids`): the new pictures are found first, each with its part, and then given their ids, so a page
    /// of many new pictures costs the rows there and the rows made, and not a walk of the part's ids for each.
    pub(in crate::write) fn dress_new_pictures(&mut self, part: &str, base: &ShapeList, now: &ShapeList) -> R<Option<ShapeList>> {
        if !holds_new_picture(now, 0) {
            return Ok(None);
        }
        // A frame whose object the file holds is no new picture, wherever it stands on the page now, and says what the file says of it.
        let said = self.said_by_the_file();
        let mut found: Vec<Arc<Shape>> = Vec::new();
        new_pictures(Some(base), now, &said, &mut found, 0)?;
        if found.is_empty() && said.is_empty() {
            return Ok(None);
        }
        let mut leads: Vec<Lead> = Vec::new();
        let mut places: HashMap<(String, String, bool), usize> = HashMap::new();
        let mut given: HashMap<usize, Given> = HashMap::with_capacity(found.len());
        for shape in &found {
            let Some((lead, attrs)) = self.lead_of_new(shape)? else { continue };
            let next = leads.len();
            let row = *places.entry(lead.key()).or_insert_with(|| {
                leads.push(lead);
                next
            });
            given.insert(Arc::as_ptr(shape).addr(), Given { row, attrs });
        }
        let ids = if leads.is_empty() { Vec::new() } else { self.rels_mut(part)?.next_ids(leads.len()) };
        if ids.len() < leads.len() || ids.iter().any(String::is_empty) {
            return Err(WriteError::Limit("no relationship id was left for a picture new to a page"));
        }
        for (lead, id) in leads.iter().zip(&ids) {
            self.rels_mut(part)?.add(id, &lead.ty, &relative_target(part, &lead.target));
        }
        dressed(Some(base), now, &Dress { given, ids, said }, 0)
    }

    /// Where the row of `shape`, which shows a new picture, leads, and the attributes its `ForeignData` is written with. What it leads to is written when the file lacks it.
    fn lead_of_new(&mut self, shape: &Arc<Shape>) -> R<Option<(Lead, RawAttrs)>> {
        let Some((foreign, media)) = shape.foreign.as_ref().and_then(|foreign| Some((foreign, foreign.picture.as_ref()?))) else { return Ok(None) };
        if shape.ext.get().is_some()
            && let Some(object) = self.object_lead(shape)?
        {
            return Ok(Some((object.lead, object.attrs)));
        }
        let Some(lead) = Leads::picture(self, media)? else { return Err(WriteError::Mismatch("a picture new to a page has no part")) };
        Ok(Some((lead, attrs_of(self.doc, &foreign.attrs, media))))
    }
}

/// The shapes of `base` by their key; none for a list that has no counterpart (the members of a shape new to the list).
fn keyed(base: Option<&ShapeList>) -> HashMap<ShapeKey, &Arc<Shape>> {
    base.map(|list| list.iter().map(|s| (shape_key(s), s)).collect()).unwrap_or_default()
}

/// The shapes of `now` new to the list `base` (and their members) that show a new picture, in the order met: not those of `said`, whose picture the file holds.
fn new_pictures(base: Option<&ShapeList>, now: &ShapeList, said: &Said, found: &mut Vec<Arc<Shape>>, depth: usize) -> R<()> {
    if depth >= MAX_SHAPE_DEPTH {
        return Err(WriteError::Limit("a group is nested deeper than a drawing may hold"));
    }
    let held = keyed(base);
    for shape in now.iter() {
        let matched = held.get(&shape_key(shape)).copied();
        if matched.is_none() && shows_new_picture(shape) && !said.contains_key(&Arc::as_ptr(shape).addr()) {
            found.push(Arc::clone(shape));
        }
        if !shape.children.is_empty() {
            new_pictures(matched.map(|m| &m.children), &shape.children, said, found, depth.saturating_add(1))?;
        }
    }
    Ok(())
}

/// `now` with each shape given what `dress` holds for it; `None` when no shape changed.
fn dressed(base: Option<&ShapeList>, now: &ShapeList, dress: &Dress, depth: usize) -> R<Option<ShapeList>> {
    if depth >= MAX_SHAPE_DEPTH {
        return Err(WriteError::Limit("a group is nested deeper than a drawing may hold"));
    }
    let held = keyed(base);
    let mut out: Vec<Arc<Shape>> = Vec::with_capacity(now.len());
    let mut changed = false;
    for shape in now.iter() {
        let matched = held.get(&shape_key(shape)).copied();
        let mut own = dress.of(shape, matched.is_none()).map(|foreign| {
            let mut copy = Shape::clone(shape);
            copy.foreign = Some(foreign);
            copy
        });
        if !shape.children.is_empty()
            && let Some(members) = dressed(matched.map(|m| &m.children), &shape.children, dress, depth.saturating_add(1))?
        {
            own.get_or_insert_with(|| Shape::clone(shape)).children = members;
        }
        match own {
            Some(own) => {
                changed = true;
                out.push(Arc::new(own));
            }
            None => out.push(Arc::clone(shape)),
        }
    }
    Ok(changed.then(|| ShapeList::from_vec(out)))
}

/// Whether `shape` shows a picture that no relationship names, and does not say that it is an embedded object or ink.
fn shows_new_picture(shape: &Shape) -> bool {
    shape.foreign.as_ref().is_some_and(|foreign| {
        foreign.rel_id.is_none() && foreign.picture.is_some() && !matches!(foreign.attr("ForeignType"), Some("Object" | "Ink"))
    })
}

/// Whether the list, or a member of one, holds a shape with a new picture ([`shows_new_picture`]): one look at each shape, held to the model's depth.
fn holds_new_picture(list: &ShapeList, depth: usize) -> bool {
    depth < MAX_SHAPE_DEPTH && list.iter().any(|shape| shows_new_picture(shape) || holds_new_picture(&shape.children, depth.saturating_add(1)))
}
