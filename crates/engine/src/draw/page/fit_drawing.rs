//! Fit to Drawing: the page takes the size of the box round its shapes, with the page's print margins as the white space round it, and Auto Size goes
//! off.
//!
//! The rules are in `docs/commands/page.md`, "Fit to Drawing": the box, round the shapes that show by the paths they
//! draw (`snap::geometry::path_box`, [`Budget::page`]) and their line widths; the margins, as printing reads them (
//! `diacraft_render::print::PrintSetup`); the shapes carried, not the page's origin, as Auto Size carries them;
//! Auto Size off; an empty page, the background page
//! and the limits ([`MIN_PAGE_INCHES`], [`MAX_PAGE_INCHES`], [`MAX_COORD`], [`MAX_SHIFT_SHAPES`]). An importer that fits a
//! page round what it drew gives the white space itself, which then stands in place of the page's margins.

use std::collections::HashMap;

use diacraft_calc::Changes;
use diacraft_doc::{CellAddr, CellEdit, CellWrite, Document, Owner, ShapeRef, ShapeType, SheetRef, Value, WriteOrigin, WriteOutcome};
use diacraft_render::print::PrintSetup;

use crate::draw::auto_size::{auto_size_on, drop_row};
use crate::draw::layers::{Standing, page_standing};
use crate::draw::page_fit::{MAX_SHIFT_SHAPES, carry_contents};
use crate::draw::page_setup::{MAX_PAGE_INCHES, MIN_PAGE_INCHES, geometry};
use crate::draw::read::Reader;
use crate::draw::settle::{route_recalculated, settle_kept};
use crate::draw::{MAX_COORD, Problem};
use crate::snap::geometry::{Budget, MAX_BOX_MEMBERS, MAX_RAW_SECTIONS, PathBox, path_box};
use crate::stencil::number_text;

/// Two lengths closer than this, in inches or drawing units, are the same.
const SAME: f64 = 1.0e-9;

/// A line's width where nothing on a shape's way holds `LineWeight`: the renderer's (`crates/render/src/cells/style.rs`), 0.01 inch.
const DEFAULT_LINE_WEIGHT: f64 = 0.01;

/// A box on paper, in inches: (left, bottom) and (right, top).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaperBox {
    pub left: f64,
    pub bottom: f64,
    pub right: f64,
    pub top: f64,
}

/// The page's four print margins on paper, in inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Margins {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}

/// What stands round the box of what a page shows when the page is fitted to it.
#[derive(Clone, Copy)]
enum Room {
    /// The page's print margins.
    Margins,
    /// White space, in inches.
    White(f64),
}

/// What Fit to Drawing would make of a page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FitPlan {
    /// The box round what the page shows, on paper.
    pub contents: PaperBox,
    pub margins: Margins,
    /// The page on paper, in inches.
    pub width: f64,
    pub height: f64,
    /// How far the shapes are carried, in paper inches.
    pub moved: (f64, f64),
}

/// What [`fit_to_drawing`] did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fitted {
    /// The plan, or `None` for a page that shows no shape.
    pub plan: Option<FitPlan>,
    /// Whether the document changed: a page that fits its drawing already is left alone.
    pub changed: bool,
}

impl PaperBox {
    fn of_rect(r: kurbo::Rect) -> Option<PaperBox> {
        let b = PaperBox { left: r.x0, bottom: r.y0, right: r.x1, top: r.y1 };
        b.is_finite().then_some(b)
    }

    fn is_finite(&self) -> bool {
        [self.left, self.bottom, self.right, self.top].iter().all(|v| v.is_finite())
    }

    fn grown(self, by: f64) -> PaperBox {
        PaperBox { left: self.left - by, bottom: self.bottom - by, right: self.right + by, top: self.top + by }
    }

    fn union(self, other: PaperBox) -> PaperBox {
        PaperBox {
            left: self.left.min(other.left),
            bottom: self.bottom.min(other.bottom),
            right: self.right.max(other.right),
            top: self.top.max(other.top),
        }
    }
}

