//! **Which real outlines of polylines a save writes**. A read keeps at most [`Limits::max_items`] items of a drawing, and each point of a path is a row and two cells of the model
//! it makes, with their formulas. A drawing with outlines of hundreds of thousands of points written as paths is a file the writer cannot read back, so the save would be refused, where the shapes
//! written as rectangles (as they were before `PolylineTo` rows were written) save. So the shapes get their real outlines in the order of the pages until the room for points is used, and the ones
//! after it are written as rectangles with their own outlines carried in DiaCraft's data. The outlines counted are those of `PolylineTo` rows and those of rows written by their values
//! ([`ends_by_value`]), which are rectangles too without the room. A drawing with neither is written as it was.
//!
//! **Two steps, so that an ordinary save pays nothing.** A drawing that is well within a read by a pessimistic count ([`surely_fits`]) is written once, every outline real. Only a drawing above
//! that is measured: written once with every polyline outline a rectangle, that file read, and written again with the outlines that fit beside what the read took ([`past_the_room`]). Where the outlines
//! are few ([`are_few`]) the file with them is the one that is read, and it is the save. A read that refuses
//! the real outlines all the same, or a limit of the save met in writing them ([`past_what_a_save_may_take`]), gives the rectangles, which is the file the writer made before it wrote `PolylineTo` rows.

mod share_texts;

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_container::XmlError;
use diacraft_doc::{Cell, Document, Owner, Resolver, Row, Section, Shape, ShapeList, ShapeRef, Sheet};
use diacraft_geom::Polyline as Vertices;

use crate::ext::native::as_master::MasterOutlines;
use crate::read::scope::Scope;
use crate::read::{ITEM_BYTES, ITEMS_PER_CELL, cost};
use crate::write::elements::geometry::shown::ends_by_value;
use crate::write::save::counted_read::read_made_by;
use crate::write::save::gate::growth;
use crate::write::{PAST_A_LIMIT, WALK_BYTES, WriteError, WriteWork};
use crate::{Form, LimitKind, Limits, OdgError, WriteOptions, index};
use share_texts::ShareTexts;

/// What a read charges for one point of a path beside its formulas: the row it makes and its two cells (`read::cost::ROW` and twice `read::ITEMS_PER_CELL`: 21 and 8, the 29 the reader's refusal
/// words give). The figure is the reader's own, so that the two cannot drift apart. The two formulas add nothing where the read keeps their texts, and 18 where it does not, 22 below 0
/// ([`ShareTexts`]): a plan of a hundred kinds of crops takes 39 to 42 items a point.
pub(crate) const ITEMS_PER_POINT: usize = cost::ROW + 2 * ITEMS_PER_CELL;

/// What a read charges for the text of a point in the path, whose bytes the outline is told by (`read::kept::outputs`): about half an item for numbers of two decimals.
const TEXT_OF_A_POINT: usize = 1;

/// What a read charges for a `Geometry` section beside its rows: the section, and the cell that says it has no fill or no line.
const SECTION: usize = cost::SECTION + cost::SECTION_CELLS + ITEMS_PER_CELL;

/// The items of the rectangle a shape is written as in place of its outline: a section with a move, three lines and the line that closes it. The file of outlines does not have them.
const STAND_IN: usize = cost::SECTION + 5 * ITEMS_PER_POINT;

/// The room kept for what a read of a real file takes beyond the file of rectangles and its path points: a sixty-fourth of the items a read may take.
const MARGIN_PART: usize = 64;

/// **How many times the model's own figures ([`model_items`]) the cheap count takes a read of the drawing for.** A read of the file of rectangles of drawings of the stencils' crops takes 2.85 to 3.18
/// times the figures (100 fruit trees 2.85, 100 of Curly Endive, the densest crop, 2.91, 100 vegetables of every kind 3.00, 100 of Bibb Lettuce 3.18), their formulas charged by their parse and their
/// data read back beside their paths. The sixteenth [`surely_fits`] leaves holds the rest; a file it is wrong of is measured after all, when its read is refused.
const SURELY_TIMES: usize = 3;

/// A shape with an outline of polylines or of values: its page's place in the document, its `ID`, and the items a read takes for its outline more than for a rectangle.
pub(crate) type Polyline = (usize, u32, usize);

/// The shapes with `PolylineTo` rows or rows written by their values, pages in order, each page's shapes in order and a group before its members: the order a save writes them in, and a read
/// meets their texts in.
pub(crate) fn polylines(doc: &Document) -> Vec<Polyline> {
    polylines_but(doc, |_, _| HashSet::new())
}

