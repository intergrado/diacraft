//! What a drag of a group's handles draws of the shapes in it: each as `shape.resize` leaves it. The rule is the engine's
//! (`draw::keeps_size`, `draw::member_factors`): a member's pin goes by the stretch of its group's frame and its box by its own factors about that pin, a size
//! held as a formula follows the group, a line is carried with the frame, and a group among the members is carried the same way in its turn.

use diacraft_engine::draw::{keeps_size, member_factors};

use crate::edit::drags::set_stretch::{Go, Stretch};
use crate::edit::geom::{Basis, P};
use crate::edit::overlay::paint::{MAX_PREVIEWED, preview_items, preview_paths};
use crate::edit::scene::{Item, Kind, Scene};

/// The paths that stand for the shape `id` in the preview of a resize of it to the box from `lo` to `hi` of its own frame `basis`.
pub(in crate::edit) fn resized_paths(scene: &Scene, id: u32, basis: Basis, (lo, hi): (P, P)) -> Vec<Vec<P>> {
    let new = Basis { origin: basis.to_page(lo), w: hi.0 - lo.0, h: hi.1 - lo.1, ..basis };
    if let Some(group) = scene.get(id).filter(|item| is_read_group(scene, item)) {
        // A sized shape goes by its own two places, so the stretch a carried one would read is none.
        let still = Stretch { lo: (0.0, 0.0), nlo: (0.0, 0.0), s: (1.0, 1.0) };
        return stretched_members(scene, group, basis, new)
            .into_iter()
            .flat_map(|(item, go)| preview_paths(item).into_iter().map(move |path| path.iter().map(|p| go.point(&still, *p)).collect()))
            .collect();
    }
    let (sx, sy) = factors(basis, new);
    preview_items(scene, &[id])
        .into_iter()
        .flat_map(preview_paths)
        .map(|path| {
            path.iter()
                .map(|p| {
                    let q = basis.to_local(*p);
                    basis.to_page((lo.0 + q.0 * sx, lo.1 + q.1 * sy))
                })
                .collect()
        })
        .collect()
}

/// The shapes a stretch of a set draws for `top`, which goes by `go`: the members of a group that is sized as [`stretched_members`] has them, else every shape of
/// `top` by `go`.
pub(in crate::edit) fn stretched_in_set<'a>(scene: &'a Scene, top: &Item, go: Go, stretch: &Stretch) -> Vec<(&'a Item, Go)> {
    if let (Go::Sized { fx, fy, .. }, Some(old)) = (go, top.basis())
        && is_read_group(scene, top)
    {
        let new = Basis { origin: go.point(stretch, old.origin), w: old.w * fx, h: old.h * fy, ..old };
        return stretched_members(scene, top, old, new);
    }
    preview_items(scene, &[top.id]).into_iter().map(|item| (item, go)).collect()
}

/// The shapes a resize of `group` from the frame `old` to the frame `new` draws, each with where it goes, at most [`MAX_PREVIEWED`].
pub(in crate::edit) fn stretched_members<'a>(scene: &'a Scene, group: &Item, old: Basis, new: Basis) -> Vec<(&'a Item, Go)> {
    let mut out = Vec::new();
    carry_members(scene, group, (old, new), &mut out);
    out
}

/// Appends to `out` the shapes of the members of `group`, whose frame goes from `old` to `new`. The scene reads members to a fixed depth, which bounds the walk.
fn carry_members<'a>(scene: &'a Scene, group: &Item, (old, new): (Basis, Basis), out: &mut Vec<(&'a Item, Go)>) {
    for member in scene.children_of(group.id) {
        if out.len() >= MAX_PREVIEWED {
            return;
        }
        let go = member_go(member, (old, new));
        match (member.basis(), go) {
            (Some(was), Go::Sized { fx, fy, .. }) if is_read_group(scene, member) => {
                let still = Stretch { lo: (0.0, 0.0), nlo: (0.0, 0.0), s: (1.0, 1.0) };
                let becomes = Basis { origin: go.point(&still, was.origin), w: was.w * fx, h: was.h * fy, ..was };
                carry_members(scene, member, (was, becomes), out);
            }
            _ => {
                let room = MAX_PREVIEWED - out.len();
                out.extend(preview_items(scene, &[member.id]).into_iter().take(room).map(|item| (item, go)));
            }
        }
    }
}

/// Where the member of a group whose frame goes from `old` to `new` goes.
fn member_go(member: &Item, (old, new): (Basis, Basis)) -> Go {
    let (sx, sy) = factors(old, new);
    if member.kind == Kind::Connector {
        // A line is carried with every other point of the frame, whatever its mode says.
        return Go::Sized { from: old.origin, to: new.origin, radians: old.ex.1.atan2(old.ex.0), fx: sx, fy: sy };
    }
    let keeps = keeps_size(member.resizing.mode);
    let angle = member.degrees.to_radians();
    let (lx, ly) = member_factors(keeps, angle, (sx, sy));
    let (held_x, held_y) = member.resizing.formula;
    let pin = old.to_local(member.pin);
    let (s, c) = angle.sin_cos();
    let axis = (old.ex.0 * c + old.ey.0 * s, old.ex.1 * c + old.ey.1 * s);
    Go::Sized {
        from: member.pin,
        to: new.to_page((pin.0 * sx, pin.1 * sy)),
        radians: axis.1.atan2(axis.0),
        fx: if held_x { sx } else { lx },
        fy: if held_y { sy } else { ly },
    }
}

/// Whether the item is a group whose members the scene read.
fn is_read_group(scene: &Scene, item: &Item) -> bool {
    item.kind == Kind::Group && scene.children_of(item.id).next().is_some()
}

/// The factors by which the frame `new` stretches the frame `old`.
fn factors(old: Basis, new: Basis) -> (f64, f64) {
    (new.w / old.w.max(1e-9), new.h / old.h.max(1e-9))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/drags/group_stretch/tests.rs"]
mod tests;
