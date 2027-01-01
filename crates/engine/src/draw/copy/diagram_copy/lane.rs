//! A lane, written as draw.io's own `swimlane` (backwards): a two-dimensional shape whose text block is a heading along
//! one side of its box and whose shown outline is the box, the heading's box, the rest of the box or the line between them.

mod outlined;

use std::f64::consts::{FRAC_PI_2, TAU};

use diacraft_doc::{ShapeType, SheetRef};
use diacraft_geom::kurbo::{Point, Rect, Size};
use diacraft_mxfile::write::number;

pub(super) use self::outlined::outlined;
use super::PX;
use super::outline::{self, RowBudget, Section, Step};
use super::shape::{Mapper, Node, keeps_library_name, titled, user_text};
use super::text::Block;
use crate::draw::read::{Pose, Reader};
use crate::draw::text_block_in_frame;

/// How near two lengths of the shape are the same, in drawing units: 0.01 px.
pub(super) const NEAR: f64 = 0.01 / PX;

/// The most `Geometry` rows read to see whether a shape is a lane.
const MOST_ROWS: usize = 64;

/// The side of the box, in the shape's own frame, that the heading is along.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    Left,
    Top,
    Right,
    Bottom,
}

/// What a lane's cell says.
pub(super) struct Lane {
    pub side: Side,
    /// How thick the heading is, in drawing units.
    start: f64,
    header_filled: bool,
    body_filled: bool,
    /// Whether the header, the body or the line between them has a line.
    inner_line: bool,
    /// The radius of the round corners the outline draws, in drawing units; 0 for square ones.
    radius: f64,
    /// The alignment that the place of a heading longer than its side gives it.
    pub long: Option<&'static str>,
}

/// The heading of a lane: its side, its thickness and, when it is longer than the side, where it stands along it.
struct Heading {
    side: Side,
    start: f64,
    long: Option<&'static str>,
}

/// Whether there is a fill and whether there is a line: what a shape's patterns turn on, or what one of its sections paints.
#[derive(Clone, Copy)]
struct Paints {
    filled: bool,
    lined: bool,
}

/// A part of a lane that a section draws: what it paints and the radius of each of its corners, 0 for a square one and for the line.
type Part = (Paints, [f64; 4]);

/// A side of a clipped rounded shape in the frame along the header and across it, with the radius of an arc.
type Edge = ((f64, f64), (f64, f64), Option<f64>);

/// The lane that the shape at `node` is, its sections read as shown when it is `hidden`; `None` for one that is none. A library shape drawn under its name is none, and so is a heading
/// along the right side or the bottom of a shape that is no group, which draw.io has only as a mirrored cell.
pub(super) fn of(reader: &Reader<'_>, node: &Node, sheet: &SheetRef, hidden: bool) -> Option<Lane> {
    if reader.is_one_d(sheet) || keeps_library_name(reader, sheet) {
        return None;
    }
    let (w, h) = (reader.number(sheet, "Width"), reader.number(sheet, "Height"));
    if !(w > NEAR && h > NEAR && w.is_finite() && h.is_finite()) {
        return None;
    }
    let zero_start = user_text(reader, sheet, "drawio_lane").as_deref() == Some("startSize=0");
    let heading = heading(reader, node, sheet, (w, h), zero_start)?;
    if matches!(heading.side, Side::Right | Side::Bottom) && !is_group(reader, node) {
        return None;
    }
    let budget = RowBudget::new(MOST_ROWS);
    let (sections, cut) = outline::shown_for(reader, sheet, &budget, hidden);
    if cut {
        return None;
    }
    let patterns = Paints { filled: reader.number(sheet, "FillPattern") != 0.0, lined: reader.number(sheet, "LinePattern") != 0.0 };
    let found = parts_of(&sections, (w, h), &heading, patterns)?;
    let radius = radius_of(heading.side, &found, heading.start <= NEAR)?;
    let [whole, header, body, divider] = found.map(|part| part.map(|(paints, _)| paints));
    let whole = whole.filter(|whole| whole.lined)?;
    if !zero_start && matches!(heading.side, Side::Top | Side::Bottom) && header.is_none() && body.is_none() && divider.is_none() {
        return None;
    }
    // The sections of one shape fill together by odd crossings.
    let header_filled = whole.filled != header.is_some_and(|part| part.filled);
    let body_filled = whole.filled != body.is_some_and(|part| part.filled);
    let inner_line = [header, body, divider].into_iter().flatten().any(|part| part.lined);
    Some(Lane { side: heading.side, start: heading.start, header_filled, body_filled, inner_line, radius, long: heading.long })
}

