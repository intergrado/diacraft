//! **The marks of groups that routes go round, given from what the drawing holds.** A group that a connector is glued to is one (`ObjType` 1), and one with a member that is placeable makes
//! its members such (8, item 1). Only DiaCraft's document file holds the mark of a group: a flat `.fodg` has none and a drawing of another program holds none either, so
//! the reader takes it from the connectors and from the members. In a package the glue alone gives no 1: the file holds it, or routing reads the glue. It comes with an 8, so that a glued
//! group stays one obstacle.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Shape, ShapeList, ShapeType};
use diacraft_odg::Form;

use crate::draw::{MEMBERS, PLACEABLE, flags_of, gives_members, glued_on};
use crate::graphpage::cells::put;
use crate::stencil::plain;

/// What the marks of a drawing are taken from: the shapes of each page, by the page's place, that a connector of the page has an end glued to, and whether the file is flat.
pub(crate) struct GroupMarks {
    glued: Vec<HashSet<u32>>,
    flat: bool,
}

impl GroupMarks {
    pub(crate) fn of(doc: &Document, form: Form) -> GroupMarks {
        GroupMarks { glued: doc.pages.iter().map(|page| glued_on(page)).collect(), flat: form == Form::Flat }
    }

    /// Marks the groups among `shapes`, and among their members, that have a member to mark them or, in a flat drawing, that a connector of the page at `page` is glued to. A group that holds an `ObjType` of its own is
    /// left as it is. `shapes` are the shapes of that page, or some of them.
    pub(crate) fn mark(&self, page: usize, shapes: &mut ShapeList) {
        if let Some(glued) = self.glued.get(page) {
            let found = marked(shapes, (glued, self.flat), 1);
            put_at(shapes, found);
        }
    }

    /// Marks the groups of every page of `doc`.
    pub(crate) fn mark_drawing(doc: &mut Document, form: Form) {
        let marks = GroupMarks::of(doc, form);
        for (at, ids) in marks.glued.iter().enumerate() {
            let found = doc.pages.get(at).map_or_else(Vec::new, |page| marked(&page.shapes, (ids, marks.flat), 1));
            if !found.is_empty()
                && let Some(page) = doc.pages.get_mut(at)
            {
                put_at(&mut Arc::make_mut(page).shapes, found);
            }
        }
    }
}

/// The shapes of `list` that take a mark or hold one that does, each with its place, marked. The depth is the model's own, which the reader holds a file to.
fn marked(list: &ShapeList, (glued, flat): (&HashSet<u32>, bool), depth: usize) -> Vec<(usize, Arc<Shape>)> {
    let mut out = Vec::new();
    for (at, shape) in list.iter().enumerate() {
        let members = if depth < MAX_SHAPE_DEPTH { marked(&shape.children, (glued, flat), depth.saturating_add(1)) } else { Vec::new() };
        // Members first: a group above sees what those below took.
        let mut next = (!members.is_empty()).then(|| {
            let mut shape = Shape::clone(shape);
            put_at(&mut shape.children, members);
            shape
        });
        let mark = mark_of(next.as_ref().unwrap_or(shape), (glued, flat));
        if mark != 0 {
            let shape = next.get_or_insert_with(|| Shape::clone(shape));
            put(Arc::make_mut(&mut shape.sheet), "ObjType", plain(f64::from(mark)));
        }
        if let Some(shape) = next {
            out.push((at, Arc::new(shape)));
        }
    }
    out
}

/// The `ObjType` a group that holds none takes: 8 when a member of it is placeable, by its flags or its glue, or a group of placeable members; 1 with it when the group is `glued` to, and in a `flat`
/// drawing without it too; 0 for any other shape.
fn mark_of(shape: &Shape, (glued, flat): (&HashSet<u32>, bool)) -> u8 {
    if shape.kind != ShapeType::Group || shape.sheet.cell("ObjType").is_some() {
        return 0;
    }
    let of_members = if shape.children.iter().any(|member| gives_its_group_8(member, glued)) { MEMBERS } else { 0 };
    let of_glue = if glued.contains(&shape.id) && (flat || of_members != 0) { PLACEABLE } else { 0 };
    of_glue | of_members
}

/// Whether the member `shape` gives the group that holds it the mark 8, by the `ObjType` it holds and the glue of its page (`glued`).
pub(crate) fn gives_its_group_8(shape: &Shape, glued: &HashSet<u32>) -> bool {
    let flags = shape.sheet.cell("ObjType").and_then(|cell| cell.value.as_ref()?.number()).unwrap_or(0.0);
    let is_line = ["BeginX", "EndX"].iter().all(|name| shape.sheet.cell(name).is_some());
    let glued_box = glued.contains(&shape.id) && shape.kind != ShapeType::Guide && !is_line;
    !shape.del && gives_members(flags_of(flags), glued_box)
}

/// Puts each of `shapes` at its place in `list`.
fn put_at(list: &mut ShapeList, shapes: Vec<(usize, Arc<Shape>)>) {
    for (at, shape) in shapes {
        if let Some(slot) = list.get_mut(at) {
            *slot = shape;
        }
    }
}
