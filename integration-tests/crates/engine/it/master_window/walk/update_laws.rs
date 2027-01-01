//! The laws of an Update: the master becomes what its window shows, and every instance follows it in the members it has and in what it
//! does not hold itself (and -6).

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::{Document, Owner, ShapeList};

use super::reads::{Look, look_of, same_num, single_top_shape_id};

/// A shape of an instance that stands for a shape of its master, as both were before an Update. `top` is the instance itself.
struct Standing {
    page: u32,
    id: u32,
    master_shape: u32,
    top: bool,
    look: Look,
    master_look: Look,
}

/// Every shape of every page that stands for a shape of the master `master_id`.
fn standing_looks(doc: &Document, master_id: u32) -> Vec<Standing> {
    let top = single_top_shape_id(doc, master_id);
    let mut out = Vec::new();
    for (page, id, instance) in instances(doc, master_id) {
        let held = top.and_then(|top| standing(doc, master_id, (page, id, top), true));
        out.extend(held);
        for (member, stands_for) in members(instance) {
            out.extend(standing(doc, master_id, (page, member, stands_for), false));
        }
    }
    out
}

/// What an Update of `master_id` must leave: `window` is the master window as it was, `was` and `now` the drawing or stencil before and
/// after it.
pub(super) fn check_update(seed: u64, step: usize, master_id: u32, window: &Document, was: &Document, now: &Document) {
    check_written(seed, step, master_id, window, now);
    check_members(seed, step, master_id, now);
    check_looks(seed, step, master_id, &standing_looks(was, master_id), now);
    check_places(seed, step, master_id, was, now);
}

/// The shapes of the master are the shapes of its window, with their `ID`s, sizes, places, fills and words.
fn check_written(seed: u64, step: usize, master_id: u32, window: &Document, owner: &Document) {
    let page = window.pages.get(0).unwrap_or_else(|| panic!("seed {seed} step {step} law 3: a master window with no page"));
    let master = owner.masters.iter().find(|m| m.id == master_id);
    let master = master.unwrap_or_else(|| panic!("seed {seed} step {step} law 3: the updated master {master_id} is not there"));
    let shown = looks_by_id(window, Owner::Page(page.id), &page.shapes);
    let held = looks_by_id(owner, Owner::Master(master_id), &master.shapes);
    let (shown_ids, held_ids): (Vec<&u32>, Vec<&u32>) = (shown.keys().collect(), held.keys().collect());
    assert_eq!(held_ids, shown_ids, "seed {seed} step {step} law 3: master {master_id} does not hold the shapes of its window");
    for (id, look) in &shown {
        let Some(written) = held.get(id) else { continue };
        let same = same_num(look.width, written.width)
            && same_num(look.height, written.height)
            && same_num(look.x, written.x)
            && same_num(look.y, written.y)
            && same_num(look.fill, written.fill)
            && look.words == written.words;
        assert!(same, "seed {seed} step {step} law 3: shape {id} of master {master_id} is {written:?}, its window showed {look:?}");
    }
}

/// Each instance has a member for each shape of the master below its one shape, or for each of its several shapes, and no other.
fn check_members(seed: u64, step: usize, master_id: u32, owner: &Document) {
    let Some(master) = owner.masters.iter().find(|m| m.id == master_id) else {
        return;
    };
    let wanted: BTreeSet<u32> = match single_top_shape_id(owner, master_id) {
        Some(_) => master.shapes.iter().filter(|shape| !shape.del).flat_map(|top| below(&top.children)).collect(),
        None => below(&master.shapes).into_iter().collect(),
    };
    for (page, id, instance) in instances(owner, master_id) {
        let held: BTreeSet<u32> = members(instance).into_iter().map(|(_, stands_for)| stands_for).collect();
        assert_eq!(held, wanted, "seed {seed} step {step} law 3: the members of instance {id} on page {page} of master {master_id}");
    }
}

/// What an instance does not hold itself follows the master; what it holds stays. A member's size and place are its own after a drop,
/// so of a member only the fill and the words are looked at.
fn check_looks(seed: u64, step: usize, master_id: u32, before: &[Standing], owner: &Document) {
    for was in before {
        let Some(master_at) = owner.find_shape(Owner::Master(master_id), was.master_shape) else {
            assert!(!was.top, "seed {seed} step {step} law 3: the one shape {} of master {master_id} went with the update", was.master_shape);
            continue;
        };
        let place = format!("seed {seed} step {step} law 3: master {master_id} page {} shape {} (for {})", was.page, was.id, was.master_shape);
        let at = owner.find_shape(Owner::Page(was.page), was.id).unwrap_or_else(|| panic!("{place}: gone after the update"));
        let (now, master_now) = (look_of(owner, &at), look_of(owner, &master_at));
        if was.top {
            check_number(&place, "width", (was.look.width, was.master_look.width), (now.width, master_now.width));
            check_number(&place, "height", (was.look.height, was.master_look.height), (now.height, master_now.height));
        }
        check_number(&place, "fill", (was.look.fill, was.master_look.fill), (now.fill, master_now.fill));
        let followed = was.look.words == was.master_look.words;
        let wanted = if followed { &master_now.words } else { &was.look.words };
        assert_eq!(&now.words, wanted, "{place}: words, followed the master before: {followed}");
    }
}

