//! The members that an instance of a group leaves to its master (item 5): the instance holds no shape for one, and its page shows the master's all the same.
//!
//! **The file holds an element for each**, so that another program draws the whole group, and the group's `group` entry says at which places among its members (`from-master`). The reader reads such an element as any
//! member, so that the box of the group is the one the save measured, notes it in the index and takes its shape out of the drawing ([`take_out`]): the instance still leaves the member to its master. The writer puts the
//! shapes back before anything is made of the drawing ([`put_back`]), so that the comparison with the file, the places of the elements and the entries meet the members the file has.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Member, Owner, Page, Resolver, Shape, ShapeList, ShapeRef};

use crate::index::{PageShapes, ShapeIndex};

/// One member of a group as the file has it.
enum Slot {
    /// A member the group holds, by its place among them.
    Own(usize),
    /// The shape that stands for a member the group leaves to its master.
    OfMaster(Arc<Shape>),
}

/// A shape of a page that stands for a member the group `group` leaves to its master. Two are the same when they are of one group and have one `ID`.
#[derive(Clone, Debug)]
pub(crate) struct LeftToMaster {
    pub group: u32,
    pub id: u32,
    /// The shape, once it is taken out of the drawing or a save has written it.
    pub shape: Option<Arc<Shape>>,
}

/// The shapes of a drawing that stand for members an instance leaves to its master, by the `ID` of the page and of the shape ([`crate::WriteOptions::from_master`]).
pub type FromMaster = Arc<HashSet<(u32, u32)>>;

impl PartialEq for LeftToMaster {
    fn eq(&self, other: &LeftToMaster) -> bool {
        (self.group, self.id) == (other.group, other.id)
    }
}

impl Eq for LeftToMaster {}

/// Takes the shapes that stand for members left to a master out of the drawing just read, and keeps them in its index.
pub(crate) fn take_out(doc: &mut Document, index: &mut ShapeIndex) {
    for (at, entry) in index.pages_mut().iter_mut().enumerate() {
        if entry.left_to_master().is_empty() {
            continue;
        }
        let mut taken = asked_for(entry.left_to_master());
        if let Some(page) = doc.pages.get_mut(at)
            && let Some(shapes) = without(&page.shapes, &mut taken, 1)
        {
            Arc::make_mut(page).shapes = shapes;
        }
        entry.hold_left_to_master(&mut taken);
    }
}

/// Takes the shapes `left` out of `shapes`, a part of the shapes of a page.
pub(crate) fn take_out_of(shapes: &mut ShapeList, left: &[LeftToMaster]) {
    if !left.is_empty()
        && let Some(others) = without(shapes, &mut asked_for(left), 1)
    {
        *shapes = others;
    }
}

/// The shapes `left` by their `ID`, none of them found yet.
fn asked_for(left: &[LeftToMaster]) -> HashMap<u32, Option<Arc<Shape>>> {
    left.iter().map(|left| (left.id, None)).collect()
}

/// `list` without the shapes whose `ID` is in `taken`, at any depth, each put there; `None` when it holds none. The depth is the model's own cap, and a list past it is left as it is.
fn without(list: &ShapeList, taken: &mut HashMap<u32, Option<Arc<Shape>>>, depth: usize) -> Option<ShapeList> {
    let mut out: Vec<Arc<Shape>> = Vec::with_capacity(list.len());
    let mut changed = false;
    for shape in list.iter() {
        if let Some(slot) = taken.get_mut(&shape.id).filter(|slot| slot.is_none()) {
            *slot = Some(Arc::clone(shape));
            changed = true;
            continue;
        }
        let inner =
            if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() { without(&shape.children, taken, depth.saturating_add(1)) } else { None };
        match inner {
            Some(children) => {
                let mut copy = Shape::clone(shape);
                copy.children = children;
                out.push(Arc::new(copy));
                changed = true;
            }
            None => out.push(Arc::clone(shape)),
        }
    }
    changed.then(|| ShapeList::from_vec(out))
}

