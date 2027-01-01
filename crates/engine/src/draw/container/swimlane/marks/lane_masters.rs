//! The masters of a flowchart with lanes that a file in a format of the reference holds (`docs/commands/containers.md`
//!): each part DiaCraft made is an instance of one, under the name by which other programs know the part.
//!
//! * **They are the file's and not the drawing's.** [`put_in`] puts them into the copy that is written, those its parts need and no other, and [`taken_out`] takes them out of a drawing that is read.
//!   So no list of masters shows one, a drawing saved again has one set, and a file whose last flowchart went has none.
//! * **They change nothing a part shows**: a master holds no cell, row or text that one of its instances lacks (`cover`).
//! * **In the file a part names no style of its own** where its master's shape names the same, and it names it again when the file is read (`links`).
//! * A part that no longer holds all its master holds, as another program may leave it, stays an instance, and its master stays in the drawing, without the member. Such a part says by its master what
//!   it is, and a save finds it by that.
//! * **A frame, a lane and a phase are groups in the file**, those of a pool too, and so are their masters: one member of each says where the title is (`heading`).

mod cover;
mod heading;
mod kind;
mod links;
mod member;
mod title;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Links, MAX_MASTERS, Master, Page, RowKey, Shape, ShapeList, SharedVec, Value};

use cover::{covers, hold_less_than};
use heading::{Place, is_on, is_titled, title_of};
use kind::{Kind, kinds_on, number_of, value};

use crate::stencil::plain;
use crate::stencil::swimlane::{LANES, ROLE_ROW};

/// The lowest `ID` one of these masters takes: a master a person adds takes the next after the highest the drawing holds, which does not count these.
const LOWEST_ID: u32 = 1_000;

/// The row of a list that names the master of the members a program inserts.
const ITEM_ROW: &str = "msvSDListItemMaster";

/// Whether the master is one of these.
pub(crate) fn is_one(master: &Master) -> bool {
    number_of(master).is_some()
}

/// The drawing with each part of a flowchart with lanes that DiaCraft made an instance of its master and with the member that says where its title is, and the masters. `file` is the drawing as its file reads, when there is one: a master it holds is
/// kept as it holds it, and so is a member, so that a save finds them unchanged. `as_read` says that the save changes nothing in the drawing as `file` reads: a part that `file` holds as an instance
/// then names the styles that it names there. `None` when no page has such a part.
pub(crate) fn put_in(doc: &Document, file: Option<&Document>, as_read: bool) -> Option<Document> {
    // The parts of each kind, by the place of their page and their place on it.
    let mut parts: BTreeMap<Kind, Vec<Place>> = BTreeMap::new();
    let ours = shapes_of_ours(doc);
    for (at, page) in doc.pages.iter().enumerate() {
        for (kind, place) in kinds_on(page, &ours) {
            parts.entry(kind).or_default().push((at, place));
        }
    }
    if parts.is_empty() {
        return None;
    }
    let titles = heading::lacking(doc, &parts.values().flatten().map(|(page, _)| *page).collect::<BTreeSet<usize>>());
    let filed = file.filter(|_| as_read).map(links::of_instances).unwrap_or_default();
    let mut out = doc.clone();
    dress_masters(&mut out, file);
    let mut names: HashMap<Kind, String> = HashMap::new();
    for (kind, places) in &parts {
        let mut instances: Vec<(&Shape, bool)> = places
            .iter()
            .filter_map(|place| Some((&**doc.pages.get(place.0)?.shapes.get(place.1)?, titles.contains_key(place))))
            .filter(|(part, _)| part.master.is_none())
            .collect();
        // (A frame of an early build keeps no room for a title: beside one that does, it is an instance of none.)
        let titled = instances.iter().any(|(_, titled)| *titled);
        instances.retain(|(_, one)| *one == titled);
        let instances: Vec<&Shape> = instances.into_iter().map(|(part, _)| part).collect();
        let Some(master) = master_for(*kind, &instances, titled, &out, file) else { continue };
        if out.master(master.id).is_none() {
            // (A drawing at the most masters it may hold takes no more: its parts are then instances of none.)
            if out.masters.len() >= MAX_MASTERS {
                break;
            }
            out.masters.push(Arc::clone(&master));
        }
        let Some(held) = master.shapes.get(0) else { continue };
        let bears = is_on(held);
        for place in places.iter().filter(|place| !bears || titles.contains_key(place)) {
            make_instance(&mut out, *place, master.id, held, &filed);
        }
        names.insert(*kind, master.name_u.as_deref().unwrap_or_default().to_owned());
    }
    heading::put_on(&mut out, &titles, file);
    name_item_masters(&mut out, &parts, &names);
    Some(out)
}

