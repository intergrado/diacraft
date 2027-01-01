//! A paste, or a move or copy to another page, on a page of another drawing scale (`docs/commands/stencils.md`): it follows the range of eight as a drop of a master does.
//!
//! *r* is the scale of the page the shapes were copied from, as the copy holds it, over the scale of the page pasted on ([`Scaling::of_paste`]). Within the range nothing is
//! written; on a page of another scale the formulas that read the page's are worked out again, as a drop works them out ([`read_the_scale`]). Beyond it the copies keep their
//! size on paper: every top-level shape gets the cells a drop writes on an instance ([`size_cells`]), the middle of its box and the ends of a line go to
//! *r* times where they were, so that the whole keeps its look on paper, and `DropOnPageScale` is the factor it had times *r*. Members follow by their formulas, and by the
//! stretch of their group where they hold numbers; the connectors are routed again. What a structure is laid out by goes with its size
//! ([`structure_cells`]), and so do the plain numbers of a text block ([`text_block_cells`]).

mod paste_back;

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Lookup, MAX_SHAPES_PER_PAGE, Owner, RowKey, ShapeRef, ShapeType, Sheet, SheetRef, Value};
pub(crate) use paste_back::back_on_page;

use super::carried_out::is_guarded;
use super::{Clipboard, Contents, CopyOf, Made, PasteRoute, Placement, transfer};
use crate::draw::arrange::{Kind, Rect, SAME_PLACE, Write, apply};
use crate::draw::drop_scale::{self, SAME_FACTOR, Scaling, factor_cell, factor_written, size_cells};
use crate::draw::lift::parent_coordinate_point;
use crate::draw::pen::oned::follow_ends;
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::scale::scale_members_of;
use crate::draw::settle::settle;
use crate::draw::shapes::evaluate_number;
use crate::draw::{MAX_COORD, Problem, checked, floorplan, shape_mut, write_length};
use crate::stencil::container::{BAND_ROW, MARGIN_ROW, STYLE_ROW};
use crate::stencil::number_text;
use crate::stencil::swimlane::{FRAME_HEADING_ROW, FRAME_MARGIN_ROW, LANE_MARGIN_ROW, PHASE_BAND_ROW, ROLE_ROW};

/// The cells of the ends of a line: whether it is the end and not the begin, and its two cells.
const ENDS: [(bool, &str, &str); 2] = [(false, "BeginX", "BeginY"), (true, "EndX", "EndY")];

/// The two cells of a page that say its scale.
const SCALE_CELLS: [&str; 2] = ["PageScale", "DrawingScale"];

/// The `User` rows that hold a length a container or a structure of lanes is laid out by.
const LAYOUT_ROWS: [&str; 6] = [MARGIN_ROW, BAND_ROW, FRAME_MARGIN_ROW, LANE_MARGIN_ROW, FRAME_HEADING_ROW, PHASE_BAND_ROW];

/// The cells of a shape's text block that are lengths.
const TEXT_BLOCK: [&str; 6] = ["TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight", "TxtLocPinX", "TxtLocPinY"];

/// What scaling one copy writes.
struct Rescaled {
    at: ShapeRef,
    /// The size cells and `DropOnPageScale`, the lengths a structure is laid out by ([`structure_cells`]) and the plain numbers of the text block ([`text_block_cells`]).
    cells: Vec<(CellAddr, Cell)>,
    /// Where the middle of its box goes, for a shape that is no line.
    middle: Option<P>,
    /// The width and height a group has before they are written: its members go by what they come to.
    group: Option<P>,
}

/// What a paste of `clip` on page `page` of `doc` takes the places of its copies times: 1 where the scales of the two pages are in range of one
/// another.
pub(super) fn paste_ratio(doc: &Document, page: u32, clip: &Clipboard) -> f64 {
    by(&scaling_of(doc, &clip.contents, page, PasteRoute::Paste))
}

/// How far a paste of `clip` at `at` on page `page` moves the copies, in the drawing units of that page, from where they are once they are scaled to it.
pub(crate) fn paste_shift(doc: &Document, page: u32, clip: &Clipboard, at: Placement) -> Result<P, Problem> {
    clip.shift_for(at, paste_ratio(doc, page, clip))
}