/// `doc` with the shapes of the file for the members its groups still leave to their masters, each where the page shows it among the members of its group (`None` when that is the drawing as it is), and all the shapes of the
/// drawing that stand for such members: those of the file, and those the caller made (`asked`). A shape the caller's copy of a group holds already is not put again.
pub(crate) fn put_back(doc: &Document, index: Option<&ShapeIndex>, asked: &FromMaster) -> (Option<Document>, FromMaster) {
    let entries = index.into_iter().flat_map(|index| (0..index.pages()).filter_map(|at| index.page(at)));
    let entries: Vec<&PageShapes> = entries.filter(|entry| !entry.left_to_master().is_empty()).collect();
    if entries.is_empty() {
        return (None, Arc::clone(asked));
    }
    let mut marks: HashSet<(u32, u32)> = asked.iter().copied().collect();
    let mut out: Option<Document> = None;
    let resolver = Resolver::new(doc);
    for entry in entries {
        let Some(id) = entry.page_id() else { continue };
        let Some(place) = doc.pages.iter().position(|page| page.id == id) else { continue };
        let Some(page) = doc.pages.get(place) else { continue };
        let left = by_group(entry);
        // The last first, so that a group is changed before the one round it, whose members its own path counts.
        for at in groups_of(page, &left).into_iter().rev() {
            let Some(group) = doc.shape(&at) else { continue };
            let Some(shapes) = left.get(&group.id) else { continue };
            let held: HashSet<u32> = group.children.iter().map(|member| member.id).collect();
            let mut missing: HashMap<u32, Arc<Shape>> = HashMap::new();
            for left in shapes {
                if held.contains(&left.id) {
                    marks.insert((id, left.id));
                } else if let Some(shape) = &left.shape
                    && let Some(of) = shape.master_shape
                {
                    missing.insert(of, Arc::clone(shape));
                }
            }
            let order = if names_no_master(group) && held_group(entry, group.id).is_none_or(names_no_master) {
                members_by_element(entry, group, shapes)
            } else {
                members_with(&resolver, &at, group, &mut missing)
            };
            let put: Vec<(u32, u32)> =
                order.iter().filter_map(|slot| if let Slot::OfMaster(shape) = slot { Some((id, shape.id)) } else { None }).collect();
            if put.is_empty() {
                continue;
            }
            marks.extend(put);
            if let Some(page) = out.get_or_insert_with(|| doc.clone()).pages.get_mut(place)
                && let Some(group) = shape_at(&mut Arc::make_mut(page).shapes, &at.path)
            {
                let own = std::mem::take(&mut group.children);
                let all = order.into_iter().filter_map(|slot| match slot {
                    Slot::Own(at) => own.get(at).cloned(),
                    Slot::OfMaster(shape) => Some(shape),
                });
                group.children = ShapeList::from_vec(all.collect());
            }
        }
    }
    (out, Arc::new(marks))
}

/// The shapes of a file that stand for members left to a master: those the read `fresh` of it gives, and those of the pages that the save which wrote it (`held`) numbered.
pub(crate) fn of_file(fresh: &ShapeIndex, held: &ShapeIndex) -> FromMaster {
    let entries = [fresh, held].into_iter().flat_map(|index| (0..index.pages()).filter_map(|at| index.page(at)));
    let ids = entries.filter_map(|entry| Some((entry.page_id()?, entry)));
    Arc::new(ids.flat_map(|(page, entry)| entry.left_to_master().iter().map(move |left| (page, left.id))).collect())
}

/// The shapes of `page`, as a save wrote it, that stand for members left to a master, by `marks`.
pub(crate) fn of_page(page: &Page, marks: &FromMaster) -> Vec<LeftToMaster> {
    let mut out = Vec::new();
    if !marks.iter().any(|(on, _)| *on == page.id) {
        return out;
    }
    let mut stack: Vec<(&Arc<Shape>, Option<u32>)> = page.shapes.iter().map(|shape| (shape, None)).collect();
    while let Some((shape, group)) = stack.pop() {
        match group.filter(|_| marks.contains(&(page.id, shape.id))) {
            Some(group) => out.push(LeftToMaster { group, id: shape.id, shape: Some(Arc::clone(shape)) }),
            None => stack.extend(shape.children.iter().map(|member| (member, Some(shape.id)))),
        }
    }
    out
}

/// What `entry` holds of each group.
fn by_group(entry: &PageShapes) -> HashMap<u32, Vec<&LeftToMaster>> {
    let mut out: HashMap<u32, Vec<&LeftToMaster>> = HashMap::new();
    for left in entry.left_to_master() {
        out.entry(left.group).or_default().push(left);
    }
    out
}

