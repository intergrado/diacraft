//! The member by which a part of a flowchart (its frame, a lane, a phase) or of a pool (its frame, a lane) tells other programs where its title is (
//! `docs/commands/containers.md`): they take the title's room from it. It shows nothing and holds no words, which the part holds itself.
//!
//! * **It is the file's and not the drawing's**, as the masters are: [`put_on`] makes each part of the copy that is written a group with this one member, and [`take_off`] makes the parts of a drawing
//!   that is read what they were.
//! * **A member that another program changed is that program's** ([`of_ours`]): one with words, a figure or a place of its own stays in the drawing, and its part gets no second one.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Links, MAX_SHAPES_PER_PAGE, RowKey, Shape, ShapeList, ShapeType};

use super::cover::is_of_a_size;
use super::kind::text;
use super::member::{EDGE_ROW, HEADING, Member, STRUCTURE_ROW};
use super::title::Title;
use crate::draw::container::page::Page;
use crate::stencil::swimlane::{FRAME, LANE, PHASE, POOL, ROLE_ROW};
use crate::stencil::{MASTER_SHAPE_ID, plain, text_cell};

/// The number of the member in a master, whose own shape has the one before.
const MEMBER_ID: u32 = MASTER_SHAPE_ID + 1;

/// Where a part is in a document: the place of its page and its place on it.
pub(super) type Place = (usize, usize);

/// The shape of each master of the document that may be DiaCraft's, by the master's `ID`: one of more than DiaCraft makes is another program's, and is asked for no part of it.
fn masters_of(doc: &Document) -> HashMap<u32, &Shape> {
    let mut out = HashMap::new();
    for master in &doc.masters {
        if let Some(shape) = master.shapes.get(0).filter(|shape| is_of_a_size(shape)) {
            out.entry(master.id).or_insert(&**shape);
        }
    }
    out
}

fn held_by<'a>(part: &Shape, masters: &HashMap<u32, &'a Shape>) -> Option<&'a Shape> {
    part.master.and_then(|id| masters.get(&id)).copied()
}

/// Whether the shape, an instance of `held` when that is given, is a part whose title other programs ask for: the frame, a lane or a phase of a flowchart, or the frame or a lane of a pool.
pub(super) fn is_titled(shape: &Shape, held: Option<&Shape>) -> bool {
    let role = text(shape, ROLE_ROW).or_else(|| held.and_then(|held| text(held, ROLE_ROW)));
    matches!(role, Some(FRAME | PHASE | LANE | POOL))
}

/// Whether the shape of a master holds the member, and no other.
pub(super) fn is_on(held: &Shape) -> bool {
    held.children.len() == 1 && Member::all(held, None).all(|member| member.own.id == MEMBER_ID && member.is_bare())
}

/// The title of the shape `id` of the page `page`.
pub(super) fn title_on(doc: &Document, page: u32, id: u32) -> Option<Title> {
    Title::of(&Page::read(doc, page).ok()?, id)
}

/// The title of the shape of a master, alone on a page.
pub(super) fn title_of(held: &Shape) -> Option<Title> {
    let mut doc = Document::new_blank();
    let page = Arc::make_mut(doc.pages.get_mut(0)?);
    page.push_shape(Arc::new(Shape::clone(held)));
    let id = page.id;
    title_on(&doc, id, held.id)
}

/// The titles of the parts on the pages at `pages` that are titled and have no member that says where.
pub(super) fn lacking(doc: &Document, pages: &BTreeSet<usize>) -> BTreeMap<Place, Title> {
    let masters = masters_of(doc);
    let mut out = BTreeMap::new();
    for at in pages {
        let Some(page) = doc.pages.get(*at) else { continue };
        let lacks = |shape: &Shape| {
            let held = held_by(shape, &masters);
            !shape.del
                && matches!(shape.kind, ShapeType::Shape | ShapeType::Group)
                && is_titled(shape, held)
                && !Member::all(shape, held).any(|member| member.is_heading())
        };
        let parts: Vec<(usize, u32)> =
            page.shapes.iter().enumerate().filter(|(_, shape)| lacks(shape)).map(|(place, shape)| (place, shape.id)).collect();
        if parts.is_empty() {
            continue;
        }
        let Ok(read) = Page::read(doc, page.id) else { continue };
        // (Of two shapes of one `ID` the first is read.)
        let titles = parts
            .into_iter()
            .filter(|(place, id)| read.at(*id) == Some(*place))
            .filter_map(|(place, id)| Some(((*at, place), Title::of(&read, id)?)));
        out.extend(titles);
    }
    out
}

