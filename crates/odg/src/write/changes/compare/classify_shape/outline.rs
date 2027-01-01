//! What a save writes of the outline of a shape of the file: the edit that a resize or another rounding alone makes of it, and the rows that ride beside a path.

mod line_of_the_file;

use std::sync::Arc;

use diacraft_doc::{CellName, Cells, FACES_ROW, RawNode, Section, SectionKey, Shape, Sheet};

use super::super::{Node, Pair};
use super::ShapeEdits;
use crate::ext::native::frame_of_master::{has_its_masters_turn, is_moved};
use crate::read::elements::stretch;
use crate::write::WriteWork;
use crate::write::elements::geometry::flat::is_flat;
use crate::write::elements::geometry::shown::stand_in;
use crate::write::elements::shapes::AsRead;
use crate::write::elements::{geometry, own};
use crate::write::styling::held::{counts_in_the_frame, is_drawn_from_its_type};
pub(super) use line_of_the_file::check_its_element_draws_it;
pub(in crate::write::changes::compare) use line_of_the_file::is_drawn_otherwise;

/// The flags of an outline that say what is drawn of it.
const DRAWN_FLAGS: [&str; 3] = ["NoFill", "NoLine", "NoShow"];

/// The flags of an outline that say what the pointer does with it, which no file of another program has.
const POINTER_FLAGS: [&str; 2] = ["NoSnap", "NoQuickDrag"];

/// The local name of the element that the file has the shape as, for a shape that an `.odg` reader made of one.
fn element_of(pair: &Pair<'_>) -> Option<String> {
    AsRead::of(pair.file).ok().map(|read| read.element)
}

/// Whether the edit is one of the rows alone, and of no modifier.
fn is_of_the_rows(edits: &ShapeEdits) -> bool {
    edits.geo.as_ref().is_some_and(|geo| geo.outline && geo.modifiers.is_empty())
}

/// Takes the edit of the rows out of what is written in the markup and into DiaCraft's data.
fn into_data(pair: &Pair<'_>, edits: &mut ShapeEdits, work: &mut WriteWork) {
    edits.geo = None;
    let delta = edits.delta.get_or_insert_with(own::Tier2Delta::default);
    own::geometry_into_delta(&pair.base.shape.sheet, &pair.doc.shape.sheet, delta, &mut work.cells_compared);
}

/// **A change of an outline that no path says rides in DiaCraft's data alone.** The first save of such a shape wrote a rectangle in its place for other programs, with the rows beside it, and a change of the
/// rows (the weight of a line that a point stands by, which another variant of the theme gives) leaves the rectangle as it is. A shape whose outline the file does say is given no such rectangle: a change that
/// no path says is refused where it is written. **A flat shape is given one** ([`is_flat`]), and its change is written where the rectangle is another now, filled or stroked as it was not.
pub(super) fn said_by_no_path(pair: &Pair<'_>, edits: &mut ShapeEdits, work: &mut WriteWork) {
    let (b, d) = (&pair.base.shape.sheet, &pair.doc.shape.sheet);
    if !is_of_the_rows(edits)
        || element_of(pair).as_deref() != Some("custom-shape")
        || (is_flat(d) && stand_in(b) != stand_in(d))
        || !(has_no_path(pair.doc, pair, work) && has_no_path(pair.base, pair, work))
    {
        return;
    }
    into_data(pair, edits, work);
}

/// **A change of the rows of a line rides in DiaCraft's data**, as the rows of a new line do: a `draw:line` and a `draw:connector` have no outline that says a figure along them. (One that an outline says now is
/// written anew: `replaced::other_element`. The path of a connector is written by [`super::route_change`].)
pub(super) fn rows_of_a_line(pair: &Pair<'_>, edits: &mut ShapeEdits, work: &mut WriteWork) {
    if !is_of_the_rows(edits) || !own::is_segment(pair.base.shape) {
        return;
    }
    if matches!(element_of(pair).as_deref(), Some("line" | "connector")) {
        edits.rows_ride = true;
        into_data(pair, edits, work);
    }
}

/// What the flag `name` of an outline says: the formula that gives it, and whether it is set.
fn flag<'s>(section: &'s Section, name: &str) -> (Option<&'s str>, bool) {
    let cell = section.cells.get(name);
    (cell.and_then(|cell| cell.formula.text()), cell.and_then(|cell| cell.value.as_ref()?.number()).is_some_and(|value| value != 0.0))
}

/// The outlines of a sheet.
fn outlines(sheet: &Sheet) -> impl Iterator<Item = &Section> {
    sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").map(|section| &**section)
}

/// **A flag that draws nothing rides in DiaCraft's data**, and the outline stays as the file has it: `NoSnap`, `NoQuickDrag`, and a formula of another flag that gives what the flag was. (The points of a
/// polygon and a path are written again with the rows beside them, and the rows of a line ride whole.) A flag that draws another outline is an edit of the outline.
pub(super) fn undrawn_flags(pair: &Pair<'_>, edits: &mut ShapeEdits, work: &mut WriteWork) {
    let written_with_its_rows = |element: &str| matches!(element, "polygon" | "polyline" | "path" | "line" | "connector");
    if is_of_the_rows(edits) && element_of(pair).is_some_and(|element| !written_with_its_rows(&element)) && draws_the_same(pair, work) {
        into_data(pair, edits, work);
    }
}