/// The groups of `page` that `left` has shapes of, each after the group round it.
fn groups_of(page: &Page, left: &HashMap<u32, Vec<&LeftToMaster>>) -> Vec<ShapeRef> {
    let mut out = Vec::new();
    let mut stack: Vec<(&ShapeList, ShapeRef)> = vec![(&page.shapes, ShapeRef { owner: Owner::Page(page.id), path: Vec::new() })];
    while let Some((list, above)) = stack.pop() {
        for (at, shape) in (0u32..).zip(list.iter()) {
            if shape.children.is_empty() && !left.contains_key(&shape.id) {
                continue;
            }
            let here = above.child(at);
            if left.contains_key(&shape.id) {
                out.push(here.clone());
            }
            if here.path.len() < MAX_SHAPE_DEPTH {
                stack.push((&shape.children, here));
            }
        }
    }
    out
}

/// The members of the group `group` at `at`, those it holds in their order, with a shape of `missing` (by the shape of the master it stands for) for each it leaves to its master, where the page shows it.
fn members_with(resolver: &Resolver<'_>, at: &ShapeRef, group: &Shape, missing: &mut HashMap<u32, Arc<Shape>>) -> Vec<Slot> {
    let mut order = Vec::new();
    let mut next = 0usize;
    for member in resolver.effective_members(at).unwrap_or_default() {
        match member {
            // A deleted-member marker is no member, and stays before the member it is before.
            Member::Local(at) => {
                let place = at.path.last().and_then(|place| usize::try_from(*place).ok()).unwrap_or(next);
                order.extend((next..=place).map(Slot::Own));
                next = next.max(place.saturating_add(1));
            }
            Member::Omitted(at) => order.extend(resolver.shape(&at).and_then(|of| missing.remove(&of.id)).map(Slot::OfMaster)),
        }
    }
    order.extend((next..group.children.len()).map(Slot::Own));
    order
}

/// Whether the group is no instance of a master and no member of one: no master shows a member that it holds no shape for.
fn names_no_master(group: &Shape) -> bool {
    group.master.is_none() && group.master_shape.is_none()
}

/// The group `id` of the page that `entry` holds of the file.
fn held_group(entry: &PageShapes, id: u32) -> Option<&Shape> {
    let mut stack: Vec<&Arc<Shape>> = entry.held_page()?.page().shapes.iter().collect();
    while let Some(shape) = stack.pop() {
        if shape.id == id {
            return Some(shape);
        }
        stack.extend(shape.children.iter());
    }
    None
}

/// The members of `group`, which names no master in the drawing and none in the file, with the shapes of `left` where the file has their elements: no page shows them, and a save that did not know of them would leave out
/// what the group's entry says of their elements, so that the next read made members of them.
fn members_by_element(entry: &PageShapes, group: &Shape, left: &[&LeftToMaster]) -> Vec<Slot> {
    let held: HashSet<u32> = group.children.iter().map(|member| member.id).collect();
    let missing = left.iter().filter(|left| !held.contains(&left.id)).filter_map(|left| Some((entry.ordinal(left.id)?, left.shape.as_ref()?)));
    let mut missing: Vec<(u32, &Arc<Shape>)> = missing.collect();
    missing.sort_by_key(|(ordinal, _)| *ordinal);
    let mut missing = missing.into_iter().peekable();
    let mut order = Vec::with_capacity(group.children.len());
    for (at, member) in group.children.iter().enumerate() {
        if let Some(here) = entry.ordinal(member.id) {
            while let Some((_, shape)) = missing.next_if(|(ordinal, _)| *ordinal < here) {
                order.push(Slot::OfMaster(Arc::clone(shape)));
            }
        }
        order.push(Slot::Own(at));
    }
    order.extend(missing.map(|(_, shape)| Slot::OfMaster(Arc::clone(shape))));
    order
}

/// The shape at `path` in `list`, to change it.
fn shape_at<'l>(list: &'l mut ShapeList, path: &[u32]) -> Option<&'l mut Shape> {
    let (first, rest) = path.split_first()?;
    let shape = Arc::make_mut(list.get_mut(usize::try_from(*first).ok()?)?);
    if rest.is_empty() { Some(shape) } else { shape_at(&mut shape.children, rest) }
}
