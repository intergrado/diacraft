//! The label DiaCraft places by its own rows: which connectors have one, whether a person put it, and the route its share is measured along.

use diacraft_doc::{CellAddr, Document, OdfShape, Owner, SectionKey, Shape, ShapeRef, Sheet, SheetRef, route_row};
use diacraft_geom::GeomRow;

use super::{Along, Anchored, FRACTION, LEFT, half_way, native_point, project_pin, saved_position, user_number, user_value};
use crate::draw::read::{Pose, Reader};
use crate::draw::route::P;
use crate::draw::style::{PathStyle, path_style};

/// The row that says a hand put the label at the automatic place, halfway along the line, where a curve is not placed by itself.
const HAND: &str = "DiaCraftTextHand";

/// The share and the offset a route gives a label that no hand moved.
const AUTOMATIC: P = (0.5, 0.0);

/// Whether DiaCraft places the label of the connector at `at` by its own rows: a connector it routes, in the frame it gives one. The route marker alone also
/// occurs on both kinds of imported connector. A curve that holds an imported anchor keeps the anchor.
///
/// A connector read from `.odg` holds the data of its source description and a chord in degrees, as a connector of LibreOffice's does. Only DiaCraft writes the
/// rows of a label's place, so a connector that holds them is DiaCraft's own, saved and opened again.
pub(in crate::draw) fn native_text(reader: &Reader<'_>, at: &ShapeRef, sheet: &SheetRef) -> bool {
    let Some(shape) = reader.doc().shape(at) else { return false };
    let from_odg = shape.ext.get().is_some_and(|ext| ext.odf != OdfShape::default());
    let reopened = from_odg && saved_position(&shape.sheet).is_some();
    matches!(at.owner, Owner::Page(_))
        && reader.is_routed(sheet)
        && own_frame(reader.doc(), shape, reopened)
        && (reopened || !from_odg)
        && !(is_curved(reader, at, sheet) && Anchored::from_sheet(&shape.sheet).is_some())
}

/// The rows of a label dragged to `pin`, a point of the connector's own frame, so that a later route keeps its share of the way and its offset. `None` for a
/// label DiaCraft does not place by rows and for a route that is not read.
pub(in crate::draw) fn position_after_drag(reader: &Reader<'_>, at: &ShapeRef, sheet: &SheetRef, pin: P) -> Option<Vec<(CellAddr, f64)>> {
    // (Another program's words, once a person moved them, are placed by rows as ours are.)
    let theirs = reader.doc().shape(at).is_some_and(|shape| route_row::words_in_box(&shape.sheet)) && reader.is_routed(sheet);
    if !theirs && !native_text(reader, at, sheet) {
        return None;
    }
    let pose = reader.pose(sheet);
    let route = measured_route(reader, sheet, &pose)?;
    let (t, d) = project_pin(&route, pose.up(pin))?;
    let mut rows = vec![(user_value(FRACTION), t), (user_value(LEFT), d)];
    if (t, d) == AUTOMATIC {
        rows.push((user_value(HAND), 1.0));
    }
    Some(rows)
}

/// Whether the connector at `at` draws a curve.
pub(super) fn is_curved(reader: &Reader<'_>, at: &ShapeRef, sheet: &SheetRef) -> bool {
    matches!(at.owner, Owner::Page(page) if path_style(reader, page, sheet) == PathStyle::Curved)
}

/// The share of the route and the distance left of it where a person put the label of a curve: the saved place, unless it is the automatic one, which a
/// right-angle route records by itself, and no hand marked it.
pub(super) fn held_place(sheet: &Sheet) -> Option<P> {
    saved_position(sheet).filter(|place| *place != AUTOMATIC || user_number(sheet, HAND).is_some())
}

/// Where a route through `corners` puts a label that takes no share by itself: that of a `native` curve, at the share a person put it, and that of any other
/// connector DiaCraft does not place by rows. With no such share it is half way along the line that is drawn.
pub(super) fn held_or_half_way(sheet: &Sheet, native: bool, (corners, curved): (&[P], bool)) -> Option<P> {
    match (native && curved).then(|| held_place(sheet)).flatten() {
        Some((fraction, left)) => native_point(corners, fraction, left),
        None => half_way(corners, curved),
    }
}

