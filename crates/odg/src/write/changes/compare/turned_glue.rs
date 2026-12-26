//! What a turn, a flip or a resize of a shape of the file does to its glue points (the row on `draw:transform`): the elements to write again
//! ([`points_edit`]), the rows DiaCraft's data carries ([`connection_rows_ride`]), and the glue no save can say ([`turned_glue`], [`turned_glue_refused`]).

use std::collections::{HashMap, HashSet};

use diacraft_doc::{HeldGroup, Page, RawNode, Row, Section, Shape, Sheet};

use super::{NamedPoint, Pair, PointsEdit, ShapeDiff, TurnedGlue};
use crate::read::Boxed;
use crate::write::WriteWork;
use crate::write::elements::geometry::{GlueFrame, GlueRow, LineBox, glue_rows_of, line_rows_of};
use crate::write::elements::own::{self, PageTurn};
use crate::write::markup::scan::Kind;
use crate::write::splice::shapes::flip::Form;
use crate::write::splice::shapes::glue::{measured_on_a_box, same_point};

/// The glue points to write for a shape of the file whose connection rows the model changed, or whose glue point elements stand elsewhere for the box the shape takes up now: `None` for a shape
/// whose rows are the file's (the same number of rows, each with the same `X`, `Y`, `DirX` and `DirY`) and whose elements are where they were, or whose rows cannot be written as glue points
/// ([`crate::write::elements::geometry::glue_rows_of`]). The rows are compared as cells, not as shares of the frame: a resize changes the shares of rows that are lengths and is no change of the
/// rows.
pub(super) fn points_edit((file, file_turn): (&Shape, PageTurn), (model, model_turn): (&Shape, PageTurn), steps: &mut u64) -> Option<PointsEdit> {
    let rows = |shape: &Shape| shape.sheet.sections.iter().find(|s| s.name.as_str() == "Connection").map(|s| s.rows.clone());
    let (was_rows, now_rows) = (rows(file), rows(model));
    let (was_rows, now_rows) = (was_rows.unwrap_or_default(), now_rows?);
    *steps = steps.saturating_add(was_rows.len().max(now_rows.len()) as u64);
    let same = was_rows.len() == now_rows.len() && was_rows.iter().zip(&now_rows).all(|(a, b)| same_row(a, b));
    // A shape with no element of the file's has none to write again for a turn. (Rows DiaCraft's data carries may hold no element, but the shape itself does.)
    let held = was_rows.iter().any(|row| holds_element(row)) || glue_elements(file, steps).next().is_some();
    if same && !held {
        return None;
    }
    let element = element_as_read(file);
    let mut frame_of = |sheet: &Sheet, turn: PageTurn| GlueFrame::of_element(sheet, turn, element, steps);
    let (frame, was_frame) = (frame_of(&model.sheet, model_turn), frame_of(&file.sheet, file_turn));
    let moved = held && matches!((&frame, &was_frame), (Some(now), Some(was)) if now.moved_since(was));
    if same && !moved {
        return None;
    }
    let now = glue_rows_of(&model.sheet)?;
    let was = glue_rows_of(&file.sheet).unwrap_or_default();
    Some(PointsEdit { now, was, frame, was_frame, moved })
}