fn is_group(reader: &Reader<'_>, node: &Node) -> bool {
    let grouped = reader.resolver().shape(node.at()).is_some_and(|shape| shape.kind == ShapeType::Group);
    grouped && reader.resolver().effective_members(node.at()).is_some_and(|members| !members.is_empty())
}

/// The heading the text block is, in the shape's own frame: at the left or the right, a quarter turned so that it reads from bottom to top with the cell's own turn taken off; at
/// the top or the bottom, level.
fn heading(reader: &Reader<'_>, node: &Node, sheet: &SheetRef, (w, h): (f64, f64), zero_start: bool) -> Option<Heading> {
    let (flip_x, flip_y) = node.frame_flips(reader);
    let frame = Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle: 0.0, flip_x, flip_y };
    let corners = text_block_in_frame(reader.resolver(), reader.worked(), sheet, &frame, (false, false));
    let [x0, y0, x1, y1] = corners.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |[x0, y0, x1, y1], p| {
        [x0.min(p.0), y0.min(p.1), x1.max(p.0), y1.max(p.1)]
    });
    let angle = node.label_turn(reader, sheet);
    // Under one flip `TxtAngle` counts the other way round.
    let reading = if flip_x == flip_y { angle } else { (TAU - angle) % TAU };
    let upward = (reading - FRAC_PI_2).abs() < 1.0e-4;
    let level = angle.min(TAU - angle) < 1.0e-4;
    if !(upward || level) {
        return None;
    }
    // Along the side the heading is on, and across it.
    let (along, across, length, depth) = if upward { ((y0, y1), (x0, x1), h, w) } else { ((x0, x1), (y0, y1), w, h) };
    let start = across.1 - across.0;
    let long = along.1 - along.0 - length;
    let starts = if zero_start { (-NEAR..=NEAR).contains(&start) } else { start > NEAR };
    if !(starts && start <= depth + NEAR && long >= -NEAR) {
        return None;
    }
    let near = |a: f64, b: f64| (a - b).abs() <= NEAR;
    let side = match upward {
        true if near(across.0, 0.0) => Side::Left,
        true if near(across.1, depth) => Side::Right,
        false if near(across.1, depth) => Side::Top,
        false if near(across.0, 0.0) => Side::Bottom,
        _ => return None,
    };
    if long <= NEAR {
        return near(along.0, 0.0).then_some(Heading { side, start, long: None });
    }
    // Its begin and its end as the block stands on the page with the cell's turn taken off: a flip along the side changes them over.
    let swapped = if upward { flip_y } else { flip_x };
    let word = |begins: bool| if begins != swapped { "left" } else { "right" };
    let place = if near((along.0 + along.1) / 2.0, length / 2.0) {
        "center"
    } else if near(along.0, 0.0) {
        word(true)
    } else if near(along.1, length) {
        word(false)
    } else {
        return None;
    };
    Some(Heading { side, start, long: Some(place) })
}

/// The boxes of a lane, in the shape's own frame: the whole box, the header and the body.
fn boxes(side: Side, (w, h): (f64, f64), start: f64) -> (Rect, Rect, Rect) {
    let whole = Rect::new(0.0, 0.0, w, h);
    let (header, body) = match side {
        Side::Left => (Rect::new(0.0, 0.0, start, h), Rect::new(start, 0.0, w, h)),
        Side::Right => (Rect::new(w - start, 0.0, w, h), Rect::new(0.0, 0.0, w - start, h)),
        Side::Top => (Rect::new(0.0, h - start, w, h), Rect::new(0.0, 0.0, w, h - start)),
        Side::Bottom => (Rect::new(0.0, 0.0, w, start), Rect::new(0.0, start, w, h)),
    };
    (whole, header, body)
}

/// The corners of the box at the header, as `[bottom left, bottom right, top right, top left]`.
fn at_the_header(side: Side) -> [bool; 4] {
    match side {
        Side::Left => [true, false, false, true],
        Side::Right => [false, true, true, false],
        Side::Top => [false, false, true, true],
        Side::Bottom => [true, true, false, false],
    }
}