/// [`polylines`] as a read of a file of the form `form` takes them. **An outline that is the master's costs the read of a package nothing**: the item on the shape's style says whose it is, and the
/// read takes the master's in the place of the points of the path. A flat drawing has no such item.
pub(crate) fn polylines_to_read(doc: &Document, form: Form) -> Vec<Polyline> {
    if form == Form::Flat {
        return polylines(doc);
    }
    let (resolver, mut outlines) = (Resolver::new(doc), MasterOutlines::default());
    polylines_but(doc, |at, shape| {
        // (An item is of a box, and a line has none.)
        if (shape.master.is_none() && shape.master_shape.is_none()) || shape.sheet.cells.has_end("BeginX") {
            return HashSet::new();
        }
        let step = resolver.master_step(at).ok().flatten();
        let master = step.and_then(|step| resolver.shape(&step.shape));
        master.map_or_else(HashSet::new, |master| outlines.of_the_master(shape, master))
    })
}

/// [`polylines`] without the outlines that `but` names by their numbers for a shape at its place.
fn polylines_but(doc: &Document, mut but: impl FnMut(&ShapeRef, &Shape) -> HashSet<Option<u32>>) -> Vec<Polyline> {
    let mut shapes: Vec<Polyline> = Vec::new();
    let mut texts = ShareTexts::default();
    for (page_at, page) in doc.pages.iter().enumerate() {
        let mut stack = below(&page.shapes, &[]);
        while let Some((shape, path)) = stack.pop() {
            stack.extend(below(&shape.children, &path));
            if !holds_such_a_row(&shape.sheet, &HashSet::new()) {
                continue;
            }
            let of_the_master = but(&ShapeRef { owner: Owner::Page(page.id), path }, shape);
            if let Some(items) = path_items(&shape.sheet, &of_the_master, &mut texts) {
                shapes.push((page_at, shape.id, items));
            }
        }
    }
    shapes
}

/// The shapes of a list with their places on the page, the last first; `path` is the place of what holds the list.
fn below<'d>(list: &'d ShapeList, path: &[u32]) -> Vec<(&'d Shape, Vec<u32>)> {
    let place = |at: usize| path.iter().copied().chain(u32::try_from(at)).collect();
    let mut shapes: Vec<(&Shape, Vec<u32>)> = list.iter().enumerate().map(|(at, shape)| (&**shape, place(at))).collect();
    shapes.reverse();
    shapes
}

/// The outlines of a sheet but for those that `of_the_master` names by their numbers.
fn outlines<'s>(sheet: &'s Sheet, of_the_master: &HashSet<Option<u32>>) -> impl Iterator<Item = &'s Arc<Section>> {
    sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry" && !of_the_master.contains(&section.ix))
}

fn is_polyline(row: &Row) -> bool {
    row.row_type.as_deref() == Some("PolylineTo")
}

/// Whether one of the outlines has a `PolylineTo` row or one written by its value.
fn holds_such_a_row(sheet: &Sheet, of_the_master: &HashSet<Option<u32>>) -> bool {
    outlines(sheet, of_the_master).flat_map(|section| section.rows.iter()).any(|row| is_polyline(row) || ends_by_value(row))
}

/// The cheap, pessimistic count: whether the points of `shapes` and [`SURELY_TIMES`] times the drawing's figures are within the items a read may take, less a sixteenth.
pub(crate) fn surely_fits(doc: &Document, shapes: &[Polyline], limits: &Limits) -> bool {
    let outlines = shapes.iter().map(|s| s.2).fold(0, usize::saturating_add);
    let need = outlines.saturating_add(model_items(doc).saturating_mul(SURELY_TIMES));
    need <= limits.max_items.saturating_sub(limits.max_items / 16)
}

/// [`surely_fits`] for a save into the file whose read took `cost`: that read counted the drawing, so only what has come to it since is taken for [`SURELY_TIMES`] its figures.
pub(crate) fn surely_fits_the_file(doc: &Document, cost: &index::ReadCost, shapes: &[Polyline], limits: &Limits) -> bool {
    let grown = growth(&crate::figures::of(doc), &cost.figures).div_ceil(index::ITEM_BYTES).saturating_mul(SURELY_TIMES as u64);
    let outlines = shapes.iter().map(|shape| shape.2).fold(0, usize::saturating_add);
    let need = cost.items.saturating_add(grown).saturating_add(outlines as u64);
    need <= limits.max_items.saturating_sub(limits.max_items / 16) as u64
}

