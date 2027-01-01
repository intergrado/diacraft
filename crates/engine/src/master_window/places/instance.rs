//! One instance of the master: its group and its members, read and then written.

use diacraft_doc::{CellAddr, CellName, Document, Owner, Shape, ShapeRef, ShapeType, SheetRef};

use super::axis_rule::{NEAR, near, scale_of};
use super::rule::{carried, factor, local_pin, placed, scaled, shift};
use super::{BEGIN_X, BEGIN_Y, CELLS, END_X, END_Y, Held, Member, Places, Writes};
use crate::draw::{Problem, Reader, carry_own_points, drop_scale, ties_to};

/// The cells of the size and the local pin of a group, with the axis of each. The pin of the group on its page is never written.
const BOX: [(&str, usize); 4] = [("Width", 0), ("Height", 1), ("LocPinX", 0), ("LocPinY", 1)];

/// An instance of the master as it stands on its page.
pub(super) struct Instance {
    at: ShapeRef,
    page: u32,
    id: u32,
    /// The group round it, when it is in one, with its size.
    parent: Option<(u32, (f64, f64))>,
    /// `Width` and `Height`.
    size: (f64, f64),
    /// Whether the box of the group holds a formula or a guard of its own, or is locked against being fitted.
    held_box: bool,
    members: Vec<Child>,
}

/// A member of the group that is not deleted.
struct Child {
    at: ShapeRef,
    /// The master shape it stands for, if it is no shape of another master.
    of: Option<u32>,
    now: Member,
}

impl Instance {
    /// The instance at `path` of page `page`, if it is a group with members.
    pub(super) fn read(doc: &Document, page: u32, path: &[u32]) -> Option<Instance> {
        let at = ShapeRef { owner: Owner::Page(page), path: path.to_vec() };
        let shape = doc.shape(&at).filter(|shape| shape.kind == ShapeType::Group && !shape.children.is_empty())?;
        let reader = Reader::new(doc);
        let sheet = SheetRef::Shape(at.clone());
        let parent = parent_of(doc, &reader, &at);
        let parent_id = parent.map_or(0, |(id, _)| id);
        let held_box = reader.number(&sheet, "LockCalcWH") != 0.0
            || ["Width", "Height", "PinX", "PinY"].iter().any(|name| matches!(held(shape, name, parent_id), Some(Held::Formula(..))));
        let members = shape
            .children
            .iter()
            .enumerate()
            .filter(|(_, child)| !child.del)
            .filter_map(|(k, child)| {
                let of = child.master_shape.filter(|_| child.master.is_none());
                Some(Child { at: at.child(u32::try_from(k).ok()?), of, now: Member::of(child, shape.id) })
            })
            .collect();
        let size = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
        Some(Instance { at, page, id: shape.id, parent, size, held_box, members })
    }

    /// Gives the group and its members what the new master's drop gives, as the rule says. → the `ID`s of the shapes written.
    pub(super) fn write(self, doc: &mut Document, places: &Places) -> Result<Vec<u32>, Problem> {
        let factors = (self.factor(places, 0), self.factor(places, 1));
        let shifts = self.shifts(places, factors);
        let size = self.new_size(places, factors);
        let was = self.local_pins(doc);
        let (parent, extent) = self.parent.unwrap_or((0, (0.0, 0.0)));
        let boxed = self.box_writes(doc, was, size);
        let reboxed = !boxed.is_empty();
        boxed.apply(doc, self.page, parent, extent)?;
        let now = if reboxed {
            // A local pin that is a formula comes to its number at the new size.
            let sheet = SheetRef::Shape(self.at.clone());
            drop_scale::recalculate(doc, self.page, ["Width", "Height"].map(|name| (sheet.clone(), CellAddr::direct(name))).to_vec())?;
            self.local_pins(doc)
        } else {
            was
        };
        // What stands for no shape of the master stays where it is on the page, which the frame's new local pin moves it by.
        let moved = (now.0 - was.0, now.1 - was.1);
        let members = self.member_writes(doc, places, factors, shifts, moved, reboxed);
        if members.is_empty() && !reboxed {
            return Ok(Vec::new());
        }
        let mut written = members.shapes(doc);
        written.push(self.id);
        if moved != (0.0, 0.0) {
            carry_own_points(doc, &SheetRef::Shape(self.at.clone()), moved)?;
        }
        members.apply(doc, self.page, self.id, size)?;
        Ok(written)
    }

    /// `LocPinX` and `LocPinY` of the group.
    fn local_pins(&self, doc: &Document) -> (f64, f64) {
        let reader = Reader::new(doc);
        let sheet = SheetRef::Shape(self.at.clone());
        (reader.number(&sheet, "LocPinX"), reader.number(&sheet, "LocPinY"))
    }

    /// The factor the places and sizes of a new drop are taken by along `axis`: what the instance was made larger by, or, in a box of its own, what takes the new drop into it.
    fn factor(&self, places: &Places, axis: usize) -> f64 {
        let (old, new, now) = (along(&places.old.size, axis), along(&places.new.size, axis), pick(self.size, axis));
        let of_group = scale_of(now, old);
        if self.held_box {
            return if new > NEAR { now / new } else { of_group };
        }
        let members = self.members.iter().filter_map(|child| {
            let dropped = places.old.members.get(&child.of?)?;
            Some((length(dropped, axis)?, length(&child.now, axis)?))
        });
        factor(members, of_group)
    }

