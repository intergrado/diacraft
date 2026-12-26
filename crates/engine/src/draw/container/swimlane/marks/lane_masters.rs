//! The masters of a flowchart with lanes that a file in a format of the reference holds (`docs/commands/containers.md`
//!): each part DiaCraft made is an instance of one, under the name by which other programs know the part.
//!
//! * **They are the file's and not the drawing's.** [`put_in`] puts them into the copy that is written, those its parts need and no other, and [`taken_out`] takes them out of a drawing that is read.
//!   So no list of masters shows one, a drawing saved again has one set, and a file whose last flowchart went has none.
//! * **They change nothing a part shows**: a master holds no cell, row or text that one of its instances lacks (`cover`).
//! * A part that no longer holds all its master holds, as another program may leave it, stays an instance, and its master stays in the drawing.
//! * **A frame, a lane and a phase are groups in the file**, and their masters too: one member of each says where the title is (`heading`).

mod cover;
mod heading;
mod kind;
mod member;
mod title;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, MAX_MASTERS, Master, Page, RowKey, Shape, ShapeList, SharedVec, Value};

use cover::{covers, hold_less_than};
use heading::{Place, is_on};
use kind::{Kind, kinds_on, number_of, value};

use crate::stencil::plain;
use crate::stencil::swimlane::{LANES, ROLE_ROW};

/// The lowest `ID` one of these masters takes: a master a person adds takes the next after the highest the drawing holds, which does not count these.
const LOWEST_ID: u32 = 1_000;

/// The row of a list that names the master of the members a program inserts.
const ITEM_ROW: &str = "msvSDListItemMaster";

/// The drawing with each part of a flowchart with lanes that DiaCraft made an instance of its master and with the member that says where its title is, and the masters. `file` is the drawing as its file reads, when there is one: a master it holds is
/// kept as it holds it, and so is a member, so that a save finds them unchanged. `None` when no page has such a part.
pub(crate) fn put_in(doc: &Document, file: Option<&Document>) -> Option<Document> {
    // The parts of each kind, by the place of their page and their place on it.
    let mut parts: BTreeMap<Kind, Vec<Place>> = BTreeMap::new();
    for (at, page) in doc.pages.iter().enumerate() {
        for (kind, place) in kinds_on(page) {
            parts.entry(kind).or_default().push((at, place));
        }
    }
    if parts.is_empty() {
        return None;
    }
    let titles = heading::lacking(doc, &parts.values().flatten().map(|(page, _)| *page).collect::<BTreeSet<usize>>());
    let mut out = doc.clone();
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
            let shape = out.pages.get_mut(place.0).and_then(|page| Arc::make_mut(page).shapes.get_mut(place.1));
            // (A part that is an instance already is one that another program changed.)
            if let Some(shape) = shape.filter(|shape| shape.master.is_none() && covers(shape, held)) {
                Arc::make_mut(shape).master = Some(master.id);
            }
        }
        names.insert(*kind, master.name_u.as_deref().unwrap_or_default().to_owned());
    }
    heading::put_on(&mut out, &titles, file);
    name_item_masters(&mut out, &parts, &names);
    Some(out)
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
        let Some(shape) = doc.pages.get_mut(*page).and_then(|page| Arc::make_mut(page).shapes.get_mut(*at)) else { continue };
        let Some(name) = kind::item_kind(shape).and_then(|kind| names.get(&kind)) else { continue };
        let formula = format!("USE(\"{}\")", name.replace('"', "\"\""));
        set_item_master(shape, Cell::with_formula(&formula, Some(Value::from_text("254"))));
    }
}

fn set_item_master(shape: &mut Arc<Shape>, cell: Cell) {
    let addr = CellAddr::in_row("User", None, RowKey::name(ITEM_ROW), "Value");
    // (A list that has no such row is a full sheet's: it names no master.)
    let _ = Arc::make_mut(shape).counted_sheet().set_cell(&addr, cell);
}

/// The drawing without the masters and the members that [`put_in`] put into its file, its parts single shapes and instances of none; `None` when the file holds none. A master that a shape needs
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
                Arc::make_mut(shape).master = None;
            }
        }
    }
    let used = used_masters(&out);
    let kept: Vec<Arc<Master>> = out.masters.iter().filter(|master| !ours.contains_key(&master.id) || used.contains(&master.id)).cloned().collect();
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