/// Whether the outlines are few beside what a read may take: all of them within the margin that is kept beside a measure ([`MARGIN_PART`]), as those of the flows of a page of thousands of Tasks are.
pub(crate) fn are_few(shapes: &[Polyline], limits: &Limits) -> bool {
    shapes.iter().map(|shape| shape.2).fold(0, usize::saturating_add) <= limits.max_items / MARGIN_PART
}

/// The shapes of `shapes` whose outlines are past a read of the file, where a read of the same drawing with every polyline outline a rectangle took `rectangles` items. None is when all of them fit
/// what that read left; where they do not, a margin is kept of it ([`MARGIN_PART`]) and the outlines past the rest are the ones.
pub(crate) fn past_the_room(shapes: &[Polyline], limits: &Limits, rectangles: u64) -> HashSet<(usize, u32)> {
    let left = limits.max_items.saturating_sub(usize::try_from(rectangles).unwrap_or(usize::MAX));
    after_the_first(shapes, that_fit_beside(needs_of(shapes), left, limits.max_items / MARGIN_PART))
}

/// The shapes of `shapes`, by page place and `ID`, whose outlines are past `room` items for their points: in order, one past the room closes it, so that a small shape after a big one does not
/// take what is left and the choice is plain.
pub(crate) fn past(shapes: &[Polyline], room: usize) -> HashSet<(usize, u32)> {
    after_the_first(shapes, that_fit(needs_of(shapes), room))
}

/// The items of each outline, in order.
fn needs_of(shapes: &[Polyline]) -> impl ExactSizeIterator<Item = usize> + Clone {
    shapes.iter().map(|shape| shape.2)
}

/// The shapes of `shapes` after its first `kept`, by page place and `ID`.
fn after_the_first(shapes: &[Polyline], kept: usize) -> HashSet<(usize, u32)> {
    shapes.iter().skip(kept).map(|&(page_at, id, _)| (page_at, id)).collect()
}

/// How many outlines, from the first on, fit `room` items together: the first that does not ends the count.
fn that_fit(needs: impl Iterator<Item = usize>, mut room: usize) -> usize {
    let fits = |need: &usize| {
        let left = room.checked_sub(*need);
        room = left.unwrap_or(room);
        left.is_some()
    };
    needs.take_while(fits).count()
}

/// [`that_fit`] `left` items where all do, and else what `margin` leaves of them.
fn that_fit_beside(needs: impl ExactSizeIterator<Item = usize> + Clone, left: usize, margin: usize) -> usize {
    let all = needs.len();
    if that_fit(needs.clone(), left) == all { all } else { that_fit(needs, left.saturating_sub(margin)) }
}

/// What a read of `bytes`, the file of rectangles, takes of the items, to find the room for points. The read is held as the other reads of what a save makes are: it is not made when the file is past
/// a fifth of the memory a save may hold (the figure of the model writer's read of its first pass) or the bytes a save may scan are used up; it is charged to those bytes before it starts; and it is
/// kept within what the write left of that memory beside the file ([`measuring_limits`]). `None` when it is not made or refuses the file: the file of rectangles is then the save.
pub(crate) fn items_of_a_read(bytes: &[u8], limits: &Limits, work: &mut WriteWork) -> Option<u64> {
    let len = bytes.len() as u64;
    if len.saturating_mul(5) > limits.max_write_memory {
        return None;
    }
    work.charge_scan(bytes.len(), limits).ok()?;
    let held = measuring_limits(bytes, work.room_of_a_read().checked_sub(len)?, limits, work)?;
    work.outline_reads = work.outline_reads.saturating_add(1);
    // Each shape is charged and let go of: no more of the drawing is asked for than what it costs.
    let (read, report) = read_made_by(bytes, &held, &|_, _| Scope::Note, work);
    read.ok().map(|_| report.work.items)
}

/// The limits of the read that measures `bytes`, with `room` bytes of memory for all it holds at once ([`read_limits`]). The parts it inflates and the other files are held whole, whatever the media
/// budget, since a read inflates every picture the drawing names before it looks at that budget (`package::Inflate`). A flat drawing is one part, with its pictures in it, and its pictures are decoded
/// within the budget. `None` when the parts and pictures are past the room, or the package does not open.
fn measuring_limits(bytes: &[u8], room: u64, limits: &Limits, work: &mut WriteWork) -> Option<Limits> {
    let (parts, pictures) = inflated(bytes, limits, work).ok()?;
    let held = read_limits(parts.saturating_add(pictures), room, limits)?;
    Some(Limits { max_media_bytes: pictures.min(limits.max_media_bytes), ..held })
}

