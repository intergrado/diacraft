//! **The head of a shape that draws its title itself, as a VSDX file says it to other programs** (of `docs/commands/file.md`).
//!
//! An entity of the database stencils holds its attributes in a list, as a class holds its members ([`super`]), but it draws the box of its name itself: no part of it can say that it is the heading. So
//! do the components, the nodes and the packages of UML, and the containers of the gallery that no design draws. In the file such a shape is a group with one member more, which has the box of the title
//! and says so. The member has no words, no figure, no fill and no line.
//!
//! * **It is the file's and not the drawing's**: [`put_in`] gives it to the masters and to every shape made from them, and to the containers of the gallery, in the copy that is written, and
//!   [`taken_out`] takes all of them off a drawing that is read. A master has it for all its shapes or for none.
//! * Its place and its size are formulas of the shape's, so it moves with one that another program makes larger.
//! * A shape in the file keeps the member that the file has for it, with its number.
//! * **A member that another program changed is that program's**, and the shapes of its master stay groups in the drawing.
//! * A master keeps its identity, one of an earlier release too. A drawing that is as its file has it is written as it was read.

mod free;
mod head;
mod own_heads;

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Owner, Shape, ShapeRef, ShapeType, TextPart, Value};

use super::super::untouched::is_the_same_drawing;
use super::{EDGE, HEADING, STRUCTURE, word_of};
use crate::draw::{Reader, shape_mut};
use crate::stencil::container::Side;
use free::Free;
use head::{Head, Tall};
use own_heads::OwnHeads;

/// The sections that a member has none of while it shows nothing.
const FIGURE: [&str; 6] = ["Geometry", "Connection", "Control", "Actions", "Property", "Scratch"];

/// The drawing with a member that says where the title is on each shape that draws its title itself, `None` when it has no such shape. `file` is the drawing as its file reads, for a save into that file.
pub(crate) fn put_in(doc: &Document, file: Option<&Document>) -> Option<Document> {
    let mut heads = OwnHeads::of(doc);
    let is_bare = |shape: &Shape| {
        let is_marked = shape.children.iter().any(|member| word_of(&member.sheet, STRUCTURE) == Some(HEADING));
        !shape.del && !is_marked && (shape.kind == ShapeType::Shape) == shape.children.is_empty()
    };
    heads.retain(doc, |shape, _| is_bare(shape));
    heads.loose.retain(|(at, _)| doc.shape(at).is_some_and(|shape| is_bare(shape)));
    if heads.is_empty() || file.is_some_and(|file| is_the_same_drawing(doc, file)) {
        return None;
    }
    let (mut out, reader) = (doc.clone(), Reader::new(doc));
    let filed = file.map(added_members).unwrap_or_default();
    // The member of each master, and the number of the shape it is in.
    let mut given: HashMap<u32, (Arc<Shape>, u32)> = HashMap::new();
    for at in 0..doc.masters.len() {
        let Some(master) = doc.masters.get(at) else { continue };
        let (Some(tall), Some(top)) = (heads.masters.get(&master.id), master.shapes.get(0)) else { continue };
        let id = master.shapes.walk().map(|(shape, _)| shape.id).max()?.checked_add(1)?;
        let held = filed.get(&master.id).copied().filter(|member| member.id == id);
        let head = Head::of(&reader, &ShapeRef::top(Owner::Master(master.id), 0), top.id, (*tall, Side::Top));
        let member = held.filter(|member| head.is_at(member, None)).map_or_else(|| Arc::new(head.member(id, None)), Arc::clone);
        given.insert(master.id, (Arc::clone(&member), top.id));
        dress(Arc::make_mut(Arc::make_mut(out.masters.get_mut(at)?).shapes.get_mut(0)?), member);
    }
    let named: HashMap<u32, u32> = filed.iter().map(|(master, member)| (*master, member.id)).collect();
    let mut free: HashMap<Owner, Free> = HashMap::new();
    let made = heads.made.iter().filter_map(|(at, master)| Some((at, (*heads.masters.get(master)?, Side::Top), given.get(master))));
    for (at, look, by_master) in made.chain(heads.loose.iter().map(|(at, side)| (at, (Tall::Words, *side), None))) {
        let (Owner::Page(page), Some(shape)) = (at.owner, doc.shape(at)) else { continue };
        let free = match free.entry(at.owner) {
            Entry::Occupied(found) => found.into_mut(),
            Entry::Vacant(none) => none.insert(Free::on(doc, file, page, &named)?),
        };
        let head = Head::of(&reader, at, shape.id, look);
        let (named_by, by_master) = (by_master.map(|(held, _)| held.id), by_master.map(|(held, group)| (&**held, *group)));
        let member = match free.held.get(&shape.id).copied().filter(|member| free.used.insert(member.id)) {
            Some(member) if member.master_shape == named_by && head.is_at(member, by_master) => Arc::clone(member),
            Some(member) => Arc::new(head.member(member.id, named_by)),
            None => Arc::new(head.member(free.next()?, named_by)),
        };
        dress(shape_mut(&mut out, page, &at.path)?, member);
    }
    Some(out)
}

