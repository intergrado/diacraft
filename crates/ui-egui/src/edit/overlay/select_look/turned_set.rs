//! The one box round a selection with a member of a turned or flipped group in it: turned as the shape selected first lies on the page, with
//! the shapes a stretch of it names and the shapes its rotation handle turns.

use std::collections::HashSet;

use diacraft_engine::draw::left_alone;

use crate::edit::geom::{self, Basis, P};
use crate::edit::scene::{Item, Kind, Scene};

/// How near, in degrees, a shape's angle must be to the box's or a quarter turn from it to lie along the box or square to it.
const SQUARE: f64 = 1.0e-6;

/// How the box of such a selection lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::edit) struct TurnedFrame {
    /// The angle of the box on the page, in degrees counterclockwise: that of the shape selected first.
    pub degrees: f64,
    /// Whether every shape in the box lies along it or square to it, so that a side handle can size in one direction.
    pub aligned: bool,
}

/// The selection as its one box has it, read from the scene.
pub(in crate::edit) struct TurnedSet {
    pub frame: TurnedFrame,
    /// The joint box in its own axes: its lower-left corner on the page, its axes, its width and height.
    pub basis: Basis,
    /// The shapes that are in the box, a shape named with a group it is in left to the group.
    pub ids: Vec<u32>,
    /// The shapes the rotation handle turns: a member stands for its outermost group where a shape outside that group is turned with it.
    pub turners: Vec<u32>,
    /// Whether some shape of the box has sizing and rotation handles.
    pub handled: bool,
    /// Whether some shape the handle turns has handles and can turn, and whether some has no lock against turning.
    pub rotates: bool,
    pub unlocked: bool,
    /// Whether a stretch would resize some shape of the box.
    pub stretches: bool,
}

impl TurnedSet {
    /// The box of the shapes `items`, the one selected first first: `None` where no shape of them is in a turned or flipped group, or the box is not a number.
    pub(in crate::edit) fn of(scene: &Scene, items: &[&Item]) -> Option<TurnedSet> {
        if !items.iter().any(|item| item.in_turned_group) {
            return None;
        }
        let counted = counted(scene, items);
        crate::work::count(|w| w.frame_takes += counted.len());
        let first = counted.first()?;
        let degrees = geom::normal_degrees(page_degrees(first));
        let aligned = counted.iter().filter(|item| item.kind != Kind::Connector).all(|item| {
            let off = (page_degrees(item) - degrees).rem_euclid(90.0);
            off < SQUARE || 90.0 - off < SQUARE
        });
        let basis = joint_basis(&counted, degrees)?;
        let turners = turners(scene, &counted);
        Some(TurnedSet {
            frame: TurnedFrame { degrees, aligned },
            basis,
            handled: counted.iter().any(|item| !item.no_obj_handles),
            rotates: turners.iter().any(|item| !item.rotate_locked && !item.no_obj_handles),
            unlocked: turners.iter().any(|item| !item.rotate_locked),
            stretches: counted.iter().any(|item| !left_alone(item.kind == Kind::Connector, item.size_locks)),
            ids: counted.iter().map(|item| item.id).collect(),
            turners: turners.iter().map(|item| item.id).collect(),
        })
    }
}

/// How far the shape lies turned on the page, in degrees counterclockwise.
fn page_degrees(item: &Item) -> f64 {
    item.groups_turn.page(item.degrees)
}

/// `items` with each shape that is inside another of them left to that one, in their order.
fn counted<'a>(scene: &'a Scene, items: &[&'a Item]) -> Vec<&'a Item> {
    let selected: HashSet<u32> = items.iter().map(|item| item.id).collect();
    let mut seen = HashSet::new();
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let mut stands = *item;
        let mut at = *item;
        // A chain of parents is as long as the groups nest, which the scene read to a fixed depth.
        while let Some(parent) = at.parent.and_then(|id| scene.get(id)) {
            if selected.contains(&parent.id) {
                stands = parent;
            }
            at = parent;
        }
        if seen.insert(stands.id) {
            out.push(stands);
        }
    }
    out
}

/// The joint box of `items` in axes turned by `degrees`, a connector counting by its two ends.
fn joint_basis(items: &[&Item], degrees: f64) -> Option<Basis> {
    let points: Vec<P> = items.iter().flat_map(|item| super::joint_points(item)).map(|p| geom::turned_about(p, (0.0, 0.0), -degrees)).collect();
    let (lo, hi) = geom::bounds_of(&points)?;
    let (sin, cos) = degrees.to_radians().sin_cos();
    let origin = geom::turned_about(lo, (0.0, 0.0), degrees);
    Some(Basis { origin, ex: (cos, sin), ey: (-sin, cos), w: hi.0 - lo.0, h: hi.1 - lo.1 })
}

/// The outermost group that `item` is in, or the shape itself.
fn root<'a>(scene: &'a Scene, item: &'a Item) -> &'a Item {
    scene.root_of(item.id).and_then(|id| scene.get(id)).unwrap_or(item)
}

/// What a turn of the box turns: **the whole group** of a member of a turned or flipped group when a shape outside that group turns with it, the member itself when the
/// selection is members of one group alone or the member is locked against turning.
fn turners<'a>(scene: &'a Scene, counted: &[&'a Item]) -> Vec<&'a Item> {
    let one_group = counted.first().is_some_and(|first| {
        let home = root(scene, first).id;
        counted.iter().all(|item| item.parent.is_some() && root(scene, item).id == home)
    });
    let mut seen = HashSet::new();
    let mut out = Vec::with_capacity(counted.len());
    for item in counted {
        let turner = if !one_group && item.in_turned_group && !item.rotate_locked { root(scene, item) } else { *item };
        if seen.insert(turner.id) {
            out.push(turner);
        }
    }
    out
}

/// The outermost groups of the members of turned or flipped groups among `items` that are not selected themselves: each shows its own frame, thin.
pub(in crate::edit) fn group_frames<'a>(scene: &'a Scene, items: &[&'a Item]) -> Vec<&'a Item> {
    let selected: HashSet<u32> = items.iter().map(|item| item.id).collect();
    let mut seen = HashSet::new();
    let members = items.iter().filter(|item| item.in_turned_group);
    members.map(|item| root(scene, item)).filter(|group| !selected.contains(&group.id) && seen.insert(group.id)).collect()
}