/// The shape of each master of the document that is one of these, by the master's `ID`.
fn shapes_of_ours(doc: &Document) -> HashMap<u32, &Shape> {
    let ours = doc.masters.iter().filter(|master| number_of(master).is_some());
    ours.filter_map(|master| Some((master.id, &**master.shapes.get(0)?))).collect()
}

/// Gives each of these masters that stayed in the drawing with a part ([`taken_out`]) its member again: the master as `file` holds it, when that is this one with the member, else a new member.
fn dress_masters(doc: &mut Document, file: Option<&Document>) {
    for at in 0..doc.masters.len() {
        let Some(master) = doc.masters.get(at).filter(|master| number_of(master).is_some()) else { continue };
        let Some(held) = master.shapes.get(0).filter(|held| held.children.is_empty() && is_titled(held, None)) else { continue };
        let filed = file.and_then(|file| file.master(master.id)).filter(|filed| undressed(filed).is_some_and(|bare| bare == **master));
        let dressed = match (filed, title_of(held)) {
            (Some(filed), _) => Arc::clone(filed),
            (None, Some(title)) => {
                let mut dressed = Master::clone(master);
                let Some(shape) = dressed.shapes.get_mut(0) else { continue };
                heading::dress(Arc::make_mut(shape), &title);
                Arc::new(dressed)
            }
            (None, None) => continue,
        };
        if let Some(master) = doc.masters.get_mut(at) {
            *master = dressed;
        }
    }
}

/// The master without the member, `None` for one that has none.
fn undressed(master: &Master) -> Option<Master> {
    master.shapes.get(0).filter(|held| is_on(held))?;
    let mut bare = Master::clone(master);
    heading::undress(Arc::make_mut(bare.shapes.get_mut(0)?));
    Some(bare)
}

/// Makes the part at `place` an instance of the master `master`, whose shape is `held`, when the part holds all that the shape holds. It names no style that the shape names too, unless `filed`,
/// the links that the file's instances have for a save that changes nothing, has its own.
fn make_instance(doc: &mut Document, place: Place, master: u32, held: &Shape, filed: &HashMap<(u32, u32), Links>) {
    let Some(page) = doc.pages.get_mut(place.0) else { return };
    let page = Arc::make_mut(page);
    let page_id = page.id;
    // (A part that is an instance already is one that another program changed.)
    let Some(shape) = page.shapes.get_mut(place.1).filter(|shape| shape.master.is_none() && covers(shape, held)) else { return };
    let shape = Arc::make_mut(shape);
    shape.master = Some(master);
    links::leave_to_master(shape, held);
    if let Some(filed) = filed.get(&(page_id, shape.id)) {
        links::set(shape, *filed);
    }
}

