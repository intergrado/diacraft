//! A line's end on a guide that is neither level nor upright (`docs/commands/page.md`, "Guides").
//!
//! The end goes to the foot of the square line from where it was let go, and is glued there to a connection point that the glue adds to the guide (`AutoPoint`), in the form of any point glue:
//! one `Connect` row, from part 9 or 12 to part 100 and the point's number. So the end keeps its distance from the guide's pin as the guide moves and turns. The point goes with its last end.

use diacraft_doc::{CellAddr, CellEdit, Document, Owner, ShapeRef, SheetRef};

use super::super::page::SnapPage;
use super::super::{Anchor, Axis, DEFAULT_ZOOM, Hit, SnapMark, SnapSettings, Snapped, Target, takes_zoom};
use super::line_end::put_rows;
use super::{guides_of, line_end};
use crate::draw::conn_points::auto_point::AutoPoint;
use crate::draw::drop_scale::exact_length;
use crate::draw::{EndGlue, Problem, Reader, Which, exact_formula_cell, settle, share_of, share_text, units_per_inch, write_cells};

/// How far past the guides' strength a guide may be, in screen pixels, and still pull.
const SLACK: f64 = 1.0e-6;

/// Under this many drawing units a point of a guide's line is on the axis of its frame.
const ON_AXIS: f64 = 1.0e-9;

type P = (f64, f64);

/// Pulls the end of a line or a connector, let go at `p` (paper inches) and snapped by `snapped`, to the nearest guide that is neither level nor upright within the guides' strength at `zoom`, with the Glue
/// switch and glue to guides on: to the foot of the square line from `p`. A place, and a level or an upright guide, that took the end goes before it. What else pulled the end, and what was to
/// be drawn of it, gives way.
pub(crate) fn pull_to_slanted(page: &SnapPage, settings: &SnapSettings, zoom: f64, p: P, snapped: &mut Snapped) {
    if !(settings.glue && settings.glue_guides) || page.inhibit || snapped.hits.iter().any(|h| h.is_place() || h.target == Target::Guide) {
        return;
    }
    let zoom = if takes_zoom(zoom) { zoom } else { DEFAULT_ZOOM };
    let reach = (f64::from(settings.strength.guides) + SLACK) / zoom;
    let near = page.slanted.iter().map(|g| (g.off(p), g)).filter(|(off, _)| *off <= reach).min_by(|a, b| a.0.total_cmp(&b.0));
    let Some((_, guide)) = near else { return };
    let foot = guide.foot(p);
    let normal = (guide.angle + std::f64::consts::FRAC_PI_2).rem_euclid(std::f64::consts::PI);
    let (sin, cos) = normal.sin_cos();
    let line = cos * guide.at.0 + sin * guide.at.1;
    (snapped.dx, snapped.dy) = (foot.0 - p.0, foot.1 - p.1);
    snapped.hits = vec![Hit {
        target: Target::Guide,
        axis: None,
        normal: Some(normal),
        line,
        at: None,
        anchor: Anchor::Point,
        shape: Some(guide.id),
        point: None,
        span: None,
        gap: None,
        extension: None,
    }];
    snapped.marks = vec![SnapMark::Line {
        axis: if cos.abs() >= sin.abs() { Axis::X } else { Axis::Y },
        normal: Some(normal),
        at: line,
        from: foot,
        to: foot,
        targets: vec![Target::Guide],
        shape: Some(guide.id),
        count: 1,
        hit: true,
    }];
}

/// Glues the end `which` of line `id` to the guide `guide`, at the foot of the square line from where the end is, and settles the page. → whether it is glued: a line in a group and a guide
/// that is not there leave the end free.
pub(super) fn glue_to_slanted(doc: &mut Document, page: u32, id: u32, which: Which, guide: u32) -> Result<bool, Problem> {
    let Some(at) = line_end::line_at(doc, page, id) else { return Ok(false) };
    let Some(line) = SnapPage::read(doc, page).and_then(|snap| snap.slanted.iter().find(|g| g.id == guide).copied()) else { return Ok(false) };
    let (k, sheet) = (units_per_inch(doc, page), SheetRef::Shape(at));
    let [x, y] = line_end::cells_of(which);
    let end = {
        let reader = Reader::new(doc);
        (reader.number(&sheet, x) / k, reader.number(&sheet, y) / k)
    };
    let foot = line.foot(end);
    if !(foot.0.is_finite() && foot.1.is_finite()) {
        return Ok(false);
    }
    let foot = (foot.0 * k, foot.1 * k);
    let before = doc.clone();
    let Some(point) = point_on(doc, page, guide, foot) else { return Ok(false) };
    let index = point.come(doc, page, guide, foot)?;
    let (cells, row) = EndGlue::Point { shape: guide, index }.on_end(id, which, foot);
    write_cells(doc, cells.into_iter().map(|(name, cell)| (sheet.clone(), CellAddr::direct(name), CellEdit::Cell(cell))).collect())?;
    put_rows(doc, page, id, which, vec![row])?;
    settle(doc, &before, page, &[id], &[])?;
    Ok(true)
}

/// The connection point of guide `guide` at `at` on the page, in drawing units. Its `X` is the share of the guide's width there, or on a guide of no width a plain length, the distance along the
/// guide from its pin, and its `Y` the height times 0.
fn point_on(doc: &Document, page: u32, guide: u32, at: P) -> Option<AutoPoint> {
    let place: ShapeRef = guides_of(doc, page).remove(&guide).filter(|place| place.owner == Owner::Page(page))?;
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(place);
    let (x, y) = reader.pose(&sheet).down(at);
    let (width, height) = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
    let share = share_of(x, width);
    let x = if width > 0.0 { exact_formula_cell(&format!("Width*{}", share_text(share)), width * share) } else { exact_length(x) };
    let y = if y.abs() <= ON_AXIS { exact_formula_cell("Height*0", height * 0.0) } else { exact_length(y) };
    Some(AutoPoint { x, y, into: (0.0, 0.0) })
}