/// Half the widest line that the shape at `at` or a member of it draws, in paper inches: no more than [`MAX_BOX_MEMBERS`] shapes are read, as the box round
/// their paths reads no more. A shape whose layers are all hidden by `standing`, or with no outline that is drawn with a line, draws none.
pub(in crate::draw) fn line_reach(reader: &Reader<'_>, doc: &Document, standing: &HashMap<u32, Standing>, at: &ShapeRef) -> f64 {
    let mut widest = 0.0_f64;
    let mut stack = vec![at.clone()];
    let mut seen = 0usize;
    while let Some(cur) = stack.pop() {
        seen += 1;
        if seen > MAX_BOX_MEMBERS {
            break;
        }
        let Some(shape) = doc.shape(&cur) else { continue };
        if shape.del || shape.kind == ShapeType::Guide {
            continue;
        }
        if cur.path.len() < diacraft_doc::MAX_SHAPE_DEPTH {
            for i in 0..shape.children.len() {
                let Ok(i) = u32::try_from(i) else { break };
                let mut path = cur.path.clone();
                path.push(i);
                stack.push(ShapeRef { owner: cur.owner, path });
            }
        }
        let sheet = SheetRef::Shape(cur);
        if standing.get(&shape.id).is_some_and(|s| s.hidden) || !draws_a_line(reader, &sheet) {
            continue;
        }
        // The renderer draws no line for `LinePattern` 0, and reads 0 where nothing on the way holds it (`crates/render/src/cells/style.rs`).
        let pattern = reader.number(&sheet, "LinePattern");
        if !pattern.is_finite() || pattern.round() == 0.0 {
            continue;
        }
        let weight = if reader.is_set(&sheet, &CellAddr::direct("LineWeight")) { reader.number(&sheet, "LineWeight") } else { DEFAULT_LINE_WEIGHT };
        if weight.is_finite() && weight > widest {
            widest = weight;
        }
    }
    widest / 2.0
}

/// Whether an outline of the shape of `sheet` is drawn with a line: some `Geometry` section holds rows and says neither `NoShow` (which the box round the paths
/// reads too) nor `NoLine`. A shape of more sections than are listed is read as drawing one.
pub(crate) fn draws_a_line(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    let res = reader.resolver();
    let keys = match res.effective_sections_within(sheet, "Geometry", MAX_RAW_SECTIONS) {
        Some(Ok(keys)) => keys,
        Some(Err(_)) => return true,
        None => return false,
    };
    keys.iter().any(|key| {
        let off = |name| reader.addr_number(sheet, &CellAddr::in_section("Geometry", key.ix, name)) != 0.0;
        res.rows_held(sheet, key).is_some_and(|rows| rows > 0) && !off("NoShow") && !off("NoLine")
    })
}

/// The box round the frame's corners of the shape at `at`, on paper at `k` drawing units to a paper inch.
fn corner_box(reader: &Reader<'_>, at: &ShapeRef, k: f64) -> Option<PaperBox> {
    let corners = reader.corners(at);
    let first = corners.first()?;
    let start = PaperBox { left: first.0 / k, bottom: first.1 / k, right: first.0 / k, top: first.1 / k };
    let b = corners.iter().fold(start, |b, p| b.union(PaperBox { left: p.0 / k, bottom: p.1 / k, right: p.0 / k, top: p.1 / k }));
    b.is_finite().then_some(b)
}

/// The box round what the shapes at the top of page `page` with the `ID`s `tops` draw, on paper at `k` drawing units to a paper inch: their paths and line widths
/// measures them, and their frames' corners. `None` when none of them has a finite box.
pub(crate) fn drawn_extent(doc: &Document, page: u32, tops: &[u32], k: f64) -> Option<PaperBox> {
    let p = doc.page(page)?;
    let wanted: std::collections::HashSet<u32> = tops.iter().copied().collect();
    let standing = page_standing(doc, page).unwrap_or_default();
    let reader = Reader::new(doc);
    let mut budget = Budget::page();
    let mut out: Option<PaperBox> = None;
    for (place, shape) in p.shapes.iter().enumerate() {
        if !wanted.contains(&shape.id) {
            continue;
        }
        let Ok(place) = u32::try_from(place) else { break };
        let at = ShapeRef { owner: Owner::Page(page), path: vec![place] };
        let drawn = match path_box(&reader, doc, &at, k, &mut budget) {
            PathBox::Box(r) => PaperBox::of_rect(r),
            PathBox::Nothing | PathBox::Cut => None,
        };
        let frame = corner_box(&reader, &at, k);
        let Some(b) = drawn.map(|b| frame.map_or(b, |f| b.union(f))).or(frame) else { continue };
        let b = b.grown(line_reach(&reader, doc, &standing, &at));
        if b.is_finite() {
            out = Some(out.map_or(b, |u| u.union(b)));
        }
    }
    out
}

/// The box round what page `page` shows, on paper at `k` drawing units to a paper inch, line widths in. `None` when it shows no shape.
pub(crate) fn contents_box(doc: &Document, page: u32, k: f64) -> Result<Option<PaperBox>, Problem> {
    box_of(doc, page, k, true)
}