/// [`points_edit`] for a line or the outline of a line: its points are measured in the box its element takes up on the page ([`line_rows_of`]), so a line that runs otherwise has them elsewhere in it.
/// A point past the box has no element.
pub(super) fn line_points_edit(pair: &Pair<'_>, of: LineBox, steps: &mut u64) -> Option<PointsEdit> {
    let (base, model) = (pair.base.shape, pair.doc.shape);
    let rows = |shape: &Shape| shape.sheet.sections.iter().find(|s| s.name.as_str() == "Connection").map(|s| s.rows.clone());
    let (was_rows, now_rows) = (rows(base).unwrap_or_default(), rows(model)?);
    *steps = steps.saturating_add(was_rows.len().max(now_rows.len()) as u64);
    let same = was_rows.len() == now_rows.len() && was_rows.iter().zip(&now_rows).all(|(a, b)| same_row(a, b));
    // A line with no element of the file's has none to write again for the way it runs.
    if same && !was_rows.iter().any(|row| holds_element(row)) && glue_elements(pair.file, steps).next().is_none() {
        return None;
    }
    let (now, frame) = line_rows_of(&model.sheet, &pair.doc.outer, of, steps)?;
    let (was, was_frame) = line_rows_of(&base.sheet, &pair.base.outer, of, steps).map_or((Vec::new(), None), |(rows, frame)| (rows, Some(frame)));
    if same && same_places(&now, &was) {
        return None;
    }
    // The places are the page's: each element whose place is as it was is the file's, and `moved` is for a box that is the shape's own frame.
    Some(PointsEdit { now, was, frame: Some(frame), was_frame, moved: false })
}

/// The box the points of a one-dimensional shape of the file are measured in, by the element it was read from: `None` for a connector, whose element keeps none, and for a picture, which has a frame.
pub(super) fn line_box(shape: &Shape) -> Option<LineBox> {
    match element_as_read(shape).0 {
        "line" => Some(LineBox::Ends),
        "polyline" | "path" => Some(LineBox::Outline),
        _ => None,
    }
}

/// Whether two lists have the same points at the same places and ways out.
fn same_places(a: &[GlueRow], b: &[GlueRow]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.row == b.row && same_point(&a.point, &b.point))
}

/// Whether two rows are one connection point: the same number, place and way out.
fn same_row(a: &Row, b: &Row) -> bool {
    let number = |row: &Row, name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()?.number());
    a.ix == b.ix
        && ["X", "Y", "DirX", "DirY"].iter().all(|name| match (number(a, name), number(b, name)) {
            (Some(p), Some(q)) => (p - q).abs() <= 1e-12 * (1.0 + p.abs().max(q.abs())),
            (None, None) => true,
            _ => false,
        })
}

/// Whether a `draw:glue-point` of the file made the row and is held beside it.
fn holds_element(row: &Row) -> bool {
    row.ext.get().and_then(|e| e.odf.held.as_ref()).is_some_and(|h| h.group == HeldGroup::Glue)
}

/// The `draw:glue-point` children of the element the shape was read from, by the ids they name (`None` for one that names none), each child looked at a step.
fn glue_elements<'s>(shape: &'s Shape, steps: &mut u64) -> impl Iterator<Item = Option<u32>> + use<'s> {
    let kept = shape.ext.get().map(|data| &data.odf.kept.kept);
    *steps = steps.saturating_add(kept.map_or(0, |kept| kept.len()) as u64);
    kept.into_iter().flat_map(|kept| kept.iter()).filter_map(|placed| match &placed.node {
        RawNode::Element(e) if local_of(&e.name) == "glue-point" => {
            Some(e.attrs.iter().find(|(name, _)| *name != "xml:id" && local_of(name) == "id").and_then(|(_, value)| value.trim().parse().ok()))
        }
        _ => None,
    })
}

/// The local name of the element the shape was read from, and its `draw:kind`: an empty name for a shape no `.odg` reader made.
fn element_as_read(shape: &Shape) -> (&str, Option<&str>) {
    let held = shape.ext.get().into_iter().flat_map(|data| data.odf.held.iter());
    held.filter(|h| h.group == HeldGroup::Geometry && h.attrs.is_empty())
        .find_map(|h| h.kept.iter().find_map(|placed| if let RawNode::Element(e) = &placed.node { Some(e) } else { None }))
        .map_or(("", None), |e| (local_of(&e.name), e.attrs.iter().find(|(name, _)| local_of(name) == "kind").map(|(_, value)| value)))
}

