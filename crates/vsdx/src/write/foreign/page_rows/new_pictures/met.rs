//! What the walk of a part's shapes meets of their pictures: which of them the file shows already, and which are new to it.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, MAX_SHAPE_DEPTH, Media, Shape, ShapeList};

use super::super::super::held_frames::Said;
use crate::carry::PicturePlace;
use crate::write::from_model::picture_shown::{attrs_of, shown};
use crate::write::trees::patch::{ShapeKey, shape_key};
use crate::write::trees::picture_change::{PictureChange, picture_change};
use crate::write::{R, WriteError};

/// What a shape is given for its picture.
pub(super) enum Wanted {
    /// Nothing: it shows no picture, one that a relationship names, or one that is refused where its element is made.
    Nothing,
    /// The file's element stands, with its row and its part. The shape is written with what the file says of the picture, where the drawing says it in other words.
    Stands(Option<Arc<ForeignData>>),
    /// A row, and a part where the file has none.
    Row,
}

/// The drawing saved, and the drawing that the file was read as: each knows the pictures that stand for its own.
#[derive(Clone, Copy)]
pub(super) struct Drawings<'a> {
    pub(super) doc: &'a Document,
    pub(super) base: &'a Document,
}

/// What the walk of a part's shapes meets of the pictures that no relationship names.
pub(super) struct Met<'a> {
    pub(super) drawings: Drawings<'a>,
    /// Whether the part is a master's, and the page or master's `ID`.
    pub(super) of: (bool, u32),
    pub(super) said: &'a Said,
    /// The shapes that show a picture new to the part, in the order met: not those of `said`, whose picture the file holds.
    pub(super) new: Vec<Arc<Shape>>,
    /// The places of the shapes whose element of the file stands.
    pub(super) standing: Vec<PicturePlace>,
    /// Whether one of those is given what the file says of it.
    pub(super) dressed: bool,
}

impl Met<'_> {
    /// Meets the shapes of `now`, and their members, beside those of `base`.
    pub(super) fn walk(&mut self, base: Option<&ShapeList>, now: &ShapeList, depth: usize) -> R<()> {
        if depth >= MAX_SHAPE_DEPTH {
            return Err(WriteError::Limit("a group is nested deeper than a drawing may hold"));
        }
        let held = keyed(base);
        for shape in now.iter() {
            let matched = held.get(&shape_key(shape)).copied();
            if !self.said.contains_key(&Arc::as_ptr(shape).addr()) {
                match wanted(self.drawings, matched, shape) {
                    Wanted::Nothing => {}
                    Wanted::Stands(file) => {
                        self.standing.push((self.of.0, self.of.1, shape.id));
                        self.dressed |= file.is_some();
                    }
                    Wanted::Row => self.new.push(Arc::clone(shape)),
                }
            }
            if !shape.children.is_empty() {
                self.walk(matched.map(|m| &m.children), &shape.children, depth.saturating_add(1))?;
            }
        }
        Ok(())
    }
}

/// The shapes of `base` by their key; none for a list that has no counterpart (the members of a shape new to the list).
pub(super) fn keyed(base: Option<&ShapeList>) -> HashMap<ShapeKey, &Arc<Shape>> {
    base.map(|list| list.iter().map(|s| (shape_key(s), s)).collect()).unwrap_or_default()
}

/// What `shape` is given: **a row** when it shows a picture that no relationship names, and it is new to the list, or it would be written with another picture than the one that `matched`, its shape in
/// the list of the file, shows there.
pub(super) fn wanted(drawings: Drawings<'_>, matched: Option<&Arc<Shape>>, shape: &Shape) -> Wanted {
    let Some((foreign, media)) =
        shape.foreign.as_ref().filter(|_| shows_new_picture(shape)).and_then(|foreign| Some((foreign, foreign.picture.as_ref()?)))
    else {
        return Wanted::Nothing;
    };
    let Some(was) = matched else { return Wanted::Row };
    // A picture that is written as it is and that the file's element names already is given nothing.
    let as_it_is = Arc::ptr_eq(shown(drawings.doc, media), media);
    let change = picture_change(was.foreign.as_deref(), Some(foreign));
    if as_it_is && change != PictureChange::Exchanged {
        return if change == PictureChange::Same { Wanted::Stands(None) } else { Wanted::Nothing };
    }
    let there = was.foreign.as_deref().map(|file| {
        let mut there = ForeignData::clone(file);
        there.picture = file.picture.as_ref().map(|picture| Arc::clone(shown(drawings.base, picture)));
        there
    });
    match picture_change(there.as_ref(), Some(&written(drawings.doc, foreign, media))) {
        PictureChange::Same => Wanted::Stands(was.foreign.clone()),
        PictureChange::Exchanged => Wanted::Row,
        PictureChange::Refused => Wanted::Nothing,
    }
}

/// What a shape that shows `media` is written with, but for its row: the picture the file shows for it, and the attributes of that one.
pub(super) fn written(doc: &Document, foreign: &ForeignData, media: &Arc<Media>) -> ForeignData {
    let mut written = ForeignData::clone(foreign);
    written.attrs = attrs_of(doc, &foreign.attrs, media);
    written.picture = Some(Arc::clone(shown(doc, media)));
    written
}

/// Whether `shape` shows a picture that no relationship names, and does not say that it is an embedded object or ink.
pub(super) fn shows_new_picture(shape: &Shape) -> bool {
    shape.foreign.as_ref().is_some_and(|foreign| {
        foreign.rel_id.is_none() && foreign.picture.is_some() && !matches!(foreign.attr("ForeignType"), Some("Object" | "Ink"))
    })
}