/// Places and sizes that no instance holds itself follow the master. A member of an instance of one shape or one group holds none, so in
/// an instance of its master's size it stands where the master's shape stands. A member of an instance of several loose shapes has them as
/// shares of the group's box, and takes the shares of a new drop.
fn check_places(seed: u64, step: usize, master_id: u32, was: &Document, now: &Document) {
    match (single_top_shape_id(was, master_id), single_top_shape_id(now, master_id)) {
        (Some(top), Some(_)) => check_group_places(seed, step, master_id, top, was, now),
        (None, None) => check_loose_places(seed, step, master_id, was, now),
        _ => {}
    }
}

fn check_group_places(seed: u64, step: usize, master_id: u32, top: u32, was: &Document, now: &Document) {
    let Some(master_top) = master_shape_look(was, master_id, top) else {
        return;
    };
    for (page, id, shapes) in instances(was, master_id) {
        let followed = page_look(was, page, id).is_some_and(|i| same_num(i.width, master_top.width) && same_num(i.height, master_top.height));
        for (member, stands_for) in members(shapes).into_iter().filter(|_| followed) {
            let (Some(held), Some(wanted)) = (page_look(now, page, member), master_shape_look(now, master_id, stands_for)) else {
                continue;
            };
            let same = same_num(held.width, wanted.width)
                && same_num(held.height, wanted.height)
                && same_num(held.x, wanted.x)
                && same_num(held.y, wanted.y);
            assert!(same, "seed {seed} step {step} law 3: member {member} on page {page} of master {master_id} is {held:?}, its shape {wanted:?}");
        }
    }
}

fn check_loose_places(seed: u64, step: usize, master_id: u32, was: &Document, now: &Document) {
    let (Some(old_box), Some(new_box)) = (joint_box(was, master_id), joint_box(now, master_id)) else {
        return;
    };
    for (page, id, shapes) in instances(was, master_id) {
        let (Some(group), Some(group_now)) = (page_look(was, page, id), page_look(now, page, id)) else {
            continue;
        };
        let (Some(before), Some(after)) = (scale(&group, old_box), scale(&group_now, new_box)) else {
            continue;
        };
        let place = format!("seed {seed} step {step} law 3: master {master_id} instance {id} on page {page}");
        assert!(
            near(before[0], after[0]) && near(before[1], after[1]),
            "{place}: the box of the group was {before:?} times the master's, now {after:?}"
        );
        for shape in shapes.iter().filter(|shape| !shape.del && shape.master.is_none()) {
            let Some(stands_for) = shape.master_shape else {
                continue;
            };
            let old = page_look(was, page, shape.id).zip(master_shape_look(was, master_id, stands_for));
            let new = page_look(now, page, shape.id).zip(master_shape_look(now, master_id, stands_for));
            if let (Some((held, master)), Some((held_now, master_now))) = (old, new) {
                check_shares(&format!("{place} member {}", shape.id), (&held, &master, old_box, before), (&held_now, &master_now, new_box, after));
            }
        }
    }
}

/// Each of width, height, place across and place up and down that was that of a drop is that of a new drop.
fn check_shares(place: &str, before: (&Look, &Look, [f64; 4], [f64; 2]), after: (&Look, &Look, [f64; 4], [f64; 2])) {
    let shares = |(held, master, frame, scale): (&Look, &Look, [f64; 4], [f64; 2])| {
        [
            (held.width, master.width.map(|w| w * scale[0])),
            (held.height, master.height.map(|h| h * scale[1])),
            (held.x, master.x.map(|x| (x - frame[0]) * scale[0])),
            (held.y, master.y.map(|y| (y - frame[1]) * scale[1])),
        ]
    };
    for (name, (old, new)) in ["width", "height", "PinX", "PinY"].into_iter().zip(shares(before).into_iter().zip(shares(after))) {
        let dropped = old.0.zip(old.1).is_some_and(|(held, wanted)| near(held, wanted));
        let follows = new.0.zip(new.1).is_some_and(|(held, wanted)| near(held, wanted));
        assert!(!dropped || follows, "{place}: {name} was that of its drop, {old:?}, and is not that of a new drop: {new:?}");
    }
}