/// Whether the element the shape was read from is one DiaCraft writes upright, with its turn in its data: a callout or a 3-D scene (the bullet on objects written again, items 5
/// and 6).
pub(super) fn stands_upright(shape: &Shape) -> bool {
    matches!(element_as_read(shape).0, "caption" | "scene")
}

/// A qualified name without its prefix.
fn local_of(name: &str) -> &str {
    name.rsplit_once(':').map_or(name, |(_, local)| local)
}

/// **Whether the `Connection` rows of a shape of the file ride in DiaCraft's data for its pose**: its turn or flips on the page are not the file's, or it is a polygon, a
/// polyline or a path turned on the page and resized, and a read of the markup the save writes would give other rows than the model's:
///
/// * a polygon's, a polyline's or a path's rows: its standard rows are on the box its outline takes up on the page, which does not turn with the shape, and on its frame
///   once it is written as a custom shape for a flip;
/// * the rows of the `draw:glue-point` elements of a shape whose elements the writer keeps as they are: any kind but those two and a custom shape, a rectangle, an ellipse, a circle and a
///   frame;
/// * those of a custom shape, a rectangle, an ellipse, a circle or a frame, whose elements are written again for the pose ([`crate::write::splice::shapes::glue`]), when no element can say the
///   rows ([`crate::write::elements::geometry::glue_rows_of`]), or when a row's way out is no direction along the page's axes, which is written as the nearest side's and reads as that (the
///   ways out).
pub(super) fn connection_rows_ride(pair: &Pair<'_>, steps: &mut u64) -> bool {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    if live_connection(&d.sheet).is_none() {
        return false;
    }
    let turns = [pair.base.own_turn, pair.doc.own_turn].map(|turn| turn.unwrap_or(PageTurn::NONE));
    // Most shapes stand as they stood: only one that does not has its outline looked at.
    let stands = |sheet: &Sheet, turn: PageTurn| GlueFrame::on_page(sheet, turn, Boxed::Frame);
    match (stands(&b.sheet, turns[0]), stands(&d.sheet, turns[1])) {
        (Some(was), Some(now)) if now.posed_since(&was) || now.resized_since(&was) => {}
        _ => return false,
    }
    let element = element_as_read(b);
    let (was, now) = (GlueFrame::of_element(&b.sheet, turns[0], element, steps), GlueFrame::of_element(&d.sheet, turns[1], element, steps));
    let (Some(was), Some(now)) = (was, now) else { return false };
    !element.0.is_empty() && rows_ride(&d.sheet, element.0, (&was, &now), steps)
}

/// The `Connection` section of a sheet that has a row that is not deleted.
fn live_connection(sheet: &Sheet) -> Option<&Section> {
    let section = sheet.sections.iter().find(|s| s.name.as_str() == "Connection")?;
    section.rows.iter().any(|r| !r.del).then_some(&**section)
}

/// [`connection_rows_ride`]'s judgement, **the one both writers use** (the model writer has no shape of a file to compare with, and takes the pose from what the shape was read
/// with): `sheet` is the shape's now, `element` the local name of the element it was read from, `was` its frame on the page then and `now` the one it has.
pub(in crate::write) fn rows_ride(sheet: &Sheet, element: &str, (was, now): (&GlueFrame, &GlueFrame), steps: &mut u64) -> bool {
    let Some(section) = live_connection(sheet) else { return false };
    *steps = steps.saturating_add(section.rows.len() as u64);
    let posed = now.posed_since(was);
    // A resize of an outline that is turned on the page: the box its outline takes up there is not its old box stretched.
    let outline = is_outline(element);
    let resized =
        outline && now.place.angle.sin().abs() > 1e-9 && now.resized_since(was) && !now.place.same_box(now.size, (&was.place, was.size), 1e-9);
    if !posed && !resized {
        return false;
    }
    if outline {
        return true;
    }
    if !section.rows.iter().any(|row| holds_element(row)) {
        return false;
    }
    if !matches!(element, "custom-shape" | "rect" | "ellipse" | "circle" | "frame") {
        return true;
    }
    let Some(points) = glue_rows_of(sheet) else { return true };
    let ways: HashMap<Option<u32>, (f64, f64)> = points.iter().filter_map(|p| Some((u32::try_from(p.row).ok(), p.point.way?))).collect();
    section.rows.iter().filter(|row| holds_element(row)).any(|row| {
        ways.get(&row.ix).is_some_and(|way| {
            let (x, y) = now.place.page_direction(*way);
            x != 0.0 && y != 0.0
        })
    })
}