/// Where the label of `shape`, the connector at `at`, stands on a route, for a route past other shapes and the room a layout keeps.
pub(super) fn along(reader: &Reader<'_>, at: &ShapeRef, sheet: &SheetRef, shape: &Shape) -> Along {
    if route_row::words_in_box(&shape.sheet) {
        Along::Held
    } else if !native_text(reader, at, sheet) {
        Along::HalfWay
    } else if !is_curved(reader, at, sheet) {
        let (fraction, left) = saved_position(&shape.sheet).unwrap_or(AUTOMATIC);
        Along::Share(fraction, left)
    } else if held_place(&shape.sheet).is_some() {
        Along::Held
    } else {
        Along::HalfWay
    }
}

/// The route a share of the label is measured along, in the connector's parent: the corners of its path, and for a curve the corners the curve is drawn
/// through.
pub(super) fn measured_route(reader: &Reader<'_>, sheet: &SheetRef, pose: &Pose) -> Option<Vec<P>> {
    match crate::draw::hand::base_route_within(reader, sheet, pose, crate::draw::hand::MAX_ROWS) {
        Ok(Some(route)) => Some(route),
        Ok(None) => control_polygon(reader, sheet, pose),
        Err(_) => None,
    }
}

/// The corners of a curve from its `MoveTo` and `NURBSTo` rows. Every control point of a curve DiaCraft draws is on a leg of its corners, held ones past a
/// shape too, so the control polygon is the same line as the corners once the points on a leg are dropped.
fn control_polygon(reader: &Reader<'_>, sheet: &SheetRef, pose: &Pose) -> Option<Vec<P>> {
    let section = SectionKey::new("Geometry", Some(0));
    let rows = reader.resolver().effective_rows_within(sheet, &section, 2).and_then(Result::ok)?;
    let [first, second] = rows.as_slice() else { return None };
    if first.row_type.as_deref() != Some("MoveTo") || second.row_type.as_deref() != Some("NURBSTo") {
        return None;
    }
    let (read, _) = reader.worked().geom_rows(sheet, &section, std::slice::from_ref(second));
    let Some(GeomRow::NurbsTo { x, y, nurbs: Some(nurbs), .. }) = read.first() else { return None };
    let start = reader.worked().row(sheet, &section, first);
    let start = (start.number("X")?, start.number("Y")?);
    let (sx, sy) =
        (if nurbs.x_is_share { reader.number(sheet, "Width") } else { 1.0 }, if nurbs.y_is_share { reader.number(sheet, "Height") } else { 1.0 });
    let middle = nurbs.points.iter().map(|p| (p.x * sx, p.y * sy));
    let control = std::iter::once(start).chain(middle).chain(std::iter::once((*x, *y))).map(|p| pose.up(p));
    let corners = crate::draw::route::tidy_all(control.collect());
    (corners.len() >= 2 && corners.iter().all(|p| p.0.is_finite() && p.1.is_finite())).then_some(corners)
}

/// Whether the shape is in a frame DiaCraft gives a routed connector of its own: the Connector tool's chord in its own cells, or a frame that does not turn (the run of the ends, their rise,
/// or level), which an instance of a routed stencil master of that frame reads from its master (`stencil/store/link_frame.rs`). The draw.io chord has a degree unit,
/// and so has the chord of a connector read from `.odg`: `degrees` takes it.
fn own_frame(doc: &Document, shape: &Shape, degrees: bool) -> bool {
    let angle = shape.sheet.cell("Angle").filter(|cell| degrees || cell.unit.is_none());
    let chord = angle.is_some_and(|cell| cell.formula.text() == Some("ATAN2(EndY-BeginY,EndX-BeginX)"));
    chord
        || shape
            .master
            .and_then(|master| doc.master(master))
            .and_then(|master| crate::stencil::builtin_of_master(master))
            .and_then(|spec| crate::stencil::link_frame::of(spec.id))
            .is_some_and(|link| {
                use crate::stencil::link_frame::Frame;
                matches!(link.frame, Frame::Run | Frame::Level(_) | Frame::Rise(_))
            })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/text/label/own_rows/tests.rs"]
mod tests;