/// Gives the master's shape `shape` its member.
pub(super) fn dress(shape: &mut Shape, title: &Title) {
    let member = member_of(MEMBER_ID, shape.id, title, false);
    shape.edit_members(|members| *members = ShapeList::from_vec(vec![Arc::new(member)]));
    shape.kind = ShapeType::Group;
}

/// Takes the member off the master's shape `shape`.
pub(super) fn undress(shape: &mut Shape) {
    shape.edit_members(|members| *members = ShapeList::new());
    shape.kind = ShapeType::Shape;
}

/// The member `id` of the group `group`, whose title is `title`. One that is `named` stands for the member of the group's master.
fn member_of(id: u32, group: u32, title: &Title, named: bool) -> Shape {
    let mut member = Shape::new(id);
    member.kind = ShapeType::Shape;
    member.master_shape = named.then_some(MEMBER_ID);
    if !named {
        Arc::make_mut(&mut member.sheet).links = Links { line: Some(0), fill: Some(0), text: Some(0) };
    }
    place(&mut member, group, title);
    let sheet = Arc::make_mut(&mut member.sheet);
    for (name, value) in [("FillPattern", 0.0), ("LinePattern", 0.0), ("ObjType", 4.0)] {
        sheet.cells.put(name, plain(value));
    }
    set_row(&mut member, STRUCTURE_ROW, text_cell(HEADING));
    set_row(&mut member, EDGE_ROW, text_cell(title.edge()));
    member
}

/// Puts the member of the group `group` where `title` is.
fn place(member: &mut Shape, group: u32, title: &Title) {
    let sheet = Arc::make_mut(&mut member.sheet);
    for (name, cell) in title.cells(group) {
        sheet.cells.put(name, cell);
    }
}

fn set_row(member: &mut Shape, name: &str, cell: Cell) {
    // (The address of a cell of a row is one the sheet takes.)
    let _ = Arc::make_mut(&mut member.sheet).set_cell(&CellAddr::in_row("User", None, RowKey::name(name), "Value"), cell);
}