    /// The shift of the group along each axis: the number most members give for their own place less the old drop's place times the factor, and that
    /// of the longest member where two numbers are as frequent. No shift in a box of its own, and no shift in a group that was not fitted anew.
    fn shifts(&self, places: &Places, factors: (f64, f64)) -> (f64, f64) {
        if self.held_box {
            return (0.0, 0.0);
        }
        (self.shift_along(places, 0, factors.0), self.shift_along(places, 1, factors.1))
    }

    fn shift_along(&self, places: &Places, axis: usize, factor: f64) -> f64 {
        let at = if axis == 0 { 0 } else { 1 };
        let members = self.members.iter().filter_map(|child| {
            let of = child.of?;
            let old = places.old.members.get(&of)?.number(at)?;
            let held = child.now.cell(at)?;
            if matches!(held, Held::Formula(..)) {
                return None;
            }
            let place = held.number() - old * factor;
            let run = length(&child.now, axis).unwrap_or(0.0);
            Some((place, run))
        });
        shift(members)
    }

    /// The size the group takes: the one it has plus the factor times the difference of the two drops' sizes, or the one it has in a box of its own.
    fn new_size(&self, places: &Places, factors: (f64, f64)) -> (f64, f64) {
        if self.held_box {
            return self.size;
        }
        (
            self.size.0 + factors.0 * (along(&places.new.size, 0) - along(&places.old.size, 0)),
            self.size.1 + factors.1 * (along(&places.new.size, 1) - along(&places.old.size, 1)),
        )
    }

    fn member_writes(&self, doc: &Document, places: &Places, factors: (f64, f64), shifts: (f64, f64), moved: (f64, f64), reboxed: bool) -> Writes {
        let mut writes = Writes::default();
        for child in &self.members {
            let to = match child.of {
                Some(of) => match places.new.members.get(&of) {
                    Some(new) => {
                        if self.held_box {
                            scaled(&child.now, new, factors)
                        } else {
                            let old = places.old.members.get(&of);
                            let changed = places.changed.get(&of);
                            placed(&child.now, old, new, factors, shifts, changed)
                        }
                    }
                    None => carried(&child.now, moved),
                },
                None => carried(&child.now, moved),
            };
            for (at, (name, _, _)) in CELLS.iter().enumerate() {
                writes.change(&child.at, name, child.now.cell(at), to.cell(at), reboxed);
            }
        }
        if reboxed {
            // The rows of a member's own geometry that are shares of the group's size keep their numbers, as in a refit.
            let at: Vec<ShapeRef> = self.members.iter().map(|child| child.at.clone()).collect();
            writes.keep(ties_to(doc, self.id, &at).into_iter().filter(|tie| tie.is_in_a_row()));
        }
        writes
    }

    /// The size of the group, and its local pin where that is the middle in a number: the middle stays the middle. The pin is never written.
    fn box_writes(&self, doc: &Document, was: (f64, f64), size: (f64, f64)) -> Writes {
        let mut writes = Writes::default();
        let Some(shape) = doc.shape(&self.at) else { return writes };
        let parent = self.parent.map_or(0, |(id, _)| id);
        for (name, axis) in BOX {
            let Some(now) = held(shape, name, parent).filter(|now| !matches!(now, Held::Formula(..))) else { continue };
            let value = match name {
                "Width" => Some(size.0),
                "Height" => Some(size.1),
                _ => local_pin(pick(was, axis), pick(self.size, axis), pick(size, axis)),
            };
            if let Some(value) = value.filter(|value| !near_exactly(now.number(), *value)) {
                writes.change(&self.at, name, Some(&now), Some(&now.with_number(value)), true);
            }
        }
        writes
    }
}

/// What `shape`, in the group `parent` (0 for none), holds of its own in the cell `name`.
fn held(shape: &Shape, name: &str, parent: u32) -> Option<Held> {
    Held::of(shape.sheet.cells.get(&CellName::new(name)), parent)
}

/// The group round the shape at `at`, with its `Width` and `Height`.
fn parent_of(doc: &Document, reader: &Reader<'_>, at: &ShapeRef) -> Option<(u32, (f64, f64))> {
    let (_, up) = at.path.split_last()?;
    if up.is_empty() {
        return None;
    }
    let parent = ShapeRef { owner: at.owner, path: up.to_vec() };
    let id = doc.shape(&parent)?.id;
    let sheet = SheetRef::Shape(parent);
    Some((id, (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"))))
}

/// The length of a member along `axis`: its size, or how far apart the ends of a line are.
fn length(member: &Member, axis: usize) -> Option<f64> {
    if member.is_line() {
        let (from, to) = if axis == 0 { (BEGIN_X, END_X) } else { (BEGIN_Y, END_Y) };
        return Some((member.number(to)? - member.number(from)?).abs()).filter(|n| !near(*n, 0.0));
    }
    member.number(if axis == 0 { super::WIDTH } else { super::HEIGHT })
}

fn along(pair: &[f64; 2], axis: usize) -> f64 {
    pair.get(axis).copied().unwrap_or(0.0)
}

fn pick(pair: (f64, f64), axis: usize) -> f64 {
    if axis == 0 { pair.0 } else { pair.1 }
}

/// Whether two numbers are one as the engine writes them, not as a file rounds them.
fn near_exactly(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1.0e-9
}