/// Whether an element is one whose standard glue points LibreOffice puts on the box its outline takes up on the page.
pub(in crate::write) fn is_outline(element: &str) -> bool {
    matches!(element, "polygon" | "polyline" | "path")
}

/// Whether a turn (radians) is none of the page's quarter turns, so that the box a shape takes up on the page is not its frame.
pub(in crate::write) fn off_the_quarter_turns(angle: f64) -> bool {
    let quarters = angle / std::f64::consts::FRAC_PI_2;
    (quarters - quarters.round()).abs() > 1e-9
}

/// Whether the turn and the flips `now` put a shape on the page otherwise than those `was` did (radians, `FlipX`, `FlipY`): two flips are a half turn, so they are compared as one map.
pub(in crate::write) fn turn_or_flips_changed(was: (f64, (bool, bool)), now: (f64, (bool, bool))) -> bool {
    let one = |(angle, (x, y)): (f64, (bool, bool))| (if x { angle + std::f64::consts::PI } else { angle }, x != y);
    let ((was, was_mirrored), (now, now_mirrored)) = (one(was), one(now));
    was_mirrored != now_mirrored || (now - was).sin().abs() > 1e-9 || (now - was).cos() < 0.0
}

/// **Whether LibreOffice would end a connector elsewhere than the session does** at a standard point of a polygon, a polyline or a path whose turn or flips changed: the one rule of both writers,
/// which refuse the save in the turned-glue words when it would.
pub(in crate::write) fn standard_point_moves(point: NamedPoint) -> bool {
    match point {
        NamedPoint::Outline => true,
        NamedPoint::FrameSide { turned_outline } => turned_outline,
        NamedPoint::Listed { inside } => !inside,
    }
}

/// What connectors are glued to of a shape of the file the model turned ([`TurnedGlue`]): `None` when its turn is the file's, or no connector is glued to a row of it. The
/// page's connections are put in `glued` by the shape they glue to once, on the first ask (one pass, counted), and each ask is then one look.
pub(super) fn turned_glue(doc: &Page, pair: &Pair<'_>, glued: &mut Option<HashMap<u32, Vec<u32>>>, work: &mut WriteWork) -> Option<TurnedGlue> {
    let (b, d) = (&pair.base.shape.sheet, &pair.doc.shape.sheet);
    let (old, new) = (own::pose_2d(b, &pair.base.outer)?, own::pose_2d(d, &pair.doc.outer)?);
    if old.lin.iter().zip(&new.lin).all(|(x, y)| (x - y).abs() <= 1e-9) {
        return None;
    }
    let map = glued.get_or_insert_with(|| {
        work.order_steps = work.order_steps.saturating_add(doc.connects.len() as u64);
        let mut map: HashMap<u32, Vec<u32>> = HashMap::new();
        for c in &doc.connects {
            if let Some(row) = c.to_part.and_then(|p| p.checked_sub(100)) {
                map.entry(c.to_sheet).or_default().push(row);
            }
        }
        map
    });
    let rows = map.get(&pair.doc.id)?;
    // The rows an element of the file places: those that hold one, and those whose number one names, where DiaCraft's data carries the rows.
    let points = b.sections.iter().filter(|s| s.name.as_str() == "Connection").flat_map(|s| s.rows.iter());
    let held = points.inspect(|_| work.order_steps = work.order_steps.saturating_add(1)).filter(|row| holds_element(row)).filter_map(|row| row.ix);
    let mut placed: HashSet<u32> = held.collect();
    // (A row below 4 that an element places is no standard point: the shape's points are its own, numbered from 0.)
    let standard = rows.iter().any(|r| *r < 4 && !placed.contains(r));
    placed.extend(glue_elements(pair.base.shape, &mut work.order_steps).flatten().filter(|id| *id >= 4));
    work.order_steps = work.order_steps.saturating_add(rows.len() as u64);
    // The file turned the shape off the quarter turns: an outline's standard rows are on the box the turned outline takes up on the page.
    let off_axes = pair.base.own_turn.is_some_and(|t| off_the_quarter_turns(t.angle));
    let outline_turned = standard && off_axes && is_outline(element_as_read(pair.base.shape).0);
    let glue = TurnedGlue { elements: rows.iter().any(|r| placed.contains(r)), standard, outline_turned };
    (glue != TurnedGlue::default()).then_some(glue)
}

