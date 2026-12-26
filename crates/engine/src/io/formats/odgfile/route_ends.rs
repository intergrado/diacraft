//! What the ends of the right-angled connectors of a drawing stand on, for the `.odg` writer to say how far their legs are from where LibreOffice puts them itself
//! (`diacraft_odg::WriteOptions::route_ends`, `draw:line-skew`).
//!
//! The writer reads the cells as they are; where a connector leaves a shape and the box of all the shape paints take the engine's readers. Only the shapes that the file does not hold as they
//! are now are asked about: the writer leaves the route of every other connector as the file has it. A connector about which anything is not known has no entry, and gets no skew.

mod painted;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Owner, Page, Shape, ShapeRef};
use diacraft_odg::{GluedEnd, LineSpacings, RouteEnd, RouteEnds, RouteWay, ShapeIndex};
use diacraft_render::with_text_measurer;

use super::flatten::Flat;
use crate::draw::{OdgStand, OdgStands, Reader, find_named};
use crate::formatting::{LookReader, look_eval_ctx};
use crate::snap::geometry::Budget;
use painted::{Overflow, Painter, holds_words};

/// The most characters of the shapes' words that one save lays out for this.
const MOST_CHARS: usize = 2_000_000;

/// The connectors of one page that a save may write a route for.
struct Routed<'d> {
    page: &'d Page,
    connectors: Vec<(ShapeRef, &'d Shape)>,
    /// The shape and the `ToPart` each end is glued to, its begin first, by the `ID` of the connector.
    glue: HashMap<u32, [Option<(u32, u32)>; 2]>,
    /// Where the shapes they are glued to are.
    targets: HashMap<u32, ShapeRef>,
}

impl<'d> Routed<'d> {
    /// The one-dimensional shapes of `page` in the shapes at its top that the page `held` of the file does not hold as they are. `None` for a page with none.
    fn of(doc: &Document, page: &'d Arc<Page>, held: Option<&Arc<Page>>) -> Option<Routed<'d>> {
        if held.is_some_and(|held| Arc::ptr_eq(held, page)) {
            return None;
        }
        let same: HashSet<*const Shape> = held.map(|held| held.shapes.iter().map(Arc::as_ptr).collect()).unwrap_or_default();
        let mut connectors = Vec::new();
        let mut stack: Vec<(ShapeRef, &'d Arc<Shape>)> = Vec::new();
        for (place, shape) in page.shapes.iter().enumerate().filter(|(_, shape)| !same.contains(&Arc::as_ptr(shape))) {
            stack.push((ShapeRef::top(Owner::Page(page.id), u32::try_from(place).ok()?), shape));
        }
        while let Some((at, shape)) = stack.pop() {
            if shape.del || at.path.len() > MAX_SHAPE_DEPTH {
                continue;
            }
            for (place, member) in shape.children.iter().enumerate() {
                stack.push((at.child(u32::try_from(place).ok()?), member));
            }
            // An end of a connector is always a cell of its own.
            if shape.sheet.cells.contains_key("BeginX") {
                connectors.push((at, &**shape));
            }
        }
        if connectors.is_empty() {
            return None;
        }
        Routed::glued(doc, page, connectors)
    }

    /// The connectors `ids` of `page`.
    fn among(doc: &'d Document, page: &'d Page, ids: &HashSet<u32>) -> Option<Routed<'d>> {
        let found = find_named(doc, page.id, ids).ok()?;
        let connectors = found.into_values().filter_map(|at| doc.shape(&at).map(|shape| (at, &**shape))).collect();
        Routed::glued(doc, page, connectors)
    }

    /// The connectors `connectors` of `page`, with what they are glued to.
    fn glued(doc: &Document, page: &'d Page, connectors: Vec<(ShapeRef, &'d Shape)>) -> Option<Routed<'d>> {
        let glue = glue_of(page, &connectors.iter().map(|(_, connector)| connector.id).collect());
        let wanted: HashSet<u32> = glue.values().flatten().flatten().map(|(to, _)| *to).collect();
        let targets = find_named(doc, page.id, &wanted).ok()?;
        Some(Routed { page, connectors, glue, targets })
    }
}

/// What the ends of the right-angled connectors of `doc`, the drawing the writer is given, stand on. `held` is the index of the file the save goes into, page for page, and `flat` what the
/// flattening worked out.
pub(super) fn route_ends(doc: &Document, held: Option<&ShapeIndex>, flat: &Flat) -> RouteEnds {
    let pages = doc.pages.iter().enumerate();
    let routed: Vec<Routed<'_>> = pages.filter_map(|(at, page)| Routed::of(doc, page, held_page(held, at))).collect();
    work_out(doc, &routed, flat)
}

/// What the ends of the right-angled connectors `ids` stand on, by the place of their page in `doc`: a drawing just read, for the skews its file says. `flat` holds what its shapes show of the
/// effects they do not hold themselves.
pub(super) fn ends_of(doc: &Document, ids: &HashMap<usize, HashSet<u32>>, flat: &Flat) -> RouteEnds {
    let routed: Vec<Routed<'_>> = ids.iter().filter_map(|(at, ids)| Routed::among(doc, doc.pages.get(*at)?, ids)).collect();
    work_out(doc, &routed, flat)
}