/// The box round the shapes of a master, as left, bottom, width and height; each shape is pinned in its middle.
fn joint_box(doc: &Document, master_id: u32) -> Option<[f64; 4]> {
    let master = doc.masters.iter().find(|m| m.id == master_id)?;
    let mut edges: Option<[f64; 4]> = None;
    for shape in master.shapes.iter().filter(|shape| !shape.del) {
        let look = master_shape_look(doc, master_id, shape.id)?;
        let (x, y, half_width, half_height) = (look.x?, look.y?, look.width? / 2.0, look.height? / 2.0);
        let own = [x - half_width, y - half_height, x + half_width, y + half_height];
        edges = Some(edges.map_or(own, |all| [all[0].min(own[0]), all[1].min(own[1]), all[2].max(own[2]), all[3].max(own[3])]));
    }
    edges.map(|[left, bottom, right, top]| [left, bottom, right - left, top - bottom])
}

/// How many times the box of its master an instance's group is, across and up.
fn scale(group: &Look, frame: [f64; 4]) -> Option<[f64; 2]> {
    (frame[2] > 0.0 && frame[3] > 0.0).then_some([group.width? / frame[2], group.height? / frame[3]])
}

/// Two places or sizes that are at most a thousandth of an inch apart are the same.
fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 0.001
}

fn page_look(doc: &Document, page: u32, id: u32) -> Option<Look> {
    doc.find_shape(Owner::Page(page), id).map(|at| look_of(doc, &at))
}

fn master_shape_look(doc: &Document, master_id: u32, id: u32) -> Option<Look> {
    doc.find_shape(Owner::Master(master_id), id).map(|at| look_of(doc, &at))
}

/// `before` and `after` are the instance's value and the master's.
fn check_number(place: &str, name: &str, before: (Option<f64>, Option<f64>), after: (Option<f64>, Option<f64>)) {
    let followed = same_num(before.0, before.1);
    let wanted = if followed { after.1 } else { before.0 };
    assert!(same_num(after.0, wanted), "{place}: {name} is {:?}, wanted {wanted:?}, followed the master before: {followed}", after.0);
}

fn standing(doc: &Document, master_id: u32, (page, id, master_shape): (u32, u32, u32), top: bool) -> Option<Standing> {
    let (look, master_look) = (page_look(doc, page, id)?, master_shape_look(doc, master_id, master_shape)?);
    Some(Standing { page, id, master_shape, top, look, master_look })
}

/// The instances of `master_id` on all pages, nested ones too: page, `ID` and members.
fn instances(doc: &Document, master_id: u32) -> Vec<(u32, u32, &ShapeList)> {
    fn find<'a>(page: u32, shapes: &'a ShapeList, master_id: u32, out: &mut Vec<(u32, u32, &'a ShapeList)>) {
        for shape in shapes.iter().filter(|shape| !shape.del) {
            if shape.master == Some(master_id) {
                out.push((page, shape.id, &shape.children));
            }
            find(page, &shape.children, master_id, out);
        }
    }
    let mut out = Vec::new();
    for page in doc.pages.iter() {
        find(page.id, &page.shapes, master_id, &mut out);
    }
    out
}

/// The members below an instance that stand for a shape of its master: `ID` and master shape. A shape with a master of its own stands
/// for nothing of this one, and nothing inside it is looked at.
fn members(shapes: &ShapeList) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    for shape in shapes.iter().filter(|shape| !shape.del && shape.master.is_none()) {
        out.extend(shape.master_shape.map(|stands_for| (shape.id, stands_for)));
        out.extend(members(&shape.children));
    }
    out
}

/// The `ID`s of the shapes of a master and of what they hold, those with a master of their own left out.
fn below(shapes: &ShapeList) -> Vec<u32> {
    let mut out = Vec::new();
    for shape in shapes.iter().filter(|shape| !shape.del && shape.master.is_none()) {
        out.push(shape.id);
        out.extend(below(&shape.children));
    }
    out
}

fn looks_by_id(doc: &Document, owner: Owner, shapes: &ShapeList) -> BTreeMap<u32, Look> {
    let mut out = BTreeMap::new();
    for shape in shapes.iter().filter(|shape| !shape.del) {
        if let Some(at) = doc.find_shape(owner, shape.id) {
            out.insert(shape.id, look_of(doc, &at));
        }
        out.extend(looks_by_id(doc, owner, &shape.children));
    }
    out
}