/// Whether the change `change` turns a shape whose connectors are glued to points no save can put where the model has them: a standard point of a polygon, a polyline or a path, which
/// LibreOffice places on the box the shape takes up on the page and no attribute places otherwise, or a `draw:glue-point` whose element cannot be written again. `kind` is the element's kind
/// after this save, `rewritten` whether it is written anew as a custom shape, and `form` how it says its flips.
pub(crate) fn turned_glue_refused(change: &ShapeDiff, kind: Kind, rewritten: bool, form: Form) -> bool {
    let Some(glue) = change.turned_glue else { return false };
    let flips = change.flip.as_ref();
    // An element that says no flips of its own keeps its glue point elements where they are, which a flip takes the model's rows away from.
    if glue.elements && form.is_data() && flips.is_some_and(super::Flip::changed) {
        return true;
    }
    let outline = matches!(kind, Kind::Polygon | Kind::Polyline | Kind::Path);
    // **The elements are written again for the turn the shape has now** ([`crate::write::splice::shapes::glue`]), so the points are not elsewhere, but for an outline whose box is not worked out.
    let points = if rewritten { flips.and_then(|f| f.points.as_ref()) } else { change.glue_rows.as_ref() };
    let boxed = |frame: &GlueFrame| !outline || matches!(frame.place.boxed, Boxed::Outline(_));
    let again = !form.is_data() && points.is_some_and(|p| p.moved && p.frame.as_ref().is_some_and(boxed));
    // **A polygon, a polyline or a path the file turned, written as a custom shape for a flip**: LibreOffice puts the custom shape's standard points on its frame, while the
    // rows are on the box the turned outline took up on the page, so a connector glued to one would end elsewhere (as a turn of it would).
    // How the save names a standard point of an outline, for the rule the model writer holds too.
    let named = if outline { Some(NamedPoint::Outline) } else { rewritten.then_some(NamedPoint::FrameSide { turned_outline: glue.outline_turned }) };
    (glue.elements && measured_on_a_box(kind) && !again) || (glue.standard && named.is_some_and(standard_point_moves))
}

/// `edit` for an element whose own transform says the flips `flips` and whose other flips are DiaCraft's data (an image map beside a text box): a reader places its points in the frame the
/// element says, so they are written there.
pub(crate) fn read_unflipped(edit: &PointsEdit, flips: (bool, bool)) -> PointsEdit {
    let mut edit = edit.clone();
    for frame in [&mut edit.frame, &mut edit.was_frame].into_iter().flatten() {
        frame.place.flip = flips;
    }
    edit.moved = edit.moved && matches!((&edit.frame, &edit.was_frame), (Some(now), Some(was)) if now.moved_since(was));
    edit
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/changes/compare/turned_glue/tests.rs"]
mod tests;
