//! Building the library's target set for a page: its guides and margins, and the shapes that do not move, kept for a query that asks again.

use std::sync::Arc;

use craft_snap as cs;
use diacraft_doc::Document;
use kurbo::{Point, Rect as KRect};

use super::super::index::Item;
use super::{Built, Cached, Policy, SnapPage, axis_of, frame_from, id_of};

/// How far outside the bounds of an object its handles may stand and be looked for with it, in paper inches: what rounding does to either.
const ON_BOUNDS: f64 = 1.0e-6;

/// The handles of the box of `item`: its corners, and the middles of its sides.
fn handles_of(item: &Item) -> ([Point; 4], [Point; 4]) {
    let [a, b, c, d] = item.corners.map(|p| Point::new(p.0, p.1));
    ([a, b, c, d], [a.midpoint(b), b.midpoint(c), c.midpoint(d), d.midpoint(a)])
}

/// The shape `item` as the library takes it. Its corners and the middles of its sides are parts of it where the library finds them with it, and else places of their own ([`build`]).
fn object_of(item: &Item, policy: Policy, handles: bool) -> cs::Object {
    let lines = policy.no_line_is_no_target;
    // A turned shape lines up by the box round its paths when it has one (row 14), else by the box round its corners.
    let bounds = match item.path_box.filter(|_| policy.path_boxes) {
        Some(b) => KRect::new(b.x0, b.y0, b.x1, b.y1),
        None => KRect::new(item.bbox.x0, item.bbox.y0, item.bbox.x1, item.bbox.y1),
    };
    let corner_box = cs::TurnedBox::from_rect(KRect::new(item.bbox.x0, item.bbox.y0, item.bbox.x1, item.bbox.y1));
    let framed = frame_from(&item.corners, item.frame_angle);
    let frame = framed.unwrap_or(corner_box);
    // The library looks for an object where its bounds are, and the box round the paths may leave handles out: the corners of a turned ellipse, or the far side of the box of a path that was
    // drawn on from a slanted line. It is asked while the handles pull. Corners that are no rectangle (a shape in a group scaled unevenly and turned) are no parts of an object at all.
    let near_bounds = bounds.inflate(ON_BOUNDS, ON_BOUNDS);
    let are_found = |places: [Point; 4]| framed.is_some() && (!handles || places.iter().all(|at| near_bounds.contains(*at)));
    let (corners, middles) = handles_of(item);
    let parts = cs::Parts {
        bounds_lines: item.line || !lines,
        // A shape turned alike offers its own sides; one turned a quarter turn from the page's has the page's lines only, and the library stores them once.
        own_lines: policy.turned_sides && framed.is_some() && (item.line || !lines),
        spacing: true,
        size: item.line || !lines,
        angle: true,
        corners: are_found(corners),
        side_middles: are_found(middles),
        detail: true,
    };
    cs::Object { frame, bounds: Some(bounds), angle: Some(item.angle).filter(|a| a.is_finite()), parts }
}

/// The library's target id of a guide of a background page: out of the page's own shape ids, so that it never collides with a shape or guide of this page.
fn background_id(id: u32) -> cs::Id {
    cs::Id((1_u64 << 32) | u64::from(id))
}