/// Whether `clip`, a copy of another program's shapes, says that they were drawn at a scale (the model of a scaled draw.io page): a paste follows it as it does the scale of a page.
pub(crate) fn says_a_scale(clip: &Clipboard) -> bool {
    (drop_scale::page_scale(&clip.contents.from, clip.contents.page).ratio - 1.0).abs() > SAME_FACTOR
}

/// What a paste of `c` by `route` on page `page` of `doc` makes of the scales of the two pages: only [`PasteRoute::Paste`] and a transfer follow them, and only of a copy that names a
/// scale. One read from the clipboard with neither scale cell is pasted as from a page of the same scale.
pub(super) fn scaling_of(doc: &Document, c: &Contents, page: u32, route: PasteRoute) -> Scaling {
    let names_one = || c.from.page(c.page).is_some_and(|from| SCALE_CELLS.iter().any(|name| from.sheet.cell(name).is_some()));
    if !(route == PasteRoute::Paste || route.transfers()) || (c.foreign.is_some() && !names_one()) {
        return Scaling::none();
    }
    let (from, onto) = ((&*c.from, c.page), (doc, page));
    if route.transfers() { Scaling::of_transfer(from, onto, reach(&c.bounds)) } else { Scaling::of_paste(from, onto, reach(&c.bounds)) }
}

/// What the places of the copies are taken times.
fn by(scaling: &Scaling) -> f64 {
    scaling.factor().unwrap_or(1.0)
}

/// The most that a coordinate or a length of the shapes that `bounds` holds can be, in drawing units.
fn reach(bounds: &Rect) -> f64 {
    let far = |a: f64, b: f64| a.abs().max(b.abs());
    far(bounds.x0, bounds.x1).max(far(bounds.y0, bounds.y1)).max((bounds.x1 - bounds.x0).hypot(bounds.y1 - bounds.y0))
}

/// Takes the copies `made` of a paste or a transfer that is beyond the range, which stand where they were copied, to their size and their place on page `page`; for any other the formulas
/// that read the page's scale are worked out again where it is another one.
pub(super) fn rescale(doc: &mut Document, page: u32, copy: &CopyOf<'_>, places: &[Placement], made: &Made) -> Result<(), Problem> {
    let by_scale = read_the_scale(doc, page, copy, made)?;
    if !copy.scaling.beyond() {
        return drop_scale::recalculate(doc, page, by_scale);
    }
    let before = doc.clone();
    let mut writes: Vec<Write> = Vec::new();
    let planned = plan(doc, page, copy, places, made, &mut writes)?;
    let mut changed: Vec<(SheetRef, CellAddr)> = Vec::new();
    for one in &planned {
        let shape = shape_mut(doc, page, &one.at.path).ok_or_else(went_away)?;
        let mut sheet = shape.counted_sheet();
        for (addr, cell) in &one.cells {
            sheet.set_cell(addr, cell.clone()).map_err(|e| Problem::failed(e.to_string()))?;
            changed.push((SheetRef::Shape(one.at.clone()), addr.clone()));
        }
    }
    let member_lines = carry_members(doc, &planned)?;
    changed.extend(by_scale);
    // The pin is placed by the local pin, which follows the size.
    drop_scale::recalculate(doc, page, changed)?;
    plan_pins(doc, &planned, &mut writes);
    // Each copy is given its own place, one that a wall of the copy holds too: a door is put into the wall again where its pin then is, by the edit's own step, and its hold
    // names the place along the wall in drawing units, which the wall's new length alone does not change.
    let (places, others): (Vec<Write>, Vec<Write>) = writes.into_iter().partition(|write| write.kind == Kind::Length);
    apply(doc, others)?;
    for write in places {
        write_length(doc, &write.sheet, write.name, checked(write.name, write.value)?)?;
    }
    settle(doc, &before, page, &made.top_ids, &member_lines)
}