/// The master of the kind `kind` for the parts `instances`: the one the drawing holds, else the one its file holds, with what every instance holds, else a new one. It has the member that says
/// where a title is when the parts are `titled`: a file's master of an earlier build is made again under its number.
fn master_for(kind: Kind, instances: &[&Shape], titled: bool, doc: &Document, file: Option<&Document>) -> Option<Arc<Master>> {
    let of_kind = |doc: &Document| doc.masters.iter().find(|master| number_of(master) == Some(kind.number())).cloned();
    if let Some(held) = of_kind(doc) {
        return Some(held);
    }
    let taken: HashSet<u32> = doc.masters.iter().map(|master| master.id).collect();
    let fitted = |mut shape: Shape| {
        instances.iter().for_each(|part| hold_less_than(&mut shape, part));
        shape
    };
    let new_shape = || {
        let mut shape = kind.shape(crate::stencil::Units::of_drawing(Some(doc)))?;
        if !titled {
            heading::undress(&mut shape);
        }
        Some(shape)
    };
    if let Some(held) = file.and_then(of_kind).filter(|held| !taken.contains(&held.id)) {
        let was = held.shapes.get(0)?;
        let shape = fitted(if is_on(was) == titled { Shape::clone(was) } else { new_shape()? });
        if **was == shape {
            return Some(held);
        }
        return Some(Arc::new(Master { shapes: ShapeList::from_vec(vec![Arc::new(shape)]), ..Master::clone(&held) }));
    }
    let shape = fitted(new_shape()?);
    let of_file = file.into_iter().flat_map(|file| file.masters.iter()).map(|master| master.id);
    let id = taken.iter().copied().chain(of_file).max().unwrap_or(0).checked_add(1)?.max(LOWEST_ID);
    // A name that another master of the drawing has, or one of the file of another kind, is followed by a number, as the reference writes one.
    let named = |master: &Arc<Master>| [&master.name_u, &master.name].into_iter().flatten().any(|name| name.trim().eq_ignore_ascii_case(kind.name()));
    let named_in_file = file.into_iter().flat_map(|file| file.masters.iter()).filter(|master| number_of(master) != Some(kind.number())).any(named);
    let name = if doc.masters.iter().any(named) || named_in_file { format!("{}.{id}", kind.name()) } else { kind.name().to_owned() };
    Some(Arc::new(kind.master(id, &name, shape)))
}

/// Names the lanes' master in each list of lanes of a flowchart that is no pool, so that a lane another program inserts is made from it.
fn name_item_masters(doc: &mut Document, parts: &BTreeMap<Kind, Vec<Place>>, names: &HashMap<Kind, String>) {
    for (page, at) in parts.get(&Kind::LaneList).into_iter().flatten() {
        let Some(list) = doc.pages.get(*page).and_then(|page| page.shapes.get(*at)) else { continue };
        let held = list.master.and_then(|id| doc.master(id)).filter(|master| number_of(master).is_some()).and_then(|master| master.shapes.get(0));
        let held = held.map(|held| &**held);
        let Some(name) = kind::item_kind(list, held).and_then(|kind| names.get(&kind)) else { continue };
        let formula = format!("USE(\"{}\")", name.replace('"', "\"\""));
        // (One that names it already may have another value, as another program wrote it.)
        let names_it = |shape: &Shape| kind::cell(shape, ITEM_ROW).and_then(|cell| cell.formula.text()).map(|text| text == formula);
        if list.master.is_some() && names_it(list).or_else(|| names_it(held?)) == Some(true) {
            continue;
        }
        let Some(shape) = doc.pages.get_mut(*page).and_then(|page| Arc::make_mut(page).shapes.get_mut(*at)) else { continue };
        set_item_master(shape, Cell::with_formula(&formula, Some(Value::from_text("254"))));
    }
}

fn set_item_master(shape: &mut Arc<Shape>, cell: Cell) {
    let addr = CellAddr::in_row("User", None, RowKey::name(ITEM_ROW), "Value");
    // (A list that has no such row is a full sheet's: it names no master.)
    let _ = Arc::make_mut(shape).counted_sheet().set_cell(&addr, cell);
}