/// The items that a read of a file made from `doc` is likely to take ([`SURELY_TIMES`]).
pub(super) fn likely_items(doc: &Document) -> u64 {
    model_items(doc).saturating_mul(SURELY_TIMES) as u64
}

/// The limits of a read of `bytes`, a file the save made, with `room` bytes of memory for all it holds at once ([`read_limits`]) and the caller's own media budget. `None` when what it inflates is past
/// the room, and an error when the package does not open.
pub(crate) fn limits_in(bytes: &[u8], room: u64, limits: &Limits, work: &mut WriteWork) -> Result<Option<Limits>, OdgError> {
    let (parts, pictures) = inflated(bytes, limits, work)?;
    Ok(read_limits(parts.saturating_add(pictures), room, limits))
}

/// Whether `e` refused a read over a cap that [`read_limits`] lowered: the read does not fit the memory it was given, which is no fault of the file. A tree is refused at what there was room for when it
/// was parsed, and the items at the cap that they passed: a refusal at the caller's own cap is the file's.
pub(crate) fn is_a_lowered_cap(e: &OdgError, lowered: &Limits, limits: &Limits) -> bool {
    let holds_less = lowered.max_held_items < limits.max_held_items;
    match e {
        OdgError::Xml { error: XmlError::TooManyNodes { limit }, .. } => {
            let own = limits.max_read_xml_nodes.min(limits.container.xml.max_nodes);
            (holds_less || lowered.max_read_xml_nodes < limits.max_read_xml_nodes) && *limit < own
        }
        OdgError::Limit { kind: LimitKind::Items, max } => {
            lowered.max_items < limits.max_items || (holds_less && *max == lowered.max_held_items as u64 && *max != limits.max_items as u64)
        }
        _ => false,
    }
}

/// What a read is held to with `room` bytes of memory, `held` of them taken by the parts and the pictures it inflates: **the trees and the drawing share the rest, and each takes what the file has of
/// it**. A tree is weighed when it is parsed, with no more nodes than there is room for, and the drawing item by item beside it ([`Limits::max_held_items`]), so that a file of little markup has nearly all
/// of the rest for its drawing and one of nothing else has it for its tree. Nothing is taken from what the file says of its own size. `None` when what it inflates is past the room.
pub(crate) fn read_limits(held: u64, room: u64, limits: &Limits) -> Option<Limits> {
    let rest = room.checked_sub(held)?;
    let items = usize::try_from(rest / index::ITEM_BYTES).unwrap_or(usize::MAX);
    Some(Limits { max_items: limits.max_items.min(items), max_held_items: limits.max_held_items.min(items), ..limits.clone() })
}

/// The bytes of the parts that a read of `bytes` inflates and those of its pictures and other files, at the sizes the package states. A flat drawing is one part, with its pictures in it.
fn inflated(bytes: &[u8], limits: &Limits, work: &mut WriteWork) -> Result<(u64, u64), OdgError> {
    if Form::of(bytes) == Form::Flat {
        return Ok((bytes.len() as u64, (bytes.len() as u64).min(limits.max_media_bytes)));
    }
    let opened = crate::package::open(bytes, limits, &mut work.package)?;
    Ok(opened.archive.entries().iter().filter(|e| !e.folder).fold((0u64, 0u64), |(parts, pictures), e| {
        if e.name.ends_with(".xml") { (parts.saturating_add(e.size), pictures) } else { (parts, pictures.saturating_add(e.size)) }
    }))
}

/// The options of a write that has `bytes` of another file held beside it, and for each of `shapes` what a save holds for a shape element: it may hold that much less.
pub(crate) fn beside(options: &WriteOptions, bytes: usize, shapes: u64) -> WriteOptions {
    let held = (bytes as u64).saturating_add(shapes.saturating_mul(WALK_BYTES));
    let limits = Limits { max_write_memory: options.limits.max_write_memory.saturating_sub(held), ..options.limits.clone() };
    WriteOptions { limits, ..options.clone() }
}

/// Whether a write with real outlines was refused for what a save may take: one of its limits, also as a check of the bytes made says it, or a file of more items than a read keeps.
pub(crate) fn past_what_a_save_may_take(e: &WriteError) -> bool {
    matches!(e, WriteError::Limit { .. }) || matches!(e, WriteError::SelfCheck(why) if why.contains(PAST_A_LIMIT)) || items_refusal(e)
}