/// Which of the four parts of a lane each shown section is: the whole box, the header, the body and the line between them, each once. `None` when some section is none of them.
fn parts_of(sections: &[Section], (w, h): (f64, f64), heading: &Heading, patterns: Paints) -> Option<[Option<Part>; 4]> {
    let (whole, header, body) = boxes(heading.side, (w, h), heading.start);
    let same = |a: Rect, b: Rect| [a.x0 - b.x0, a.y0 - b.y0, a.x1 - b.x1, a.y1 - b.y1].iter().all(|d| d.abs() <= NEAR);
    // The line runs across the box where the header meets the body.
    let divider = match heading.side {
        Side::Left => Rect::new(header.x1, 0.0, header.x1, h),
        Side::Right => Rect::new(header.x0, 0.0, header.x0, h),
        Side::Top => Rect::new(0.0, header.y0, w, header.y0),
        Side::Bottom => Rect::new(0.0, header.y1, w, header.y1),
    };
    let mut walked = Vec::with_capacity(sections.len());
    for section in sections {
        let steps = outline::walk(&section.rows, Size::new(w, h))?;
        let paints = Paints { filled: outline::paints_fill(section, patterns.filled), lined: outline::paints_line(section, patterns.lined) };
        walked.push((paints, steps));
    }
    let mut found: [Option<Part>; 4] = [None; 4];
    let mut taken: Option<usize> = None;
    for (at, (paints, steps)) in walked.iter().enumerate() {
        let Some(drawn) = outlined(steps) else { continue };
        if same(drawn.rect, whole) {
            found[0] = Some((*paints, drawn.corners));
            taken = Some(at);
            break;
        }
    }
    let radius = found[0]?;
    let rounded = radius.1[0] > NEAR;
    for (at, (paints, steps)) in walked.iter().enumerate() {
        if Some(at) == taken {
            continue;
        }
        if let Some(drawn) = outlined(steps) {
            let fits = [same(drawn.rect, whole), same(drawn.rect, header), same(drawn.rect, body), false];
            let (place, _) = found.iter_mut().zip(fits).find(|(held, fits)| *fits && held.is_none())?;
            *place = Some((*paints, drawn.corners));
            continue;
        }
        if let Some(drawn) = line(steps) {
            if same(drawn, divider) {
                if found[3].is_some() {
                    return None;
                }
                found[3] = Some((*paints, [0.0; 4]));
                continue;
            }
            if heading.start <= NEAR
                && rounded
                && found[1].is_none()
                && let Some(corners) = clipped_header_line(steps, heading.side, (w, h), radius.1[0])
            {
                found[1] = Some((*paints, corners));
                continue;
            }
            return None;
        }
        if !rounded {
            return None;
        }
        let r = radius.1[0];
        let corners = at_the_header(heading.side).map(|header| if header { r } else { 0.0 });
        if found[1].is_none() && heading.start > NEAR && clipped_header(steps, heading.side, (w, h), heading.start, r).is_some() {
            found[1] = Some((*paints, corners));
            continue;
        }
        let body_corners = at_the_header(heading.side).map(|header| if header { 0.0 } else { r });
        if found[2].is_none() && heading.start > NEAR && clipped_body(steps, heading.side, (w, h), heading.start, r).is_some() {
            found[2] = Some((*paints, body_corners));
            continue;
        }
        return None;
    }
    Some(found)
}

/// The radius of the lane's corners: that of the four of the whole box, which the header and the body have at the two corners they share with it, and not at the others. `None` for parts
/// whose corners are not so, or with no whole box. With no header the body is the whole box and has all four corners.
fn radius_of(side: Side, parts: &[Option<Part>; 4], start_zero: bool) -> Option<f64> {
    let [whole, header, body, _] = parts;
    let (_, corners) = (*whole)?;
    let radius = corners[0];
    let at_the_header = at_the_header(side);
    let all = |part: &Option<Part>, rounded: [bool; 4]| {
        part.is_none_or(|(_, held)| held.iter().zip(rounded).all(|(r, rounded)| (r - if rounded { radius } else { 0.0 }).abs() <= NEAR))
    };
    let body_rounded = if start_zero { [true; 4] } else { at_the_header.map(|header| !header) };
    let held = all(whole, [true; 4]) && all(header, at_the_header) && all(body, body_rounded);
    held.then_some(radius)
}