/// The drawing without the members that [`put_in`] adds, `None` when it holds none.
pub(crate) fn taken_out(doc: &Document) -> Option<Document> {
    let mut heads = OwnHeads::of(doc);
    let added: HashMap<u32, u32> = added_members(doc).into_iter().map(|(master, member)| (master, member.id)).collect();
    let joined: HashSet<(u32, u32)> =
        doc.pages.iter().flat_map(|page| page.connects.iter().flat_map(|row| [(page.id, row.from_sheet), (page.id, row.to_sheet)])).collect();
    let is_free = |at: &ShapeRef, member: &Shape| !matches!(at.owner, Owner::Page(page) if joined.contains(&(page, member.id)));
    let place = |shape: &Shape| added_in(shape, shape.master.and_then(|master| added.get(&master).copied()));
    let tied: HashSet<u32> = heads
        .made
        .iter()
        .filter(|(at, _)| {
            doc.shape(at).is_some_and(|shape| place(shape).and_then(|n| shape.children.get(n)).is_some_and(|member| !is_free(at, member)))
        })
        .map(|(_, master)| *master)
        .collect();
    heads.masters.retain(|id, _| added.contains_key(id) && !tied.contains(id));
    heads.made.retain(|(_, id)| heads.masters.contains_key(id));
    heads.retain(doc, |shape, top| {
        std::ptr::eq(shape, top) || place(shape).and_then(|n| shape.children.get(n)).is_some_and(|member| shows_nothing(member))
    });
    heads.loose.retain(|(at, _)| {
        let member = doc.shape(at).filter(|shape| shape.children.len() == 1).and_then(|shape| shape.children.get(place(shape)?));
        member.is_some_and(|member| is_free(at, member))
    });
    if heads.is_empty() {
        return None;
    }
    let mut out = doc.clone();
    for at in 0..doc.masters.len() {
        let Some(id) = doc.masters.get(at).filter(|master| heads.masters.contains_key(&master.id)).and_then(|master| added.get(&master.id)) else {
            continue;
        };
        undress(Arc::make_mut(Arc::make_mut(out.masters.get_mut(at)?).shapes.get_mut(0)?), |member| member.id == *id);
    }
    for at in heads.made.iter().map(|(at, _)| at).chain(heads.loose.iter().map(|(at, _)| at)) {
        let (Owner::Page(page), Some(id)) = (at.owner, doc.shape(at).and_then(|shape| Some(shape.children.get(place(shape)?)?.id))) else { continue };
        undress(shape_mut(&mut out, page, &at.path)?, |member| member.id == id);
    }
    Some(out)
}

/// The members that a save gave the masters of the drawing, by the master.
fn added_members(doc: &Document) -> HashMap<u32, &Arc<Shape>> {
    let of = |master: u32| {
        let top = doc.master(master)?.shapes.get(0)?;
        Some((master, top.children.get(added_in(top, None)?)?))
    };
    OwnHeads::of(doc).masters.keys().filter_map(|master| of(*master)).collect()
}

/// The place among the members of `shape` of the one that a save gave it: the one that stands for the member `named` of the master, or one that is as the save makes it.
fn added_in(shape: &Shape, named: Option<u32>) -> Option<usize> {
    let is_it = |member: &Arc<Shape>| named.map_or_else(|| is_ours(member), |id| member.master_shape == Some(id));
    shape.children.iter().position(is_it).filter(|_| shape.kind == ShapeType::Group)
}

/// Gives the shape the member, after its others.
fn dress(shape: &mut Shape, member: Arc<Shape>) {
    shape.push_member(member);
    shape.kind = ShapeType::Group;
}

/// Takes the member off the shape again, which is a single shape where it has no other.
fn undress(shape: &mut Shape, is_it: impl Fn(&Shape) -> bool) {
    if let Some(place) = shape.children.iter().position(|member| is_it(member)) {
        shape.remove_member(place);
    }
    if shape.children.is_empty() {
        shape.kind = ShapeType::Shape;
    }
}

/// Whether the member of a master, or of a shape that has none, is as a save makes it.
fn is_ours(member: &Shape) -> bool {
    let is_empty = |name: &str| member.sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number) == Some(0.0);
    member.master_shape.is_none()
        && word_of(&member.sheet, STRUCTURE) == Some(HEADING)
        && word_of(&member.sheet, EDGE).is_some()
        && is_empty("FillPattern")
        && is_empty("LinePattern")
        && shows_nothing(member)
}

/// Whether the member holds no words, no figure and no member.
fn shows_nothing(member: &Shape) -> bool {
    let has_words =
        member.text.as_ref().is_some_and(|text| text.parts.iter().any(|part| !matches!(part, TextPart::Cp(_) | TextPart::Pp(_) | TextPart::Tp(_))));
    let has_a_figure = member.sheet.sections.iter().any(|section| FIGURE.contains(&section.name.as_str()) && !section.rows.is_empty());
    !member.del && member.children.is_empty() && member.foreign.is_none() && member.master.is_none() && !has_words && !has_a_figure
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/across/list_heads/members/tests.rs"]
mod tests;