/// Whether a save was refused because the file it made takes more items than a read may: the read back says so in its words, and the model writer's own base in its.
pub(crate) fn items_refusal(e: &WriteError) -> bool {
    let words = LimitKind::Items.what();
    match e {
        WriteError::Limit { what, .. } => *what == words,
        WriteError::SelfCheck(why) => why.contains(words),
        _ => false,
    }
}

/// The items a read takes for the path of a shape with `PolylineTo` rows or rows written by their values, more than for the rectangle that stands for it ([`STAND_IN`]): each section of its
/// `Geometry`, all of which the rectangle stands for, and a point for each vertex of a constructor and for the end of each row. `None` for a shape with no such row. A row the writer refuses for its constructor has no vertices in the file.
/// The outlines that `of_the_master` names are left out.
///
/// **It counts the rows of the shape, and the path can take more**: a curve of several pieces, a rounded corner, a section written once to fill and once to stroke, and the texts of a drawing whose other
/// shapes hold more than a read keeps beside these. Then the choice made by it can be refused, and every outline listed is a rectangle (F428 of `docs/gaps.md`). It is no less than what a read takes for
/// lines and polylines in one set.
fn path_items(sheet: &Sheet, of_the_master: &HashSet<Option<u32>>, texts: &mut ShareTexts) -> Option<usize> {
    if !holds_such_a_row(sheet, of_the_master) {
        return None;
    }
    let sections = || outlines(sheet, of_the_master);
    let rows = || sections().flat_map(|s| s.rows.iter());
    let size = ["Width", "Height"].map(|name| number(sheet.cell(name)).filter(|v| *v > 0.0));
    let mut items = sections().count().saturating_mul(SECTION);
    for row in rows() {
        if is_polyline(row) {
            let text = row.cells.get("A").and_then(|c| c.value.as_ref()).map_or("", |v| v.text());
            if let Ok(line) = Vertices::from_text(text) {
                let shares = [line.x_is_share, line.y_is_share];
                items = line.points.iter().map(|&(x, y)| point_items([Some(x), Some(y)], shares, size, texts)).fold(items, usize::saturating_add);
            }
        } else {
            // What a curve has beside its end: cells whose formulas are not known.
            let more = row.cells.len().saturating_sub(2);
            items = items.saturating_add(more.saturating_mul(ITEMS_PER_CELL + texts.items(false, None)));
        }
        let shares = [row.row_type.as_deref().is_some_and(|t| t.starts_with("Rel")); 2];
        items = items.saturating_add(point_items([number(row.cells.get("X")), number(row.cells.get("Y"))], shares, size, texts));
    }
    Some(items.saturating_sub(STAND_IN))
}

/// The items of one point: its row, its cells and its text, and the formula of each coordinate, a share of the frame's `size` along its axis where `shares` says so and else a length.
fn point_items(at: [Option<f64>; 2], shares: [bool; 2], size: [Option<f64>; 2], texts: &mut ShareTexts) -> usize {
    let mut items = ITEMS_PER_POINT + TEXT_OF_A_POINT;
    for (upright, ((v, is_share), extent)) in [false, true].into_iter().zip(at.into_iter().zip(shares).zip(size)) {
        // A coordinate of 0 is at 0 of any size.
        let share = v.and_then(|v| if is_share || v == 0.0 { Some(v) } else { extent.map(|extent| v / extent) });
        items = items.saturating_add(texts.items(upright, share));
    }
    items
}

fn number(cell: Option<&Cell>) -> Option<f64> {
    cell?.value.as_ref()?.number().filter(|v| v.is_finite())
}

/// What the model holds, each thing at what the reader charges for it, from the figures the save counts by ([`crate::figures`]).
fn model_items(doc: &Document) -> usize {
    let figures = crate::figures::of(doc);
    let items = |n: u64, each: usize| usize::try_from(n).unwrap_or(usize::MAX).saturating_mul(each);
    let text = usize::try_from(figures.text_bytes).map_or(usize::MAX, cost::text) / ITEM_BYTES;
    items(figures.cells, ITEMS_PER_CELL)
        .saturating_add(items(figures.shapes, cost::SHAPE))
        .saturating_add(items(figures.nodes, cost::ROW))
        .saturating_add(text)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/save/budget/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/odg/src/write/save/budget/kani_proofs.rs"]
mod kani_proofs;