/// The cells of the copies `made` whose formula gives another length on a page of another scale than the one they were copied from ([`drop_scale::reads_the_scale`]), as the figure of
/// a symbol on paper does: none on a page of the same scale.
fn read_the_scale(doc: &Document, page: u32, copy: &CopyOf<'_>, made: &Made) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
    let contents = &copy.clip.contents;
    let from = drop_scale::page_scale(&contents.from, contents.page).ratio;
    if (from / drop_scale::page_scale(doc, page).ratio - 1.0).abs() <= SAME_FACTOR {
        return Ok(Vec::new());
    }
    let mut cells = Vec::new();
    let first = first_copy(doc, page, made)?;
    for place in first..first.saturating_add(made.top_ids.len()) {
        let index = u32::try_from(place).map_err(|_| Problem::failed("too many shapes"))?;
        let at = ShapeRef { owner: Owner::Page(page), path: vec![index] };
        cells.extend(diacraft_calc::formula_cells(doc, &at, drop_scale::reads_the_scale));
    }
    Ok(cells)
}

/// The place in page `page` of the first of the copies `made`: they are the last shapes of the page, one copy of the clipboard after the other.
fn first_copy(doc: &Document, page: u32, made: &Made) -> Result<usize, Problem> {
    doc.page(page).map_or(0, |p| p.shapes.len()).checked_sub(made.top_ids.len()).ok_or_else(went_away)
}

/// Carries what the members of the groups among the copies hold as plain numbers by the stretch of their group, as a resize does and at every depth: a group DiaCraft makes
/// ties only some of its members by formulas. → the lines among them, for their routes to be made again.
fn carry_members(doc: &mut Document, planned: &[Rescaled]) -> Result<Vec<u32>, Problem> {
    // A paste is not refused for the number of its members: the page's own cap holds them.
    let mut left = MAX_SHAPES_PER_PAGE;
    let mut lines = Vec::new();
    for one in planned {
        let Some(old) = one.group else { continue };
        let sheet = SheetRef::Shape(one.at.clone());
        let new = |name: &str, old: f64| evaluate_number(doc, &sheet, name).unwrap_or(old);
        let new = (new("Width", old.0), new("Height", old.1));
        scale_members_of(doc, &one.at, old, new, &mut left, &mut lines)?;
    }
    Ok(lines)
}

fn went_away() -> Problem {
    Problem::failed("a shape of the copy went away")
}

/// What is written on each copy: the cells of its size, where its middle goes, and in `writes` the ends of the lines among them that no shape of the copy holds.
fn plan(doc: &Document, page: u32, copy: &CopyOf<'_>, places: &[Placement], made: &Made, writes: &mut Vec<Write>) -> Result<Vec<Rescaled>, Problem> {
    let by = by(&copy.scaling);
    let first = first_copy(doc, page, made)?;
    let reader = Reader::new(doc);
    // A transfer scales about where its drop puts the shapes.
    let beside = if copy.route.transfers() {
        transfer::beside_scaling(&pins_of(&reader, page, first, made.top_ids.len())?, copy.scale, by)?
    } else {
        (0.0, 0.0)
    };
    let mut out = Vec::with_capacity(made.top_ids.len());
    for (ids, place) in made.top_ids.chunks(copy.entries.len().max(1)).zip(places) {
        let asked = copy.clip.shift_for(*place, by)?;
        let shift = (asked.0 + beside.0, asked.1 + beside.1);
        let there = |p: P| (p.0 * by + shift.0, p.1 * by + shift.1);
        for id in ids {
            let index = u32::try_from(first.saturating_add(out.len())).map_err(|_| Problem::failed("too many shapes"))?;
            let at = ShapeRef { owner: Owner::Page(page), path: vec![index] };
            let sheet = SheetRef::Shape(at.clone());
            let one_d = reader.is_one_d(&sheet);
            let mut cells = scaled_cells(&reader, &at, &copy.scaling, one_d)?;
            let middle = if one_d {
                let ties = wall_ties(&reader, &at, by);
                let tied: Vec<CellAddr> = ties.iter().map(|(addr, _)| addr.clone()).collect();
                cells.extend(ties);
                let stays = |end: bool, name: &str| {
                    made.glued.contains(&(*id, end)) || tied.contains(&CellAddr::direct(name)) || is_held(&reader, &sheet, name)
                };
                plan_ends(&reader, &sheet, stays, there, writes);
                None
            } else {
                let [low, _, high, _] = reader.corners(&at);
                Some(there(((low.0 + high.0) / 2.0, (low.1 + high.1) / 2.0)))
            };
            let holds_members = !one_d && doc.shape(&at).is_some_and(|shape| !shape.children.is_empty());
            let group = holds_members.then(|| (reader.number(&sheet, "Width"), reader.number(&sheet, "Height")));
            out.push(Rescaled { at, cells, middle, group });
        }
    }
    Ok(out)
}