/// The drawing without the masters and the members that [`put_in`] put into its file, its parts single shapes and instances of none, which name the styles their masters' shapes named; `None` when the file holds none. A master that a shape needs
/// stays, with that shape its instance, and so does a member that another program changed.
pub(crate) fn taken_out(doc: &Document) -> Option<Document> {
    let ours: HashMap<u32, Arc<Master>> =
        doc.masters.iter().filter(|master| number_of(master).is_some()).map(|master| (master.id, Arc::clone(master))).collect();
    let members = heading::of_ours(doc);
    if ours.is_empty() && members.is_empty() {
        return None;
    }
    let mut out = doc.clone();
    heading::take_off(&mut out, &members);
    for at in 0..doc.pages.len() {
        let places = doc.pages.get(at).map(|page| parted(page, &ours, |place| members.contains_key(&(at, place)))).unwrap_or_default();
        let Some(page) = out.pages.get_mut(at).filter(|_| !places.is_empty()) else { continue };
        let page = Arc::make_mut(page);
        for place in places {
            if let Some(shape) = page.shapes.get_mut(place) {
                let shape = Arc::make_mut(shape);
                if let Some(held) = shape.master.and_then(|id| ours.get(&id)).and_then(|master| master.shapes.get(0)) {
                    links::take_from_master(shape, held);
                }
                shape.master = None;
            }
        }
    }
    let used = used_masters(&out);
    let named = masters_of_members(&out);
    let kept: Vec<Arc<Master>> = out
        .masters
        .iter()
        .filter(|master| !ours.contains_key(&master.id) || used.contains(&master.id))
        .map(|master| {
            // The member of a master that stays goes too, unless a member that another program changed stands for it.
            let bare =
                Some(master).filter(|master| ours.contains_key(&master.id) && !named.contains(&master.id)).and_then(|master| undressed(master));
            bare.map_or_else(|| Arc::clone(master), Arc::new)
        })
        .collect();
    let gone: HashSet<String> = ours
        .values()
        .filter(|master| !used.contains(&master.id))
        .filter_map(|master| master.name_u.as_deref())
        .map(|name| format!("USE(\"{name}\")"))
        .collect();
    out.masters = SharedVec::from_vec(kept);
    forget_item_masters(&mut out, &gone);
    Some(out)
}

/// The places on the page of the parts that hold all that their master, one of `ours`, holds: where the master has the member that says where the title is, those whose own is `taken` off them.
fn parted(page: &Page, ours: &HashMap<u32, Arc<Master>>, taken: impl Fn(usize) -> bool) -> Vec<usize> {
    let is_free = |at: usize, shape: &Shape| {
        let held = shape.master.and_then(|id| ours.get(&id)).and_then(|master| master.shapes.get(0));
        value(shape, ROLE_ROW).is_some() && held.is_some_and(|held| (!is_on(held) || taken(at)) && covers(shape, held))
    };
    page.shapes.iter().enumerate().filter(|(at, shape)| is_free(*at, shape)).map(|(at, _)| at).collect()
}

/// The masters that some shape of the drawing, or of a master of it, is an instance of.
fn used_masters(doc: &Document) -> HashSet<u32> {
    let lists = doc.pages.iter().map(|page| &page.shapes).chain(doc.masters.iter().map(|master| &master.shapes));
    lists.flat_map(|list| list.walk()).filter_map(|(shape, _)| shape.master).collect()
}

/// The masters of the shapes of the pages with a member that stands for one of the master's.
fn masters_of_members(doc: &Document) -> HashSet<u32> {
    let shapes = doc.pages.iter().flat_map(|page| page.shapes.walk()).map(|(shape, _)| shape);
    shapes.filter(|shape| shape.children.iter().any(|member| member.master_shape.is_some())).filter_map(|shape| shape.master).collect()
}

/// Takes the names of the masters that went, `gone` as formulas, out of the lists that name them.
fn forget_item_masters(doc: &mut Document, gone: &HashSet<String>) {
    let names_one = |shape: &Shape| {
        kind::text(shape, ROLE_ROW) == Some(LANES)
            && kind::cell(shape, ITEM_ROW).and_then(|cell| cell.formula.text()).is_some_and(|formula| gone.contains(formula))
    };
    for at in 0..doc.pages.len() {
        let Some(places) = doc
            .pages
            .get(at)
            .map(|page| page.shapes.iter().enumerate().filter(|(_, shape)| names_one(shape)).map(|(at, _)| at).collect::<Vec<usize>>())
        else {
            continue;
        };
        let Some(page) = doc.pages.get_mut(at).filter(|_| !places.is_empty()) else { continue };
        for place in places {
            if let Some(shape) = Arc::make_mut(page).shapes.get_mut(place) {
                set_item_master(shape, plain(0.0));
            }
        }
    }
}
