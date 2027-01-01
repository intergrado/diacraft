//! The places and sizes that an Update gives the members of the instances of a master of several loose shapes, and the box of their groups.
//!
//! A master that is one shape or one group gives its instances members with no place or size of their own, which follow by inheritance. The instance of a master of several loose shapes is a
//! group whose drop gave each member a place and a size of its own, as shares of the group's size ([`crate::stencil`]), so an Update has to write them. The drop of the old
//! and of the new master are made ([`dropped`]); where they differ, each member takes what the new one gives, times the factor the instance was made larger by ([`rule`]), and the box of the
//! group follows about the group's pin, which stays where it is on the page ([`instance`]).

mod axis_rule;
mod dropped;
mod held;
mod instance;
mod member;
mod rule;
mod writes;

use std::collections::{HashMap, HashSet};

use diacraft_doc::{CellName, Document, Master, Shape, ShapeList};

pub(super) use self::axis_rule::{NEAR, near};
pub(super) use self::dropped::Dropped;
use self::held::Held;
use self::instance::Instance;
use self::member::Member;
use self::writes::Writes;
use super::refresh::Located;
use crate::draw::Problem;
use crate::stencil::MAX_LISTED_MEMBERS;

/// The cells a drop gives a member, with the axis of each (0 across, 1 up) and whether it is a length.
const CELLS: [(&str, usize, bool); 8] = [
    ("PinX", 0, false),
    ("PinY", 1, false),
    ("Width", 0, true),
    ("Height", 1, true),
    ("BeginX", 0, false),
    ("BeginY", 1, false),
    ("EndX", 0, false),
    ("EndY", 1, false),
];
const WIDTH: usize = 2;
const HEIGHT: usize = 3;
const BEGIN_X: usize = 4;
const BEGIN_Y: usize = 5;
const END_X: usize = 6;
const END_Y: usize = 7;

/// The cells of a master's shapes that say where they are and how large: an Update that leaves these as they were has nothing to move.
const PLACE_CELLS: [&str; 14] =
    ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "FlipX", "FlipY", "BeginX", "BeginY", "EndX", "EndY", "ResizeMode"];

/// The cells of a master's shape that place it as a whole, which a member has no cell for: a change of one of them counts as a change of the shape's place.
const OTHER_PLACE_CELLS: [&str; 6] = ["LocPinX", "LocPinY", "Angle", "FlipX", "FlipY", "ResizeMode"];

/// What the drops of the old and of the new master give, when an Update moves or sizes a shape of a master of several, and which place cells of each
/// master shape changed on the master's own page.
pub(super) struct Places {
    old: Dropped,
    new: Dropped,
    changed: HashMap<u32, [bool; CELLS.len()]>,
}

/// An instance that was written, and the `ID`s of the shapes written on it.
pub(super) struct Written {
    pub(super) at: Located,
    pub(super) shapes: Vec<u32>,
}

impl Places {
    /// The places the Update of `master` of `doc` with the shapes `shapes`, whose styles are those of `window`, gives: none when no shape of the master moved or changed its size, and none for
    /// a master that was one shape or one group before or after.
    pub(super) fn of(doc: &Document, window: &Document, master: &Master, shapes: &ShapeList) -> Option<Places> {
        let (before, after) = (live(&master.shapes), live(shapes));
        let several = |list: &[&Shape]| (2..=MAX_LISTED_MEMBERS).contains(&list.len());
        if !several(&before) || !several(&after) || !placed_otherwise(&before, &after) {
            return None;
        }
        let changed = changed_cells(&before, &after);
        let mut edited = master.clone();
        edited.edit_shapes(|list| *list = shapes.clone());
        let old = Dropped::of(doc, master)?;
        let new = Dropped::of(window, &edited)?;
        (!same(&old, &new)).then_some(Places { old, new, changed })
    }

    /// How many values an instance is given, at most.
    pub(super) fn values(&self) -> usize {
        self.new.members.len().max(self.old.members.len()).saturating_mul(CELLS.len()).saturating_add(6)
    }

    /// Gives the instances at `found` the places. → each one written.
    pub(super) fn write(&self, doc: &mut Document, found: &[Located]) -> Result<Vec<Written>, Problem> {
        let mut out = Vec::new();
        for at in found {
            let Some(instance) = Instance::read(doc, at.page, &at.path) else { continue };
            let shapes = instance.write(doc, self)?;
            if !shapes.is_empty() {
                out.push(Written { at: at.clone(), shapes });
            }
        }
        Ok(out)
    }
}

/// The shapes of `list` that are not deleted.
fn live(list: &ShapeList) -> Vec<&Shape> {
    list.iter().filter(|shape| !shape.del).map(AsRef::as_ref).collect()
}

/// Whether the shapes of the master are others, or some cell that places or sizes one holds something else.
fn placed_otherwise(before: &[&Shape], after: &[&Shape]) -> bool {
    let ids = |list: &[&Shape]| list.iter().map(|shape| shape.id).collect::<HashSet<u32>>();
    if ids(before) != ids(after) {
        return true;
    }
    after.iter().any(|shape| {
        let Some(was) = before.iter().find(|was| was.id == shape.id) else { return true };
        PLACE_CELLS.iter().any(|name| cell_changed(was, shape, name))
    })
}

/// For each shape of `after`, which of its place cells changed on the master's own page. A new shape has all of them changed; a change of a cell that
/// places a shape as a whole, such as its local pin, its turn, a flip or its resize mode, counts as a change of all its place cells.
fn changed_cells(before: &[&Shape], after: &[&Shape]) -> HashMap<u32, [bool; CELLS.len()]> {
    let mut out = HashMap::with_capacity(after.len());
    for shape in after {
        let mut flags = [true; CELLS.len()];
        if let Some(was) = before.iter().find(|was| was.id == shape.id) {
            flags = [false; CELLS.len()];
            let whole = OTHER_PLACE_CELLS.iter().any(|name| cell_changed(was, shape, name));
            for (at, (name, _, is_length)) in CELLS.iter().enumerate() {
                let changed = cell_changed(was, shape, name) || (whole && !*is_length);
                if let Some(slot) = flags.get_mut(at) {
                    *slot = changed;
                }
            }
        }
        out.insert(shape.id, flags);
    }
    out
}

/// Whether the cell `name` of the master shape `after` holds another formula or number than the same cell of `was`.
fn cell_changed(was: &Shape, after: &Shape, name: &str) -> bool {
    if std::sync::Arc::ptr_eq(&was.sheet, &after.sheet) {
        return false;
    }
    let name = CellName::new(name);
    was.sheet.cells.get(&name) != after.sheet.cells.get(&name)
}

/// Whether the two drops give the same: the same members with the same places and sizes in a box of the same size. A master whose shapes all moved together gives the same drop.
fn same(old: &Dropped, new: &Dropped) -> bool {
    let pairs = |a: &[f64; 2], b: &[f64; 2]| a.iter().zip(b).all(|(a, b)| near(*a, *b));
    pairs(&old.size, &new.size)
        && old.members.len() == new.members.len()
        && new.members.iter().all(|(of, member)| old.members.get(of).is_some_and(|was| same_cells(was, member)))
}

fn same_cells(was: &Member, now: &Member) -> bool {
    was.cells.iter().zip(&now.cells).all(|(was, now)| match (was, now) {
        (None, None) => true,
        (Some(Held::Formula(a, _)), Some(Held::Formula(b, _))) => a.formula == b.formula,
        (Some(a), Some(b)) => std::mem::discriminant(a) == std::mem::discriminant(b) && near(a.number(), b.number()),
        _ => false,
    })
}