/// Whether the outlines of the shape are the ones the file was read with but for flags that draw nothing.
fn draws_the_same(pair: &Pair<'_>, work: &mut WriteWork) -> bool {
    let bare = |section: &Section| Section { cells: Cells::new(), ..section.clone() };
    let (was, now) = (&pair.base.shape.sheet, &pair.doc.shape.sheet);
    outlines(was).count() == outlines(now).count()
        && outlines(was).zip(outlines(now)).all(|(was, now)| {
            let others = |section: &Section| section.cells.keys().filter(|name| !is_flag(name.as_str())).count();
            others(was) == 0
                && others(now) == 0
                && DRAWN_FLAGS.iter().all(|name| flag(was, name).1 == flag(now, name).1)
                && own::section_same(&bare(was), &bare(now), &mut work.cells_compared)
        })
}

fn is_flag(name: &str) -> bool {
    DRAWN_FLAGS.contains(&name) || POINTER_FLAGS.contains(&name)
}

/// Whether a flag of the route of a connector says something else than when the file was read. **No path says a flag**, so the route is written with its rows beside it ([`super::route_rows`]).
pub(super) fn route_flags_changed(pair: &Pair<'_>) -> bool {
    let (was, now) = (&pair.base.shape.sheet, &pair.doc.shape.sheet);
    let differs = |was: &Section, now: &Section| DRAWN_FLAGS.iter().chain(&POINTER_FLAGS).any(|name| flag(was, name) != flag(now, name));
    outlines(was).zip(outlines(now)).any(|(was, now)| differs(was, now))
}

/// Whether an outline of the sheet has a flag that no path says and that is not what a reader makes of one: a `NoSnap` or a `NoQuickDrag` that is set, or a formula in any flag.
pub(super) fn has_unsaid_flags(sheet: &Sheet) -> bool {
    outlines(sheet).any(|section| {
        POINTER_FLAGS.iter().any(|name| flag(section, name).1) || DRAWN_FLAGS.iter().chain(&POINTER_FLAGS).any(|name| flag(section, name).0.is_some())
    })
}

/// Whether no path says the outline of `node`, a shape of the page of `pair`. A step for each row.
fn has_no_path(node: &Node<'_>, pair: &Pair<'_>, work: &mut WriteWork) -> bool {
    let sheet = &node.shape.sheet;
    let rows = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").map(|s| s.rows.len()).fold(0, usize::saturating_add);
    work.cells_compared = work.cells_compared.saturating_add(rows as u64);
    let side = |name: &str| own::cell_number(&pair.page.sheet, name).unwrap_or(0.0);
    let window = geometry::PageWindow::of(sheet, &node.outer, (side("PageWidth"), side("PageHeight")));
    geometry::written_outline(sheet, window).is_err()
}

/// **The edit of the outline that a resize, another rounding or another value of a cell from the master alone makes** ([`own::resized_outline`]), where the comparison of the cells found none
/// (`found`). Only a custom shape of the file is asked: a rectangle, an ellipse or a group has no path to write (a new outline of those is refused in words), and a connector (`connector`) has a route.
pub(super) fn resized(pair: &Pair<'_>, connector: bool, found: Option<own::GeoEdit>, work: &mut WriteWork) -> Option<own::GeoEdit> {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    if found.is_some() || connector || element_of(pair).as_deref() != Some("custom-shape") {
        return found;
    }
    let steps = &mut work.cells_compared;
    let may_differ = own::may_outgrow_its_path(b, d) || own::inherited_outline_moved(&b.sheet, &d.sheet, steps);
    let outgrown = may_differ.then(|| own::resized_outline(&b.sheet, &d.sheet, steps)).flatten();
    outgrown.or_else(|| said_by_the_frame(b, d))
}

/// Whether what DiaCraft's data says of the outlines and the frame that the shape has from its master is to be made again, though the shape has no other change (item 8, and
/// R31, item 10): the master's outline or the formulas of its frame are others than the file has, the shape stands in another group, whose master is another, a cell of its outline shows another value,
/// or one of its frame does, or has its formula from the master no more.
pub(super) fn is_said_anew(pair: &Pair<'_>, work: &mut WriteWork) -> bool {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    if !pair.in_file || own::is_group(d) || own::is_segment(d) || (d.master.is_none() && d.master_shape.is_none()) {
        return false;
    }
    let regrouped = pair.moved && d.master.is_none();
    // (The data says a turn as the page shows it.)
    let turned_about = pair.base.outer_turn != pair.doc.outer_turn && has_its_masters_turn(&d.sheet);
    let of_the_frame = turned_about || is_moved(&b.sheet, &d.sheet);
    pair.doc.of_changed_master || regrouped || of_the_frame || own::inherited_outline_moved(&b.sheet, &d.sheet, &mut work.cells_compared)
}