/// [`contents_box`], with the line widths in the box where `lines` says so.
fn box_of(doc: &Document, page: u32, k: f64, lines: bool) -> Result<Option<PaperBox>, Problem> {
    let p = doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if !(k.is_finite() && k > 0.0) {
        return Err(Problem::failed("the page's drawing scale is not a number above 0"));
    }
    // A layer table the layer commands refuse (more rows than they read) is read as having no standing, as the window reads it (`layers::has_locked_layer`).
    let standing: HashMap<u32, Standing> = page_standing(doc, page).unwrap_or_default();
    let reader = Reader::new(doc);
    let mut budget = Budget::page();
    let mut out: Option<PaperBox> = None;
    for (place, shape) in p.shapes.iter().enumerate() {
        if shape.del || shape.kind == ShapeType::Guide || standing.get(&shape.id).is_some_and(|s| s.hidden) {
            continue;
        }
        let Ok(place) = u32::try_from(place) else { break };
        let at = ShapeRef { owner: Owner::Page(page), path: vec![place] };
        let drawn = match path_box(&reader, doc, &at, k, &mut budget) {
            PathBox::Box(r) => PaperBox::of_rect(r),
            PathBox::Nothing | PathBox::Cut => None,
        };
        let Some(b) = drawn.or_else(|| corner_box(&reader, &at, k)) else { continue };
        let b = if lines { b.grown(line_reach(&reader, doc, &standing, &at)) } else { b };
        if b.is_finite() {
            out = Some(out.map_or(b, |u| u.union(b)));
        }
    }
    Ok(out)
}