/// The sides of a section in the frame along the header and across it from its outer side, skipping steps of no length.
fn canonical_edges(steps: &[Step], side: Side, (w, h): (f64, f64)) -> Option<Vec<Edge>> {
    let at = |p: Point| match side {
        Side::Top => (p.x, h - p.y),
        Side::Bottom => (p.x, p.y),
        Side::Left => (h - p.y, p.x),
        Side::Right => (h - p.y, w - p.x),
    };
    let mut out: Vec<Edge> = Vec::new();
    let mut pen: Option<(f64, f64)> = None;
    let mut start: Option<(f64, f64)> = None;
    for step in steps {
        match *step {
            Step::Move(p) => {
                let at = at(p);
                pen = Some(at);
                start = Some(at);
            }
            Step::Line(p) => {
                let to = at(p);
                let from = pen?;
                if (from.0 - to.0).hypot(from.1 - to.1) > NEAR {
                    out.push((from, to, None));
                }
                pen = Some(to);
            }
            Step::Arc { to, radii, sweep, .. } => {
                let to = at(to);
                let from = pen?;
                if (radii.x - radii.y).abs() > NEAR || sweep.abs() > FRAC_PI_2 + 0.05 {
                    return None;
                }
                if (from.0 - to.0).hypot(from.1 - to.1) > NEAR {
                    let radius = (radii.x + radii.y) / 2.0;
                    if radius <= NEAR {
                        return None;
                    }
                    out.push((from, to, Some(radius)));
                }
                pen = Some(to);
            }
            Step::Close => {
                let to = start?;
                let from = pen?;
                if (from.0 - to.0).hypot(from.1 - to.1) > NEAR {
                    out.push((from, to, None));
                }
                pen = Some(to);
            }
            _ => return None,
        }
    }
    Some(out)
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() <= NEAR && (a.1 - b.1).abs() <= NEAR
}

fn near_radius(radius: f64, r: f64) -> bool {
    (radius - r).abs() <= r * 0.25 + NEAR
}

/// The header of a lane with a corner larger than its title, in the frame along the header and across it, or `None` for any other run.
fn clipped_header(steps: &[Step], side: Side, (w, h): (f64, f64), start: f64, r: f64) -> Option<[f64; 4]> {
    let (b, l) = match side {
        Side::Top | Side::Bottom => (w, h),
        Side::Left | Side::Right => (h, w),
    };
    if l <= start + NEAR {
        return None;
    }
    let edges = canonical_edges(steps, side, (w, h))?;
    let (first, second, cut) = match edges.as_slice() {
        [first, top, second, cut] if top.2.is_none() && near(top.0, (r, 0.0)) && near(top.1, (b - r, 0.0)) => (first, second, cut),
        [first, second, cut] if (b - 2.0 * r).abs() <= NEAR => (first, second, cut),
        _ => return None,
    };
    let left = first.0;
    let right = second.1;
    let ends_at_start = (left.1 - start).abs() <= NEAR
        && (right.1 - start).abs() <= NEAR
        && (-NEAR..=r + NEAR).contains(&left.0)
        && ((b - r - NEAR)..=b + NEAR).contains(&right.0);
    let arced = first.2.is_some_and(|radius| near_radius(radius, r))
        && near(first.1, (r, 0.0))
        && second.2.is_some_and(|radius| near_radius(radius, r))
        && near(second.0, (b - r, 0.0));
    let cut_line = cut.2.is_none() && near(cut.0, right) && near(cut.1, left);
    (ends_at_start && arced && cut_line).then(|| at_the_header(side).map(|header| if header { r } else { 0.0 }))
}

/// The header line of a lane with no title and round corners, or `None` for any other run.
fn clipped_header_line(steps: &[Step], side: Side, (w, h): (f64, f64), r: f64) -> Option<[f64; 4]> {
    let (b, _) = match side {
        Side::Top | Side::Bottom => (w, h),
        Side::Left | Side::Right => (h, w),
    };
    let edges = canonical_edges(steps, side, (w, h))?;
    let ends = |from: (f64, f64), to: (f64, f64)| near(from, (r, 0.0)) && near(to, (b - r, 0.0)) || near(from, (b - r, 0.0)) && near(to, (r, 0.0));
    let matches = match edges.as_slice() {
        [edge] => edge.2.is_none() && ends(edge.0, edge.1),
        [] => (b - 2.0 * r).abs() <= NEAR,
        _ => false,
    };
    matches.then(|| at_the_header(side).map(|header| if header { r } else { 0.0 }))
}