/// Gives each part of `titles` its member: the one that the drawing's `file` holds for the part, as it holds it while the title is where that says, else a new one. A page that has no room for them
/// gets none.
pub(super) fn put_on(doc: &mut Document, titles: &BTreeMap<Place, Title>, file: Option<&Document>) {
    let named: HashSet<u32> =
        doc.masters.iter().filter(|master| master.shapes.get(0).is_some_and(|held| is_on(held))).map(|master| master.id).collect();
    let mut pages: BTreeMap<usize, Vec<(usize, &Title)>> = BTreeMap::new();
    for ((at, place), title) in titles {
        pages.entry(*at).or_default().push((*place, title));
    }
    for (at, parts) in pages {
        let Some(page) = doc.pages.get_mut(at) else { continue };
        let mut used: HashSet<u32> = HashSet::new();
        let mut count = 0_usize;
        for (shape, _) in page.shapes.walk() {
            used.insert(shape.id);
            count = count.saturating_add(1);
        }
        if count.saturating_add(parts.len()) > MAX_SHAPES_PER_PAGE {
            continue;
        }
        let of_file = file.map(|file| members_in(file, page.id)).unwrap_or_default();
        // The members of the file keep their numbers, and the new ones take those after the highest of all.
        let kept: Vec<Option<(usize, Member<'_>)>> = parts
            .iter()
            .map(|(place, _)| {
                page.shapes.get(*place).and_then(|part| of_file.get(&part.id)).copied().filter(|(_, member)| used.insert(member.own.id))
            })
            .collect();
        let mut highest = used.iter().copied().max().unwrap_or(0);
        let page = Arc::make_mut(page);
        for ((place, title), kept) in parts.into_iter().zip(kept) {
            let Some(part) = page.shapes.get_mut(place) else { continue };
            let is_named = part.master.is_some_and(|id| named.contains(&id));
            let (at, member) = match kept {
                Some((at, member)) => (at, renewed(member, part.id, title, is_named)),
                None => {
                    let Some(id) = highest.checked_add(1) else { break };
                    highest = id;
                    (0, Arc::new(member_of(id, part.id, title, is_named)))
                }
            };
            let part = Arc::make_mut(part);
            let at = at.min(part.children.len());
            if part.insert_member(at, member).is_ok() {
                part.kind = ShapeType::Group;
            }
        }
    }
}

/// The member `was` of a file for the title as it is now: itself while it stands there and follows its group, else the same with the new place.
fn renewed(was: Member<'_>, group: u32, title: &Title, named: bool) -> Arc<Shape> {
    if was.own.master_shape.is_some() != named {
        return Arc::new(member_of(was.own.id, group, title, named));
    }
    if was.follows_its_group() && was.is_at(title) {
        return Arc::clone(was.own);
    }
    let mut member = Shape::clone(was.own);
    place(&mut member, group, title);
    set_row(&mut member, EDGE_ROW, text_cell(title.edge()));
    Arc::new(member)
}

/// The members of DiaCraft's that the page `page` of `file` holds, each with its place among the members of its part, by the `ID` of the part.
fn members_in(file: &Document, page: u32) -> HashMap<u32, (usize, Member<'_>)> {
    let masters = masters_of(file);
    let mut out = HashMap::new();
    for part in file.page(page).into_iter().flat_map(|page| page.shapes.iter()).filter(|part| !part.children.is_empty()) {
        let held = held_by(part, &masters);
        if is_titled(part, held)
            && let Some(found) = Member::all(part, held).enumerate().find(|(_, member)| member.is_bare())
        {
            out.entry(part.id).or_insert(found);
        }
    }
    out
}

/// The members of the document's parts that are DiaCraft's, by their place among the part's members: the one heading of its part, which shows nothing, stands where the title is and is joined to
/// nothing.
pub(super) fn of_ours(doc: &Document) -> BTreeMap<Place, usize> {
    let masters = masters_of(doc);
    let mut out = BTreeMap::new();
    for (at, page) in doc.pages.iter().enumerate() {
        let mut found: Vec<(usize, usize, Member<'_>)> = Vec::new();
        for (place, part) in page.shapes.iter().enumerate().filter(|(_, part)| !part.children.is_empty() && !part.del) {
            let held = held_by(part, &masters);
            if !is_titled(part, held) {
                continue;
            }
            let mut headings = Member::all(part, held).enumerate().filter(|(_, member)| member.is_heading());
            if let (Some((child, member)), None) = (headings.next(), headings.next())
                && member.is_bare()
            {
                found.push((place, child, member));
            }
        }
        if found.is_empty() {
            continue;
        }
        let Ok(read) = Page::read(doc, page.id) else { continue };
        let joined: HashSet<u32> = page.connects.iter().flat_map(|connect| [connect.from_sheet, connect.to_sheet]).collect();
        for (place, child, member) in found {
            let Some(id) = page.shapes.get(place).map(|part| part.id).filter(|id| read.at(*id) == Some(place)) else { continue };
            if !joined.contains(&member.own.id) && Title::of(&read, id).is_some_and(|title| member.is_at(&title)) {
                out.insert((at, place), child);
            }
        }
    }
    out
}

/// Takes the members `found` off their parts, which are single shapes again unless another program put a member of its own in one.
pub(super) fn take_off(doc: &mut Document, found: &BTreeMap<Place, usize>) {
    for ((at, place), child) in found {
        let Some(part) = doc.pages.get_mut(*at).and_then(|page| Arc::make_mut(page).shapes.get_mut(*place)) else { continue };
        let part = Arc::make_mut(part);
        part.remove_member(*child);
        if part.children.is_empty() {
            part.kind = ShapeType::Shape;
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../../../unit-tests/crates/engine/src/draw/container/swimlane/marks/lane_masters/heading/tests.rs"]
mod tests;