/// The page's print margins.
fn margins_of(doc: &Document, page: u32) -> Result<Margins, Problem> {
    let print = PrintSetup::of(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    Ok(Margins { left: print.left, right: print.right, top: print.top, bottom: print.bottom })
}

/// What Fit to Drawing would make of page `page` at `k` drawing units to a paper inch (the page's own scale when `None`): the box, the margins, the page's size on
/// paper and how far the shapes go. `None` for a page that shows no shape. A page that would pass the limits is refused in words.
/// The Page Setup dialog's Preview asks it at the scale its draft holds.
pub fn plan_fit(doc: &Document, page: u32, k: Option<f64>) -> Result<Option<FitPlan>, Problem> {
    plan_around(doc, page, k, None, None)
}

/// [`plan_fit`] with the box `also`, in drawing units, taken in beside what measures, and `white`, when given, inches of white space round the whole of it in place of the page's print margins.
pub(crate) fn plan_around(
    doc: &Document,
    page: u32,
    k: Option<f64>,
    also: Option<kurbo::Rect>,
    white: Option<f64>,
) -> Result<Option<FitPlan>, Problem> {
    plan_in(doc, page, k, also, white.map_or(Room::Margins, Room::White))
}

fn plan_in(doc: &Document, page: u32, k: Option<f64>, also: Option<kurbo::Rect>, room: Room) -> Result<Option<FitPlan>, Problem> {
    let reader = Reader::new(doc);
    let g = geometry(doc, &reader, page)?;
    let k = k.unwrap_or(g.k);
    let also = also.and_then(|more| PaperBox::of_rect(kurbo::Rect::new(more.x0 / k, more.y0 / k, more.x1 / k, more.y1 / k)));
    let Some(contents) = box_of(doc, page, k, true)?.map(|drawn| also.map_or(drawn, |more| drawn.union(more))) else { return Ok(None) };
    let (across, up) = (contents.right - contents.left, contents.top - contents.bottom);
    let margins = match room {
        Room::Margins => margins_of(doc, page)?,
        Room::White(all) => Margins { left: all, right: all, top: all, bottom: all },
    };
    let width = (across + margins.left + margins.right).max(MIN_PAGE_INCHES);
    let height = (up + margins.top + margins.bottom).max(MIN_PAGE_INCHES);
    if !(width.is_finite() && height.is_finite()) || width > MAX_PAGE_INCHES || height > MAX_PAGE_INCHES {
        return Err(Problem::failed(format!(
            "the drawing would need a page of {} by {} inches, and a page is at most {MAX_PAGE_INCHES} inches on a side",
            number_text((width * 1000.0).round() / 1000.0),
            number_text((height * 1000.0).round() / 1000.0)
        )));
    }
    if width * k > MAX_COORD || height * k > MAX_COORD {
        return Err(Problem::failed(format!("the page would be more than {MAX_COORD} drawing units on a side at this page's drawing scale")));
    }
    let moved = (margins.left - contents.left, margins.bottom - contents.bottom);
    Ok(Some(FitPlan { contents, margins, width, height, moved }))
}

/// Fits page `page` to its drawing: writes the page's size, its size type and Auto Size, carries its shapes, and works out what
/// reads them. → the plan and whether the document changed.
pub fn fit_to_drawing(doc: &mut Document, page: u32) -> Result<Fitted, Problem> {
    fit_around(doc, page, None, None)
}

/// [`fit_to_drawing`] with the box `also`, in drawing units, taken in: what an importer knows to be drawn outside the box measures, as the text of a connector is. `white`, when given, is the
/// inches of white space that stand round the whole of it in place of the page's print margins.
pub(crate) fn fit_around(doc: &mut Document, page: u32, also: Option<kurbo::Rect>, white: Option<f64>) -> Result<Fitted, Problem> {
    let plan = plan_around(doc, page, None, also, white)?;
    fit_as(doc, page, plan)
}

fn fit_as(doc: &mut Document, page: u32, plan: Option<FitPlan>) -> Result<Fitted, Problem> {
    let Some(plan) = plan else { return Ok(Fitted { plan: None, changed: false }) };
    let (k, writes) = {
        let reader = Reader::new(doc);
        let g = geometry(doc, &reader, page)?;
        let sheet = SheetRef::Page(page);
        let mut writes: Vec<(&'static str, f64)> = Vec::new();
        let differs = |name: &str, value: f64| {
            let addr = CellAddr::direct(name);
            !(reader.is_set(&sheet, &addr) && (reader.number(&sheet, name) - value).abs() < SAME)
        };
        for (name, value) in [("PageWidth", plan.width * g.k), ("PageHeight", plan.height * g.k), ("DrawingSizeType", 1.0)] {
            if differs(name, value) {
                writes.push((name, value));
            }
        }
        // Off, and not left deferring to the size type (`DrawingResizeType` 0), which the write above changes.
        let deferring = reader.is_set(&sheet, &CellAddr::direct("DrawingResizeType")) && reader.number(&sheet, "DrawingResizeType").round() == 0.0;
        if auto_size_on(&reader, &sheet) || deferring {
            writes.push(("DrawingResizeType", 2.0));
        }
        (g.k, writes)
    };
    let carry = (plan.moved.0 * k, plan.moved.1 * k);
    let carries = carry.0.abs() > SAME || carry.1.abs() > SAME;
    if writes.is_empty() && !carries {
        return Ok(Fitted { plan: Some(plan), changed: false });
    }
    if carries && doc.page(page).map_or(0, |p| p.shapes.len()) > MAX_SHIFT_SHAPES {
        return Err(Problem::failed(format!("the page holds more than {MAX_SHIFT_SHAPES} shapes, too many to be carried to fit the page to them")));
    }
    let was = doc.clone();
    let size = SheetRef::Page(page);
    let batch: Vec<(SheetRef, CellWrite)> = writes
        .iter()
        .map(|(name, value)| {
            let edit = CellEdit::Value(Value::from_text(&number_text(*value)));
            (size.clone(), CellWrite { addr: CellAddr::direct(name), edit, origin: WriteOrigin::Drawing })
        })
        .collect();
    let outcomes = doc.write_batch(batch)?;
    if outcomes.contains(&WriteOutcome::KeptGuarded) {
        return Err(Problem::failed("the page's size is protected (GUARD): Fit to Drawing cannot change it"));
    }
    let changed: Vec<(SheetRef, CellAddr)> = writes.iter().map(|(name, _)| (size.clone(), CellAddr::direct(name))).collect();
    if !changed.is_empty() {
        settle_kept(doc, page, &Changes { cells: changed, ..Changes::default() })?;
        // A shape whose formula reads the page's size (a title block as wide as the page) is resized by the recalculation, and the connectors glued to it follow,
        // as a size chosen does (`page_setup.rs`). This comes before the carry, which moves every shape and must route none again.
        route_recalculated(doc, &was, page)?;
    }
    if carries {
        // The carry is worked out as Auto Size's is (`page_fit.rs`): what reads a pose is worked out again, and no route is made again.
        carry_contents(doc, page, carry, Vec::new())?;
    }
    // For a page that grows by its file's format: the row that keeps it on goes.
    drop_row(doc, page);
    Ok(Fitted { plan: Some(plan), changed: true })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/page/fit_drawing/tests.rs"]
mod tests;