/// The targets of `page` without the shapes `moving`: the guides and the margins, the background pages' guides when `background` is true, and the shapes when
/// `objects` is asked for, each with every handle of its box when `handles` pull.
fn build(doc: &Document, page: &SnapPage, moving: &[u32], (objects, handles): (bool, bool), policy: Policy, background: bool) -> Built {
    let mut by_corners_for_cost = 0usize;
    let mut b = cs::TargetsBuilder::new(cs::Limits::default());
    // A target the builder refuses (a number that is not finite, a limit) is counted by it and is no target: ignoring the refusal is right.
    if !page.inhibit {
        // A guide that moves with the shapes is no target, as a shape that moves is none.
        let goes = |id: u32| moving.binary_search(&id).is_ok();
        for g in page.guides.iter().filter(|g| !goes(g.id)) {
            let _ = b.line(Some(id_of(g.id)), axis_of(g.axis), g.at, None, cs::Kind::Guide);
        }
        // A guide point is a place of the guides' kind: it pulls both axes at once, by the guides' option and strength.
        for p in page.points.iter().filter(|p| !goes(p.id)) {
            let _ = b.point(Some(id_of(p.id)), Point::new(p.at.0, p.at.1), cs::Kind::Guide, 0);
        }
        if background {
            // A background page's guides pull a shape on this page, and their ids stand outside its own so that they hold nothing and collide with nothing.
            for g in page.back_guides.iter() {
                let _ = b.line(Some(background_id(g.id)), axis_of(g.axis), g.at, None, cs::Kind::Guide);
            }
            for p in page.back_points.iter() {
                let _ = b.point(Some(background_id(p.id)), Point::new(p.at.0, p.at.1), cs::Kind::Guide, 0);
            }
        }
        // A guide along no axis pulls nothing that is placed, so it is no target.
        if page.size.0 > 0.0 && page.size.1 > 0.0 {
            let (m, (w, h)) = (page.margins, page.size);
            for at in [m.left, w - m.right] {
                let _ = b.line(None, cs::Axis::X, at, None, cs::Kind::Layout);
            }
            for at in [m.bottom, h - m.top] {
                let _ = b.line(None, cs::Axis::Y, at, None, cs::Kind::Layout);
            }
        }
    }
    let mut no_glue: std::collections::HashSet<u32> = std::collections::HashSet::new();
    if objects {
        // A layer whose Snap box is clear lets nothing snap to its shapes, and a shape on layers that allow it is as any other. A table of too many layers
        // is read as having no such layer: the commands that make layers say so in words. A layer whose Glue box is clear lets no end glue to its shapes.
        let standing = crate::draw::layers::page_standing(doc, page.page).unwrap_or_default();
        let off: std::collections::HashSet<u32> = standing.iter().filter(|(_, st)| st.no_snap).map(|(id, _)| *id).collect();
        no_glue = standing.iter().filter(|(_, st)| st.no_glue).map(|(id, _)| *id).collect();
        let index = page.shapes(doc);
        // A shape that moves takes its members with it, and the groups it is a member of are no target for it (the box of a group is the box of what it holds).
        let held_by = index.groups_of(moving);
        for item in index.items() {
            if index.skipped(item.id, &|id| moving.binary_search(&id).is_ok()) || held_by.contains(&item.id) || off.contains(&item.id) {
                continue;
            }
            let object = object_of(item, policy, handles);
            let parts = object.parts;
            by_corners_for_cost += usize::from(policy.path_boxes && item.path_cut);
            let _ = b.object(id_of(item.id), object);
            let (corners, middles) = handles_of(item);
            for (is_part, kind, places) in [(parts.corners, cs::Kind::Corner, corners), (parts.side_middles, cs::Kind::SideMiddle, middles)] {
                for at in places.into_iter().filter(|_| !is_part) {
                    let _ = b.point(Some(id_of(item.id)), at, kind, 0);
                }
            }
        }
    }
    Built { targets: Arc::new(b.build()), by_corners_for_cost, no_glue: Arc::new(no_glue) }
}

/// The targets for a query: the page's last build of that kind, with its shapes or without, when it was for the same moving shapes, else a new one (kept).
///
/// **The shapes that move are keyed by the ones the set leaves out**: the guides that pull, and the shapes of the index when shapes are read at all (a set with no shapes leaves out guides
/// alone). A shape that is not there (the new shape of a drop, which the page was read without) changes nothing in the set, and so must not make a set built again: the page the
/// window made ready for a drop's preview, with nothing moving, is the page the command finds. A set made while the handles pull (`handles`) serves a query they do not pull in too.
pub(super) fn targets_for(
    doc: &Document,
    page: &SnapPage,
    moving: &[u32],
    (objects, handles): (bool, bool),
    policy: Policy,
    background: bool,
) -> Built {
    let mut key = moving.to_vec();
    key.sort_unstable();
    key.dedup();
    let guide = |id: u32| page.guides.iter().any(|g| g.id == id) || page.points.iter().any(|g| g.id == id);
    if objects {
        let index = page.shapes(doc);
        key.retain(|id| guide(*id) || index.find(*id).is_some());
    } else {
        key.retain(|id| guide(*id));
    }
    let background = background && page.has_background_guides();
    let slot = usize::from(objects) + if background { 2 } else { 0 };
    if let Ok(held) = page.targets.held.lock()
        && let Some(c) = held.get(slot).and_then(Option::as_ref)
        && c.objects == objects
        && c.background == background
        && (c.handles || !handles)
        && c.policy == policy
        && c.moving == key
    {
        return c.built.clone();
    }
    let built = build(doc, page, &key, (objects, handles), policy, background);
    page.targets.builds.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    super::super::reads::count(|c| c.target_builds += 1);
    if let Ok(mut held) = page.targets.held.lock()
        && let Some(slot) = held.get_mut(slot)
    {
        *slot = Some(Cached { moving: key, objects, background, handles, policy, built: built.clone() });
    }
    built
}