/// Where the pins of the `count` shapes of page `page` from place `first` on are.
fn pins_of(reader: &Reader<'_>, page: u32, first: usize, count: usize) -> Result<Vec<P>, Problem> {
    (first..first.saturating_add(count))
        .map(|place| {
            let index = u32::try_from(place).map_err(|_| Problem::failed("too many shapes"))?;
            Ok(reader.pose(&SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path: vec![index] })).pin)
        })
        .collect()
}

/// The cells a drop beyond the range writes on an instance, for the copy at `at`: its sizes in the units they are held in, and the factor it had times the ratio. With them what a
/// structure is laid out by and the plain numbers of the text block. None for a guide.
fn scaled_cells(reader: &Reader<'_>, at: &ShapeRef, scaling: &Scaling, one_d: bool) -> Result<Vec<(CellAddr, Cell)>, Problem> {
    let shape = reader.doc().shape(at).ok_or_else(went_away)?;
    if shape.kind == ShapeType::Guide {
        return Ok(Vec::new());
    }
    let sheet = SheetRef::Shape(at.clone());
    let sizes = size_cells(reader.worked(), &sheet, scaling, one_d)
        .ok_or_else(|| Problem::failed(format!("a pasted shape would be more than {MAX_COORD} drawing units in size at the page's drawing scale")))?;
    let mut cells: Vec<(CellAddr, Cell)> = sizes
        .into_iter()
        .filter_map(|(name, cell)| {
            let mut cell = cell?;
            cell.unit = shape.sheet.cell(name).and_then(|held| held.unit.clone()).or(cell.unit);
            Some((CellAddr::direct(name), cell))
        })
        .collect();
    cells.extend(structure_cells(&shape.sheet, scaling));
    cells.extend(text_block_cells(&shape.sheet, scaling));
    if let Some(factor) = factor_written(reader.worked(), &sheet, by(scaling)) {
        cells.push((CellAddr::direct("DropOnPageScale"), factor_cell(factor)));
    }
    Ok(cells)
}

/// The lengths that a container or a part of a structure of lanes holds beside its size, times the ratio: the margin, the strip and the heading that it is laid out by. DiaCraft makes
/// these shapes in code, for the scale of the page they are made on, and lays them out again by these cells after a paste. A cell with a formula stays.
fn structure_cells(sheet: &Sheet, scaling: &Scaling) -> Vec<(CellAddr, Cell)> {
    let mut out: Vec<(CellAddr, Cell)> = Vec::new();
    for name in LAYOUT_ROWS {
        let addr = user_row(name);
        if let Some(cell) = own_cell(sheet, &addr).and_then(|held| scaled_length(held, scaling)) {
            out.push((addr, cell));
        }
    }
    out
}

/// The text block of a shape where it holds plain numbers, times the ratio, so that its words keep their place and their room on the paper: a block moved or sized by hand holds such
/// numbers, and one of them unscaled leaves a word a letter a line. A formula follows the size by itself, but for the two forms of a heading's block that say how far it is from the box's
/// edge: a container names its style, and a part of a structure its role (the lists of a structure, which draw nothing, name no style).
fn text_block_cells(sheet: &Sheet, scaling: &Scaling) -> Vec<(CellAddr, Cell)> {
    let made_here = [STYLE_ROW, ROLE_ROW].iter().any(|row| own_cell(sheet, &user_row(row)).is_some());
    let mut out: Vec<(CellAddr, Cell)> = Vec::new();
    for name in TEXT_BLOCK {
        let addr = CellAddr::direct(name);
        let Some(held) = own_cell(sheet, &addr) else { continue };
        let edge = made_here.then(|| scaled_from_edge(&held, scaling)).flatten();
        if let Some(cell) = edge.or_else(|| scaled_length(held, scaling)) {
            out.push((addr, cell));
        }
    }
    out
}

/// The cell at `addr` that the shape holds itself.
fn own_cell(sheet: &Sheet, addr: &CellAddr) -> Option<Cell> {
    match sheet.lookup(addr) {
        Lookup::Found(cell) => Some(cell.clone()),
        _ => None,
    }
}

