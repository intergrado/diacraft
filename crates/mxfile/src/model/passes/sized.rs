//! Containers that take the box of their children (`transparentBounds=1`, whatever size their own geometry holds): that box, made larger by `groupPadding` and by
//! `startSize` for the header of a lane, or a point where no child counts. The walk lists them parents first, so they are measured from the last to the first, inner ones
//! before outer ones.

use super::walk::Walk;
use crate::error::DrawioError;
use crate::model::contents::text::Header;
use crate::model::drawing::pages::Bounds;
use crate::model::figures::outlines::Family;
use crate::read::cells::{Cell, CellId, Graph, Link, Role};
use crate::read::geom::{Pt, Rect, clamp_px, page_box, parse_px};
use crate::report::{Reading, Unit};
use crate::style::{Key, Style};

/// Whether a box of `style` takes the box of its children: `transparentBounds=1`.
pub(super) fn takes_children_box(style: &Style) -> bool {
    style.flag(Key::TransparentBounds)
}

/// Gives each container of `sized` (the walk's order, parents first) the box of its children, and takes it into the extent. One with no child that counts is a point at its
/// place.
pub(super) fn measure(reading: &mut Reading<'_>, graph: &Graph, walk: &mut Walk, sized: &[CellId]) -> Result<(), DrawioError> {
    for &id in sized.iter().rev() {
        let i = id.index();
        let (Some(Some(style)), Some(place)) = (walk.styles.get(i).cloned(), walk.places.get(i).copied()) else {
            continue;
        };
        let rect = match children_box(reading, graph, walk, id)? {
            Some(inner) => around(inner, &style),
            None => Rect { width: 0.0, height: 0.0, ..place.rect },
        };
        if let Some(slot) = walk.places.get_mut(i) {
            slot.rect = rect;
        }
        place_ports(reading, graph, walk, id, rect)?;
        walk.bounds.turned(rect, place.rotation);
    }
    Ok(())
}

/// The box that holds what counts of the children of the container `id`: the box of each child shape as if it were not turned, hidden or not, and the free ends and waypoints
/// of each child connector. A relative child is placed in the box, so it does not make it.
fn children_box(reading: &mut Reading<'_>, graph: &Graph, walk: &Walk, id: CellId) -> Result<Option<Rect>, DrawioError> {
    let mut held = Bounds::new();
    let front = walk.fronts.get(&id.index()).map(|front| front.cell);
    for &child in graph.children(id) {
        reading.charge(Unit::ModelCells, 1)?;
        if Some(child) == front {
            continue;
        }
        let Some(cell) = graph.cell(child) else { continue };
        match cell.role {
            Role::Shape => {
                if let Some(place) = walk.places.get(child.index()) {
                    held.turned(place.rect, 0.0);
                }
            }
            Role::Connector => take_route(reading, cell, &mut held)?,
            Role::Root | Role::Layer | Role::Port | Role::Label | Role::Neither | Role::Dropped => {}
        }
    }
    Ok(held.rect())
}

/// The free ends and the waypoints of a child connector, taken into `held`.
fn take_route(reading: &mut Reading<'_>, cell: &Cell, held: &mut Bounds) -> Result<(), DrawioError> {
    let Some(g) = cell.geometry.as_deref() else { return Ok(()) };
    let free = |link: &Link, point: Option<Pt>| point.filter(|_| !matches!(link, Link::Cell(_)));
    let ends = [free(&cell.source, g.source_point), free(&cell.target, g.target_point)];
    reading.charge(Unit::ModelItems, u64::try_from(g.points.len()).unwrap_or(u64::MAX))?;
    for p in g.points.iter().copied().chain(ends.into_iter().flatten()) {
        held.point(Pt { x: clamp_px(cell.frame.x + p.x), y: clamp_px(cell.frame.y + p.y) });
    }
    Ok(())
}

/// `inner` made larger by `groupPadding` and, for a lane, by its header.
fn around(inner: Rect, style: &Style) -> Rect {
    let [top, right, bottom, left] = padding(style.text(Key::GroupPadding).unwrap_or_default());
    let padded = Rect {
        x: clamp_px(inner.x - left),
        y: clamp_px(inner.y - top),
        width: clamp_px(inner.width + left + right),
        height: clamp_px(inner.height + top + bottom),
    };
    if Family::of(style.text(Key::Shape)) != Family::Swimlane {
        return padded;
    }
    // It has children, so it is a group, and its header is mirrored with its outline.
    Header::of(style, style.direction(), true).map_or(padded, |header| header.around(padded))
}

/// The padding `[top, right, bottom, left]` in px that `text` says as CSS does: one number for all sides; top and bottom, then left and right; top, sides, bottom; or the four.
/// They are parted by spaces, which a style may hold as `%20`. A piece that is no number, or is below 0, is 0.
fn padding(text: &str) -> [f64; 4] {
    let mut sides = [0.0; 4];
    let mut count = 0;
    let pieces = text.split(' ').flat_map(|piece| piece.split("%20")).filter(|piece| !piece.is_empty());
    for (at, (slot, piece)) in sides.iter_mut().zip(pieces).enumerate() {
        *slot = clamp_px(parse_px(piece, 32).unwrap_or(0.0).max(0.0));
        count = at + 1;
    }
    let [a, b, c, d] = sides;
    match count {
        0 | 1 => [a; 4],
        2 => [a, b, a, b],
        3 => [a, b, c, b],
        _ => [a, b, c, d],
    }
}

/// The relative children of the container, placed in the box it took.
fn place_ports(reading: &mut Reading<'_>, graph: &Graph, walk: &mut Walk, id: CellId, rect: Rect) -> Result<(), DrawioError> {
    let max = reading.limits.max_coord_px;
    for &child in graph.children(id) {
        reading.charge(Unit::ModelCells, 1)?;
        let Some(cell) = graph.cell(child).filter(|cell| cell.role == Role::Port) else { continue };
        let Some(geometry) = cell.geometry.as_deref() else { continue };
        let (port, _) = page_box(rect.origin(), (rect.width, rect.height), geometry, max);
        if let Some(place) = walk.places.get_mut(child.index()) {
            place.rect = port;
            walk.bounds.turned(port, place.rotation);
        }
    }
    Ok(())
}