/// **The edit of a resized shape whose geometry element says another outline for each size of the frame**. One whose view box counts in hundredths of a millimetre of the frame
/// has the box given a size, and nothing else of the outline is written. One that says its outline by its type alone has the path written that the shape draws.
fn said_by_the_frame(b: &Shape, d: &Shape) -> Option<own::GeoEdit> {
    if !own::is_resized(&b.sheet, &d.sheet) {
        return None;
    }
    let geometry = b.ext.get()?.odf.kept.kept.iter().find_map(|kept| match &kept.node {
        RawNode::Element(e) if e.name.rsplit(':').next() == Some("enhanced-geometry") => Some(e),
        _ => None,
    })?;
    let outline = is_drawn_from_its_type(geometry);
    (outline || counts_in_the_frame(geometry)).then(|| own::GeoEdit { sheet: Arc::clone(&d.sheet), outline, modifiers: Vec::new() })
}

/// The shape of the master that a shape with data in the file stands for. A group's outline and its frame are in no data of a style.
pub(super) fn of_master(pair: &Pair<'_>) -> Option<Arc<Shape>> {
    let shape = pair.doc.shape;
    if !pair.in_file || (shape.master.is_none() && shape.master_shape.is_none()) || own::is_group(shape) {
        return None;
    }
    let step = pair.resolver.master_step(&pair.places.at(pair.page, shape.id)?).ok()??;
    pair.resolver.shape(&step.shape).cloned()
}

/// An outline the file's path does not give back rides in DiaCraft's data.
pub(in crate::write::changes::compare) fn carried_outline(
    pair: &Pair<'_>,
    geo: &Option<own::GeoEdit>,
    delta: Option<own::Tier2Delta>,
    work: &mut WriteWork,
) -> Option<own::Tier2Delta> {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    // **An outline the file's path does not give back rides in DiaCraft's data**: a custom shape's section a formula hides or a coordinate a formula gives is written as the
    // path its values draw, and its sections are carried, formulas and all.
    // Nor can a polygon's or a polyline's points, or a path, say a flag or a formula of their rows. (A segment's frame is carried whole where it is written.)
    let lost = |element: &str| match element {
        "custom-shape" => !geometry::file_outline(&d.sheet).is_ok_and(|(_, reader)| reader),
        "polygon" | "polyline" | "path" => !d.sheet.cells.has_end("BeginX") && !geometry::plain_form::plain_form(&d.sheet, element),
        _ => false,
    };
    // (A line with no end is written by where it stands on the page, which is not asked here: its rows ride, as any the path does not give back. An outline the save cannot write is refused there.)
    if !geo.as_ref().is_some_and(|g| g.outline) {
        return delta;
    }
    let delta = with_the_box(&d.sheet, with_faces(&d.sheet, delta));
    if element_of(pair).is_some_and(|element| lost(&element)) {
        let mut carried = delta.unwrap_or_default();
        own::geometry_into_delta(&b.sheet, &d.sheet, &mut carried, &mut work.cells_compared);
        (!carried.is_empty()).then_some(carried)
    } else {
        delta
    }
}

/// **The row of the faces rides beside an outline that is written anew** (item 4): the new path has the faces in a set with no fill, of which a read makes no such row. The
/// `User` section goes whole, as any that is carried.
fn with_faces(sheet: &Sheet, delta: Option<own::Tier2Delta>) -> Option<own::Tier2Delta> {
    let user = sheet.section(&SectionKey::new(crate::sections::USER, None));
    let Some(user) = user.filter(|user| user.rows.iter().any(|row| row.name.as_deref() == Some(FACES_ROW))) else { return delta };
    let mut carried = delta.unwrap_or_default();
    carry_section(&mut carried, user);
    Some(carried)
}

/// **What reads the box of a path that stretched rides beside an outline that is written anew** (item 6): the new path states no stretch, so a read makes no row of the box, and
/// none of the formulas over it. The `User` section, the handles' and the glue points' go whole, and the cells of the text block with them.
fn with_the_box(sheet: &Sheet, delta: Option<own::Tier2Delta>) -> Option<own::Tier2Delta> {
    let section = |name: &str| sheet.section(&SectionKey::new(name, None));
    let of_the_box = |user: &Arc<Section>| user.rows.iter().any(|row| row.name.as_deref().is_some_and(|name| name.starts_with(stretch::ROWS)));
    if !section(crate::sections::USER).is_some_and(of_the_box) {
        return delta;
    }
    let mut carried = delta.unwrap_or_default();
    for held in [crate::sections::USER, crate::sections::CONTROL, "Connection"].into_iter().filter_map(section) {
        carry_section(&mut carried, held);
    }
    for name in geometry::text_block::BLOCK_CELLS.map(CellName::new) {
        if let Some(cell) = sheet.cells.get(&name) {
            own::carry(&mut carried, &name, Some(cell));
        }
    }
    Some(carried)
}

/// Puts the section into what is carried, where it is not there yet.
fn carry_section(carried: &mut own::Tier2Delta, section: &Arc<Section>) {
    if !carried.sections.iter().any(|s| s.name == section.name && s.ix == section.ix) {
        carried.sections.push(Arc::clone(section));
    }
}