/// The body of a lane with a corner larger than its title, in the frame along the header and across it, or `None` for any other run.
fn clipped_body(steps: &[Step], side: Side, (w, h): (f64, f64), start: f64, r: f64) -> Option<[f64; 4]> {
    let (b, l) = match side {
        Side::Top | Side::Bottom => (w, h),
        Side::Left | Side::Right => (h, w),
    };
    let edges = canonical_edges(steps, side, (w, h))?;
    let mut rest = edges.as_slice();
    let next = |rest: &mut &[Edge]| -> Option<Edge> {
        let (first, tail) = rest.split_first()?;
        *rest = tail;
        Some(*first)
    };
    let top = next(&mut rest)?;
    let (left_cut, right_cut) = (top.0, top.1);
    if top.2.is_some()
        || (left_cut.1 - start).abs() > NEAR
        || (right_cut.1 - start).abs() > NEAR
        || !(-NEAR..=r + NEAR).contains(&left_cut.0)
        || !((b - r - NEAR)..=b + NEAR).contains(&right_cut.0)
    {
        return None;
    }
    let arc =
        |edge: Edge, from: (f64, f64), to: (f64, f64)| edge.2.is_some_and(|radius| near_radius(radius, r)) && near(edge.0, from) && near(edge.1, to);
    let top_right = next(&mut rest)?;
    if !arc(top_right, (right_cut.0, start), (b, r)) {
        return None;
    }
    if rest.first().is_some_and(|edge| edge.2.is_none()) {
        let edge = next(&mut rest)?;
        if (edge.0.0 - b).abs() > NEAR || (edge.1.0 - b).abs() > NEAR || !near(edge.0, (b, r)) || !near(edge.1, (b, l - r)) {
            return None;
        }
    }
    let bottom_right = next(&mut rest)?;
    if !arc(bottom_right, (b, l - r), (b - r, l)) {
        return None;
    }
    if rest.first().is_some_and(|edge| edge.2.is_none()) {
        let edge = next(&mut rest)?;
        if !near(edge.0, (b - r, l)) || !near(edge.1, (r, l)) {
            return None;
        }
    }
    let bottom_left = next(&mut rest)?;
    if !arc(bottom_left, (r, l), (0.0, l - r)) {
        return None;
    }
    if rest.first().is_some_and(|edge| edge.2.is_none()) {
        let edge = next(&mut rest)?;
        if !near(edge.0, (0.0, l - r)) || !near(edge.1, (0.0, r)) {
            return None;
        }
    }
    let top_left = next(&mut rest)?;
    if !arc(top_left, (0.0, r), (left_cut.0, start)) || !rest.is_empty() {
        return None;
    }
    Some(at_the_header(side).map(|header| if header { 0.0 } else { r }))
}

/// The box of a section that is one straight line.
fn line(steps: &[Step]) -> Option<Rect> {
    let [Step::Move(a), Step::Line(b)] = steps else { return None };
    Some(Rect::from_points(*a, *b))
}