fn user_row(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

/// `held`, a length held as a plain number, times the ratio: `None` for a formula, for no number, and where the result is no usable length.
fn scaled_length(mut held: Cell, scaling: &Scaling) -> Option<Cell> {
    if !matches!(held.formula, FormulaSlot::Absent) {
        return None;
    }
    let scaled = scaling.scale(held.value.as_ref()?.number().filter(|n| n.is_finite())?)?;
    held.value = Some(Value::from_number(scaled)?);
    Some(held)
}

/// `held` with the length of `Width-<length>` or `Height-<length>` times the ratio: `None` for every other formula.
fn scaled_from_edge(held: &Cell, scaling: &Scaling) -> Option<Cell> {
    let FormulaSlot::Local(formula) = &held.formula else { return None };
    let (size, length) = formula.source.split_once('-')?;
    if !matches!(size, "Width" | "Height") {
        return None;
    }
    let scaled = scaling.scale(length.parse::<f64>().ok().filter(|n| n.is_finite())?)?;
    let mut cell = Cell::with_formula(&format!("{size}-{}", number_text(scaled)), held.value.clone());
    cell.unit = held.unit.clone();
    Some(cell)
}

/// The ends that tie the dimension at `at` to its wall, with the distance it stands out from the wall times `by`: none for any other line.
fn wall_ties(reader: &Reader<'_>, at: &ShapeRef, by: f64) -> Vec<(CellAddr, Cell)> {
    let Some(shape) = reader.doc().shape(at) else { return Vec::new() };
    let tied = |name: &str| {
        let held = shape.sheet.cell(name)?;
        let mut cell = Cell::with_formula(&floorplan::tie_scaled(held.formula.text()?, by)?, held.value.clone());
        cell.unit = held.unit.clone();
        Some((CellAddr::direct(name), cell))
    };
    ENDS.into_iter().flat_map(|(_, x, y)| [x, y]).filter_map(tied).collect()
}

/// Plans the ends of the line at `sheet`, each taken to where `there` puts it, but for the cells that `stays` names (the end glued to a shape of the copy, which follows it), and what of
/// its frame is held as numbers.
fn plan_ends(reader: &Reader<'_>, sheet: &SheetRef, stays: impl Fn(bool, &str) -> bool, there: impl Fn(P) -> P, writes: &mut Vec<Write>) {
    let ends = ENDS.map(|(_, x, y)| there((reader.number(sheet, x), reader.number(sheet, y))));
    for ((end, x, y), to) in ENDS.into_iter().zip(ends) {
        for (name, value) in [(x, to.0), (y, to.1)] {
            if !stays(end, name) {
                writes.push(Write { sheet: sheet.clone(), name, kind: Kind::Length, value });
            }
        }
    }
    follow_ends(reader, sheet, ends, writes);
}

/// Plans the pins that put the middle of each box where it goes, once the sizes are worked out. A pin that is a point of another shape carried to the page follows that shape.
fn plan_pins(doc: &Document, planned: &[Rescaled], writes: &mut Vec<Write>) {
    let reader = Reader::new(doc);
    for one in planned {
        let Some(middle) = one.middle else { continue };
        let sheet = SheetRef::Shape(one.at.clone());
        let (to, now) = (drop_scale::centred_pin(&reader, &sheet, middle), reader.pose(&sheet).pin);
        for (name, to, now) in [("PinX", to.0, now.0), ("PinY", to.1, now.1)] {
            let follows = reader
                .resolver()
                .resolve(&sheet, &CellAddr::direct(name))
                .and_then(|found| found.formula.cell)
                .is_some_and(|cell| parent_coordinate_point(&cell.formula, name).is_some());
            if !follows && (to - now).abs() > SAME_PLACE && !is_held(&reader, &sheet, name) {
                writes.push(Write { sheet: sheet.clone(), name, kind: Kind::Length, value: to });
            }
        }
    }
}

/// Whether the cell `name` of `sheet` that says a place stays as it is through a scaled paste: one a `GUARD` protects, whatever the paste moves or scales by.
fn is_held(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> bool {
    is_guarded(reader, sheet, name)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/copy/clipboard/paste_scale/tests.rs"]
mod tests;
