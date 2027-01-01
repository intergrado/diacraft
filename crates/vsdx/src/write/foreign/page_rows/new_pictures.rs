//! **A picture new to a page or master part the file has**: one inserted from a file into a drawing saved as a VSDX type, one put in the place of another (Change Picture), or one that an undo brought
//! back after a save. It is given what a new page's picture is
//! given: **a row of the page part's relationships to a part that holds the picture** (one of the file's that holds its bytes, else one made from the model's bytes, shared: [`Leads::picture`]), and
//! its `ForeignData` names the row and says the `CompressionType` of its type, as the model writer writes it.
//!
//! **A frame of an `.odg` is no other picture for the markup it keeps**: that rides in DiaCraft's own part, as the markup of every shape does. A frame whose object goes into an embedding
//! (`objects.rs`) names the object instead, as on a new page, and one whose object the file holds since an earlier save (`held_frames.rs`) says what the file says. An embedded object that says it
//! is one and names no relationship is left as it is, and refused where its element is made.
//!
//! **What is held against the file's picture is the picture the shape would be written with** ([`wanted`]): for an SVG or WebP picture the PNG that stands for it, a bitmap of the PNG compression. A
//! shape whose picture the file shows so is given what the file says: its element, its row and its part stand. One whose PNG is another by now, as that of a picture made larger is, is given a row.
//!
//! The shapes a picture is given to are the ones `patch_shapes` makes new (a shape of a list whose key, `ID`, type and master, no shape of the file's list at that place has, and the members of one)
//! and those it keeps whose picture is another one than the file's (`picture_change`). Shapes of a part that lead to one part name one row.

mod met;

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{ForeignData, MAX_SHAPE_DEPTH, Shape, ShapeList};

use self::met::{Drawings, Met, Wanted, keyed, shows_new_picture, wanted, written};
use super::super::held_frames::Said;
use super::{Lead, Leads};
use crate::write::trees::parts::relative_target;
use crate::write::trees::patch::shape_key;
use crate::write::{Plan, R, WriteError};

/// What the `ForeignData` of a shape new to a part says there: the place of its row among those made, and the data it is written with but for that row.
struct Given {
    row: usize,
    data: ForeignData,
}

/// What the shapes of a page are given, by the allocation of the shape.
struct Dress<'a> {
    drawings: Drawings<'a>,
    given: HashMap<usize, Given>,
    /// The `Id`s of the rows made.
    ids: Vec<String>,
    /// What the file says of the frames whose object it holds.
    said: Arc<Said>,
}

impl Dress<'_> {
    /// The `ForeignData` that `shape`, which stands where the file has `matched`, is written with instead of its own, when it wants a row or the file holds its picture ([`wanted`]) or its frame's object.
    fn of(&self, matched: Option<&Arc<Shape>>, shape: &Arc<Shape>) -> Option<Arc<ForeignData>> {
        let at = Arc::as_ptr(shape).addr();
        if let Some(said) = self.said.get(&at) {
            return Some(Arc::clone(said));
        }
        match wanted(self.drawings, matched, shape) {
            Wanted::Row => {}
            Wanted::Stands(file) => return file,
            Wanted::Nothing => return None,
        }
        let Given { row, data } = self.given.get(&at)?;
        let mut data = data.clone();
        data.rel_id = Some(Arc::from(self.ids.get(*row)?.as_str()));
        Some(Arc::new(data))
    }
}

impl Plan<'_> {
    /// `now`, the shapes the part `part` of the page or master `of` (whether it is a master, and its `ID`) is patched to from `base`, with each picture new to the part given a row: `None` when there
    /// is none (and no walk but one look at each shape).
    /// **The rows' ids are taken in one walk of the part's ids** (`RelsTree::next_ids`): the new pictures are found first, each with its part, and then given their ids, so a page
    /// of many new pictures costs the rows there and the rows made, and not a walk of the part's ids for each.
    pub(in crate::write) fn dress_new_pictures(&mut self, part: &str, of: (bool, u32), base: &ShapeList, now: &ShapeList) -> R<Option<ShapeList>> {
        if !holds_new_picture(now, 0) {
            return Ok(None);
        }
        // A frame whose object the file holds is no new picture, wherever it stands on the page now, and says what the file says of it.
        let said = self.said_by_the_file();
        let drawings = Drawings { doc: self.doc, base: self.base };
        let mut met = Met { drawings, of, said: &said, new: Vec::new(), standing: Vec::new(), dressed: false };
        met.walk(Some(base), now, 0)?;
        let Met { new: found, standing, dressed: some, .. } = met;
        self.new_rows.standing.extend(standing);
        if found.is_empty() && said.is_empty() && !some {
            return Ok(None);
        }
        let mut leads: Vec<Lead> = Vec::new();
        let mut places: HashMap<(String, String, bool), usize> = HashMap::new();
        let mut given: HashMap<usize, Given> = HashMap::with_capacity(found.len());
        for shape in &found {
            let Some((lead, data)) = self.lead_of_new(shape)? else { continue };
            let next = leads.len();
            let row = *places.entry(lead.key()).or_insert_with(|| {
                leads.push(lead);
                next
            });
            given.insert(Arc::as_ptr(shape).addr(), Given { row, data });
        }
        let ids = if leads.is_empty() { Vec::new() } else { self.rels_mut(part)?.next_ids(leads.len()) };
        if ids.len() < leads.len() || ids.iter().any(String::is_empty) {
            return Err(WriteError::Limit("no relationship id was left for a picture new to a page"));
        }
        for (lead, id) in leads.iter().zip(&ids) {
            self.rels_mut(part)?.add(id, &lead.ty, &relative_target(part, &lead.target));
        }
        dressed(Some(base), now, &Dress { drawings, given, ids, said }, 0)
    }

    /// Where the row of `shape`, which shows a new picture, leads, and the `ForeignData` it is written with but for the row. What it leads to is written when the file lacks it.
    fn lead_of_new(&mut self, shape: &Arc<Shape>) -> R<Option<(Lead, ForeignData)>> {
        let Some((foreign, media)) = shape.foreign.as_ref().and_then(|foreign| Some((foreign, foreign.picture.as_ref()?))) else { return Ok(None) };
        if shape.ext.get().is_some()
            && let Some(object) = self.object_lead(shape)?
        {
            return Ok(Some((object.lead, ForeignData { attrs: object.attrs, ..ForeignData::clone(foreign) })));
        }
        let Some(lead) = Leads::picture(self, media)? else { return Err(WriteError::Mismatch("a picture new to a page has no part")) };
        Ok(Some((lead, written(self.doc, foreign, media))))
    }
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
        let mut own = dress.of(matched, shape).map(|foreign| {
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

/// Whether the list, or a member of one, holds a shape with a new picture ([`shows_new_picture`]): one look at each shape, held to the model's depth.
fn holds_new_picture(list: &ShapeList, depth: usize) -> bool {
    depth < MAX_SHAPE_DEPTH && list.iter().any(|shape| shows_new_picture(shape) || holds_new_picture(&shape.children, depth.saturating_add(1)))
}