/// The keys that name the lane, first in its cell's style: `swimlane`, `horizontal=0` for a heading at a side, `startSize`, and the corners: those the outline draws, else the
/// shape's `Rounding`.
pub(super) fn keys(lane: &Lane, rounding: f64, style: &mut Vec<(&'static str, String)>) {
    let mut keys: Vec<(&'static str, String)> = vec![("swimlane", String::new())];
    if matches!(lane.side, Side::Left | Side::Right) {
        keys.push(("horizontal", "0".to_owned()));
    }
    keys.push(("startSize", number(lane.start * PX)));
    keys.extend(corner_keys(if lane.radius > NEAR { lane.radius } else { rounding }));
    if lane.radius > lane.start + NEAR {
        keys.push(("swimlaneCorners", "1".to_owned()));
    }
    style.splice(0..0, keys);
}

/// The keys of corners of the radius `radius`, in drawing units: round ones by their length, and `rounded=0` for square ones.
pub(super) fn corner_keys(radius: f64) -> Vec<(&'static str, String)> {
    if radius > 0.0 {
        vec![("rounded", "1".to_owned()), ("absoluteArcSize", "1".to_owned()), ("arcSize", number(radius * 2.0 * PX))]
    } else {
        vec![("rounded", "0".to_owned())]
    }
}

/// The fill keys of the lane ([`fill_parts`]), and `swimlaneLine=0` when nothing inside the box has a line.
pub(super) fn fill(mapper: &mut Mapper<'_, '_>, sheet: &SheetRef, shape: &diacraft_doc::Shape, lane: &Lane, style: &mut Vec<(&'static str, String)>) {
    if lane.start <= NEAR && !lane.header_filled && !lane.body_filled {
        mapper.fill(sheet, shape, &[], style);
    } else {
        fill_parts(mapper, sheet, shape, (lane.header_filled, lane.body_filled), style);
    }
    if !lane.inner_line {
        style.push(("swimlaneLine", "0".to_owned()));
    }
}

/// The fill keys of a shape with a title: the title's colour in `fillColor`, or `none`, and in `swimlaneFillColor` the body's when it is filled, the title's colour or, under a title
/// with no fill, its own.
pub(super) fn fill_parts(
    mapper: &mut Mapper<'_, '_>,
    sheet: &SheetRef,
    shape: &diacraft_doc::Shape,
    (title, body): (bool, bool),
    style: &mut Vec<(&'static str, String)>,
) {
    if title {
        mapper.fill(sheet, shape, &[], style);
    } else {
        style.push(("fillColor", "none".to_owned()));
    }
    if body && title {
        let colour = style.iter().rev().find(|(key, _)| *key == "fillColor").map(|(_, value)| value.clone());
        style.extend(colour.filter(|colour| colour != "none").map(|colour| ("swimlaneFillColor", colour)));
    } else if body {
        mapper.body_fill(sheet, shape, style);
    }
}

/// Makes the text block of the shape at `node` the heading of its lane, if it is one: draw.io's `swimlane` has its title there, so the block says no place and no offset, and it is
/// not moved.
pub(super) fn title(reader: &Reader<'_>, node: &Node, sheet: &SheetRef, hidden: bool, blank: bool, block: &mut Block) {
    let place = of(reader, node, sheet, hidden).map(|lane| lane.long).or_else(|| table_heading(reader, node, sheet, hidden));
    if let Some(long) = place {
        (block.outside, block.inset, block.moved, block.quarter, block.heading) = (None, None, false, false, !blank);
        (block.unwrapped, block.aligned) = (long.is_some(), long);
    }
}

/// Where the title of a `table` that is written with a title bar stands along its side, as [`Lane::long`] says it; `None` for any other shape and for a title that is not in the
/// bar. A table that is written as what it shows keeps the place of its words in its box.
fn table_heading(reader: &Reader<'_>, node: &Node, sheet: &SheetRef, hidden: bool) -> Option<Option<&'static str>> {
    if !titled(reader, sheet, hidden) {
        return None;
    }
    let (w, h) = (reader.number(sheet, "Width"), reader.number(sheet, "Height"));
    let heading = heading(reader, node, sheet, (w, h), false)?;
    let depth = if heading.side == Side::Left { w } else { h };
    (matches!(heading.side, Side::Top | Side::Left) && heading.start < depth - NEAR).then_some(heading.long)
}

/// The flips, `(flipH, flipV)`, that the heading at the far side of a group gives its cell past the shape's own.
fn far_flips(reader: &Reader<'_>, sheet: &SheetRef, hidden: bool) -> (bool, bool) {
    let SheetRef::Shape(at) = sheet else { return (false, false) };
    let node = Node::of(at.clone());
    if !is_group(reader, &node) {
        return (false, false);
    }
    match of(reader, &node, sheet, hidden).map(|lane| lane.side) {
        Some(Side::Right) => (true, false),
        Some(Side::Bottom) => (false, true),
        _ => (false, false),
    }
}

/// What turns a share of the box, from the top left, into the share as the flips of a far heading leave it in the cell.
pub(super) fn far_mirror(reader: &Reader<'_>, sheet: &SheetRef, hidden: bool) -> impl Fn((f64, f64)) -> (f64, f64) + use<> {
    let (x, y) = far_flips(reader, sheet, hidden);
    move |(across, down)| (if x { 1.0 - across } else { across }, if y { 1.0 - down } else { down })
}

/// Adds the flips of a far heading to the flips the cell has: two flips of a kind take each other away.
pub(super) fn add_flips(lane: &Lane, style: &mut Vec<(&'static str, String)>) {
    let key = match lane.side {
        Side::Right => "flipH",
        Side::Bottom => "flipV",
        Side::Left | Side::Top => return,
    };
    match style.iter().position(|(held, _)| *held == key) {
        Some(at) => {
            style.remove(at);
        }
        None => style.push((key, "1".to_owned())),
    }
}