/// What the ends of the connectors `routed` stand on, with the words of the shapes laid out when there are any.
fn work_out(doc: &Document, routed: &[Routed<'_>], flat: &Flat) -> RouteEnds {
    if routed.is_empty() {
        return RouteEnds::default();
    }
    let has_words = |routed: &Routed<'_>| routed.targets.values().filter_map(|at| doc.shape(at)).any(|shape| shows_words(shape));
    if routed.iter().any(has_words) {
        let fonts = crate::measure::renderer_fonts();
        return with_text_measurer(doc, &fonts, |measurer| {
            let overflow = |at: &ShapeRef, per_inch: f64| measurer.fit(at, &[], 1.0 / per_inch).map(|fit| fit.overflow);
            answers(doc, routed, flat, Some(&overflow))
        });
    }
    answers(doc, routed, flat, None)
}

/// The page of the file at the place `at`, as the drawing held it when it was read or last saved.
fn held_page(held: Option<&ShapeIndex>, at: usize) -> Option<&Arc<Page>> {
    held?.page(at)?.held_page().map(diacraft_odg::HeldPage::page)
}

/// Whether `shape` or a member of it may show words.
fn shows_words(shape: &Shape) -> bool {
    let mut stack = vec![(shape, 0_usize)];
    while let Some((shape, depth)) = stack.pop() {
        if holds_words(shape) || depth > MAX_SHAPE_DEPTH {
            return true;
        }
        stack.extend(shape.children.iter().map(|member| (&**member, depth.saturating_add(1))));
    }
    false
}

/// What the ends of the connectors `routed` stand on.
fn answers(doc: &Document, routed: &[Routed<'_>], flat: &Flat, overflow: Option<&Overflow<'_>>) -> RouteEnds {
    let (reader, spacings) = (Reader::new(doc), LineSpacings::of(doc));
    let mut eval = look_eval_ctx();
    let look = LookReader::new(doc, &mut eval);
    let per_inch = diacraft_odg::drawing_inches_per_paper_inch(doc);
    let says_width = diacraft_odg::default_line_width_is_said(doc);
    let mut out = HashMap::new();
    let mut chars_left = MOST_CHARS;
    for Routed { page, connectors, glue, targets } in routed {
        let budget = Budget::page();
        let mut painter = Painter { reader: &reader, look: &look, overflow, flat, page: page.id, per_inch, says_width, budget, chars_left };
        let mut boxes: HashMap<u32, Option<[f64; 4]>> = HashMap::new();
        let mut stands = OdgStands::new(&reader, page.id, per_inch);
        for (at, connector) in connectors {
            let glued = glue.get(&connector.id).copied().unwrap_or_default();
            let Some([begin, end]) = stands.of(targets, at, glued) else { continue };
            let [start_room, end_room] = spacings.of_connector(connector);
            let mut glued = |stand: Option<OdgStand>, room: (f64, f64)| {
                let Some(stand) = stand else { return Some(RouteEnd::Free) };
                let painted = *boxes.entry(stand.target).or_insert_with(|| {
                    let round = painter.painted(targets.get(&stand.target)?)?;
                    Some([round.x0, round.y0, round.x1, round.y1])
                });
                Some(RouteEnd::Glued(GluedEnd {
                    at: (stand.at.0 / per_inch, stand.at.1 / per_inch),
                    standard_way: stand.standard_way.map(way),
                    own_way: stand.own_way.map(way),
                    painted: painted?,
                    room,
                }))
            };
            if let (Some(start), Some(end)) = (glued(begin, start_room), glued(end, end_room)) {
                out.insert((page.id, connector.id), [start, end]);
            }
        }
        chars_left = painter.chars_left;
    }
    Arc::new(out)
}

/// The direction a unit vector along an axis of the page is, y up.
fn way((x, y): (f64, f64)) -> RouteWay {
    if y > 0.5 {
        RouteWay::Up
    } else if x > 0.5 {
        RouteWay::Right
    } else if y < -0.5 {
        RouteWay::Down
    } else {
        RouteWay::Left
    }
}

/// The shape and the `ToPart` each end of `connectors` is glued to, the first `Connect` row of an end being the one that counts. A row that says no part has 0, which is none.
fn glue_of(page: &Page, connectors: &HashSet<u32>) -> HashMap<u32, [Option<(u32, u32)>; 2]> {
    let mut glue: HashMap<u32, [Option<(u32, u32)>; 2]> = HashMap::new();
    for row in page.connects.iter().filter(|row| connectors.contains(&row.from_sheet)) {
        let [begin, end] = glue.entry(row.from_sheet).or_default();
        let place = match row.from_cell.as_deref() {
            Some("BeginX" | "BeginY") => begin,
            Some("EndX" | "EndY") => end,
            _ => continue,
        };
        place.get_or_insert((row.to_sheet, row.to_part.unwrap_or(0)));
    }
    glue
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/route_ends/tests.rs"]
mod tests;
