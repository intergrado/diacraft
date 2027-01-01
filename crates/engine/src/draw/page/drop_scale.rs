//! Dropping a master, or pasting shapes, on a page of another drawing scale: the range of eight. A scale is
//! `PageScale` over `DrawingScale`, and a sheet has one or none ([`SheetScale`]). Where both the master (or the page copied from)
//! and the page have a scale the shape keeps its real size and nothing is written, however far apart the two are. Where one has
//! none, *r* is the master's ratio over the page's and *k* the greater of *r* and 1/*r*: within the range (*k* up to 8) the shape keeps
//! its drawing units and nothing is written; beyond it `Width` and `Height` times *r* are, and `DropOnPageScale` is what the shape held times *r*.
//!
//! The rules are in `docs/commands/stencils.md`, "Dropping a master on a page of another drawing scale": size formulas, a
//! one-dimensional master (DROPSCALE-1D-1), the members, what is never written, unusable scales,
//! the bounds ([`MAX_COORD`]), a paste (`draw/copy/clipboard/paste_scale.rs`) and what is
//! neither ([`Follow::Never`]).

mod sheet_scale;
mod writes;

pub use writes::Follow;

pub(crate) use sheet_scale::SheetScale;
pub(crate) use writes::{SAME_FACTOR, ScaledSize, Writes, exact_length, factor_cell, factor_written, size_cells};

use diacraft_calc::Changes;
use diacraft_doc::{Cell, CellAddr, Document, Shape, ShapeRef, SheetRef, Value};
use diacraft_formula::Formula;

use crate::draw::read::{Pose, Reader};
use crate::draw::worked::Worked;
use crate::draw::{MAX_COORD, Problem, checked, shape_mut};
use crate::stencil::number_text;

/// The factor of the range of eight: scales that differ by more than this are beyond it.
pub const RANGE: f64 = 8.0;

/// The relative amount above [`RANGE`] that still counts as within it.
pub(crate) const EDGE_TOLERANCE: f64 = 1.0e-9;

/// The greatest ratio, either way, that is within the range.
const LIMIT: f64 = RANGE * (1.0 + EDGE_TOLERANCE);

/// Two places or sizes closer than this are the same.
const EPS: f64 = 1.0e-9;

/// The functions that measure words, which are as large on paper on every page and so take more or fewer of its drawing units.
const OF_THE_WORDS: [&str; 2] = ["TEXTWIDTH", "TEXTHEIGHT"];

/// How a formula names a cell of the page its shape is on.
const THE_PAGE: &str = "ThePage!";

/// A master that is dropped.
const DROPPED: Named = Named { done: crate::said!("the master was dropped at its own size"), scale: crate::said!("the master's drawing scale") };

/// Shapes that are pasted.
const PASTED: Named = Named {
    done: crate::said!("the shapes were pasted at their own size"),
    scale: crate::said!("the drawing scale of the page they were copied from"),
};

/// Shapes that are moved or copied to another page.
const MOVED: Named =
    Named { done: crate::said!("the shapes went to the page at their own size"), scale: crate::said!("the drawing scale of the page they were on") };

/// Which side of the range of eight a ratio of scales is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// *k* is 8 or less (the edge counts a little over): the drawing size is kept and nothing is written.
    Within,
    /// *k* is more than 8: the paper size is kept.
    Beyond,
}

/// What a drop, or a paste, makes of the two scales.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Scaling {
    /// *r*, when the scales make a usable ratio and the drop is beyond the range; 1 otherwise.
    ratio: f64,
    beyond: bool,
    /// Why a ratio that could not be used was left unused: said in the answer.
    note: Option<String>,
}

/// How the words of a ratio that was left unused name what was not scaled.
struct Named {
    /// What was done in place of the scaling.
    done: &'static str,
    /// The scale that is compared with the page's.
    scale: &'static str,
}

impl Scaling {
    /// A drop that follows no scale.
    pub(crate) fn none() -> Scaling {
        Scaling { ratio: 1.0, beyond: false, note: None }
    }

    /// What dropping master `master` on page `page` of `doc` makes of the two scales.
    pub(crate) fn read(doc: &Document, page: u32, master: u32) -> Scaling {
        Scaling::read_dropped(doc, page, master).0
    }

    /// [`Scaling::read`], with whether the two scales differ at all, within the range as beyond it.
    pub(crate) fn read_dropped(doc: &Document, page: u32, master: u32) -> (Scaling, bool) {
        let worked = Worked::new(doc);
        let of_master = scale_read(&worked, &SheetRef::Master(master));
        let of_page = scale_read(&worked, &SheetRef::Page(page));
        (Scaling::of(of_master, of_page), (of_master.ratio / of_page.ratio - 1.0).abs() > EPS)
    }

    /// The scaling of a master at scale `of_master` dropped on a page at scale `of_page`.
    pub(crate) fn of(of_master: SheetScale, of_page: SheetScale) -> Scaling {
        Scaling::between(of_master, of_page, &DROPPED)
    }

    /// The scaling of shapes copied from page `from` of `source` and pasted on page `page` of `doc`, no length of which, nor place, is more than `reach` drawing
    /// units: beyond the range only where all of them fit once they are scaled, for a paste scales all of its shapes or none.
    pub(crate) fn of_paste(source: (&Document, u32), onto: (&Document, u32), reach: f64) -> Scaling {
        Scaling::of_pages(source, onto, reach, &PASTED)
    }

    /// [`Scaling::of_paste`] for shapes that are moved or copied from page `from` to page `page` of the drawing (`shape.transfer_page`).
    pub(crate) fn of_transfer(source: (&Document, u32), onto: (&Document, u32), reach: f64) -> Scaling {
        Scaling::of_pages(source, onto, reach, &MOVED)
    }

    fn of_pages((source, from): (&Document, u32), (doc, page): (&Document, u32), reach: f64, named: &Named) -> Scaling {
        let scaling = Scaling::between(page_scale(source, from), page_scale(doc, page), named);
        if scaling.scale(reach).is_some() && scaling.scale(1.0).is_some() { scaling } else { scaling.left_unused(named) }
    }

    fn between(of_source: SheetScale, of_page: SheetScale, named: &Named) -> Scaling {
        let ratio = of_source.ratio / of_page.ratio;
        if !(ratio.is_finite() && ratio > 0.0) {
            let Named { done, scale } = named;
            let note =
                format!("{done}, not scaled to the page's drawing scale: the ratio of {scale} to the page's is not a number a size can be made from");
            return Scaling { ratio: 1.0, beyond: false, note: Some(note) };
        }
        // Two scales keep the real size, however far apart they are: the range is for a side that has none.
        if of_source.scaled && of_page.scaled {
            return Scaling::none();
        }
        match class_of(ratio) {
            Class::Within => Scaling { ratio: 1.0, beyond: false, note: None },
            Class::Beyond => Scaling { ratio, beyond: true, note: None },
        }
    }

    /// Whether the drop is beyond the range: the paper size is kept.
    pub(crate) fn beyond(&self) -> bool {
        self.beyond
    }

    /// *r*, the factor of a drop beyond the range.
    pub(crate) fn factor(&self) -> Option<f64> {
        self.beyond.then_some(self.ratio)
    }

    /// The words of a ratio that was left unused, if it was.
    pub(crate) fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }

    /// `value` as a drop beyond the range makes it: the value times *r*; unchanged for a drop that is not. `None` when the result is not a finite number within [`MAX_COORD`].
    pub(crate) fn scale(&self, value: f64) -> Option<f64> {
        if !self.beyond {
            return Some(value);
        }
        fits(value * self.ratio)
    }

    /// The drop as within the range, with words that say why: a size, end or factor of the scaled drop would not be a usable number.
    pub(crate) fn too_big(&self) -> Scaling {
        self.left_unused(&DROPPED)
    }

    fn left_unused(&self, Named { done, scale }: &Named) -> Scaling {
        let note = format!(
            "{done}, not scaled to the page's drawing scale: the ratio of {scale} to the page's is {:e}, which would make a size that is not a number within {MAX_COORD:e}",
            self.ratio
        );
        Scaling { ratio: 1.0, beyond: false, note: Some(note) }
    }
}

/// Whether the ratio `ratio` of the master's drawing scale to the page's is beyond the range of eight, either way (`ratio` above 8, or below an eighth). Total: a ratio that is
/// not a finite number above 0 is [`Class::Within`], and so is one that is 8 or a hair above. It divides nothing, so a ratio too small to invert is beyond.
pub fn class_of(ratio: f64) -> Class {
    if !ratio.is_finite() || ratio <= 0.0 {
        return Class::Within;
    }
    if ratio > LIMIT || ratio * LIMIT < 1.0 { Class::Beyond } else { Class::Within }
}

/// Whether a formula gives another length on a page of another scale: an interface's name stands in a box as wide as itself, and the mark of a pool's lane is as large on paper on every page.
/// A drop on a page whose scale is not the master's works such a formula out again, within the range of eight too.
pub(crate) fn reads_the_scale(formula: &Formula) -> bool {
    formula.calls_any(&OF_THE_WORDS)
        || formula.source.as_bytes().windows(THE_PAGE.len()).any(|window| window.eq_ignore_ascii_case(THE_PAGE.as_bytes()))
}

/// Works out again the cells of the instance `at`, and of every shape below it, whose formula gives another length on a page of another scale ([`reads_the_scale`]).
pub(crate) fn settle_by_scale(doc: &mut Document, page: u32, at: &ShapeRef) -> Result<(), Problem> {
    let cells = diacraft_calc::formula_cells(doc, at, reads_the_scale);
    recalculate(doc, page, cells)
}

/// A length of a page sheet as a scale reads it: the number when it is finite and more than 0, and one inch for a cell that is absent, 0, negative or not
/// a number.
pub fn usable_length(value: Option<f64>) -> f64 {
    match value {
        Some(n) if n.is_finite() && n > 0.0 => n,
        _ => 1.0,
    }
}

/// A sheet's drawing scale: its `PageScale` over its `DrawingScale`, each read by [`usable_length`]. It can overflow or underflow to a number that is not a usable ratio; the caller
/// of `Scaling::of` says so in words.
pub fn scale_of(paper: Option<f64>, drawing: Option<f64>) -> f64 {
    usable_length(paper) / usable_length(drawing)
}

/// The scale page `page` of `doc` has for a drop and a paste. Drawing and measuring a page read the two cells alone (`units_per_inch`).
pub(crate) fn page_scale(doc: &Document, page: u32) -> SheetScale {
    scale_read(&Worked::new(doc), &SheetRef::Page(page))
}

/// What the lengths of master `master` of `doc` are multiplied by where it is dropped on a page with no drawing scale: the master's own scale beyond the range of eight, which keeps its size on
/// paper, and 1 within it, or for a scale no size can be made from.
pub(crate) fn factor_on_plain_page(doc: &Document, master: u32) -> f64 {
    Scaling::of(scale_read(&Worked::new(doc), &SheetRef::Master(master)), SheetScale::NONE).factor().unwrap_or(1.0)
}

/// How many drawing units a paper inch of page `page` stands for **to a drop**, as [`built_in_size`] and [`built_in_fit`] take it: 1 on a page with no scale, where
/// `units_per_inch` says how the page is drawn.
pub(crate) fn drop_units(doc: &Document, page: u32) -> f64 {
    let unscaled = Worked::new(doc).number_named(&SheetRef::Page(page), "DrawingScaleType") == Some(0.0);
    if unscaled { 1.0 } else { crate::draw::units_per_inch(doc, page) }
}

/// The size, in drawing units, of a built-in master (drawn at 1:1) of `width` by `height` dropped on a page of `k` drawing units to a paper inch ([`drop_units`]), **for a drop that is made by code
/// and not by an instance of the master** (BPMN's Pool, `cmd/containers/swimlane.rs`): the master's own size within the range of eight, and beyond it its size on paper, which is its times the ratio,
/// `k`; a size that would not be a usable number is the master's own, as the drop does. The command and the preview of the window take it from here.
pub(crate) fn built_in_size(width: f64, height: f64, k: f64) -> (f64, f64) {
    built_in_fit(width, height, k).0
}

/// [`built_in_size`] and **the drawing units that one inch of the master's measure comes to in it**: 1 for the master's own size within the range (a master is drawn at
/// 1:1, so its inch is a drawing unit there), and the ratio, `k`, for its size on paper beyond the range. A least length the master's own figure holds (0.4 inch for a lane of BPMN's
/// Pool) is held to the size in that unit and not in the page's: at 1:8 the pool is 2 drawing units tall, and 0.4 times the 8 drawing units to a paper inch is more than that, which refused
/// the drop.
pub(crate) fn built_in_fit(width: f64, height: f64, k: f64) -> ((f64, f64), f64) {
    let scaling = Scaling::of(SheetScale::NONE, SheetScale::factor(1.0 / k));
    match (scaling.beyond(), scaling.scale(width), scaling.scale(height)) {
        (true, Some(width), Some(height)) => ((width, height), scaling.ratio),
        _ => ((width, height), 1.0),
    }
}

/// `value` when it is a finite number within [`MAX_COORD`] of 0.
fn fits(value: f64) -> Option<f64> {
    (value.is_finite() && value.abs() <= MAX_COORD).then_some(value)
}

/// The scale of the sheet `sheet` (a page's, or a master's page sheet).
fn scale_read(worked: &Worked<'_>, sheet: &SheetRef) -> SheetScale {
    // A cell that holds a formula and no saved value is what the formula works out to, as the picture reads it.
    let read = |name: &str| worked.number_named(sheet, name);
    SheetScale::of_cells(read("DrawingScaleType"), read("PageScale"), read("DrawingScale"))
}

/// Works out again what reads `cells`, or says why that cannot be done.
pub(crate) fn recalculate(doc: &mut Document, page: u32, changed: Vec<(SheetRef, CellAddr)>) -> Result<(), Problem> {
    if changed.is_empty() {
        return Ok(());
    }
    crate::draw::settle::commit(doc, page, &Changes { cells: changed, ..Changes::default() })
}

/// After a drop beyond the range wrote `names` on the top-level shape `id`: works out again what reads them, and, for a two-dimensional shape, puts the pin where the new box has
/// its middle at `centre` (the local pin is the master's formula, which follows the size by whatever it is: the drop never writes it).
pub(crate) fn settle(doc: &mut Document, page: u32, id: u32, centre: Option<(f64, f64)>, names: &[&'static str]) -> Result<(), Problem> {
    let at = crate::draw::page_index::find_shape(doc, page, id).ok_or_else(|| Problem::failed("the new shape went away"))?;
    recalculate(doc, page, names.iter().map(|name| (SheetRef::Shape(at.clone()), CellAddr::direct(name))).collect())?;
    match centre {
        Some(centre) => recentre(doc, page, &at, centre),
        None => Ok(()),
    }
}

/// Where the pin of the top-level shape `sheet` is when the middle of its box is at (`x`, `y`): the offset from the pin to the middle, carried through the shape's turn and flips, away.
pub(crate) fn centred_pin(reader: &Reader<'_>, sheet: &SheetRef, (x, y): (f64, f64)) -> (f64, f64) {
    let (width, height) = (reader.number(sheet, "Width"), reader.number(sheet, "Height"));
    let offset = Pose { pin: (0.0, 0.0), ..reader.pose(sheet) }.up((width / 2.0, height / 2.0));
    (x - offset.0, y - offset.1)
}

/// Puts the pin of the top-level shape at `at` where the middle of its box is at (`x`, `y`) ([`centred_pin`]). Nothing is written when the pin is there.
pub(crate) fn recentre(doc: &mut Document, page: u32, at: &ShapeRef, (x, y): (f64, f64)) -> Result<(), Problem> {
    let ((want_x, want_y), (pin_x, pin_y)) = {
        let reader = Reader::new(doc);
        let sheet = SheetRef::Shape(at.clone());
        (centred_pin(&reader, &sheet, (x, y)), reader.pose(&sheet).pin)
    };
    if (want_x - pin_x).abs() <= EPS && (want_y - pin_y).abs() <= EPS {
        return Ok(());
    }
    let (want_x, want_y) = (checked("x", want_x)?, checked("y", want_y)?);
    let shape: &mut Shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the new shape went away"))?;
    let mut counted = shape.counted_sheet();
    for (name, value) in [("PinX", want_x), ("PinY", want_y)] {
        counted
            .set_cell(&CellAddr::direct(name), Cell::constant(Value::from_text(&number_text(value))).with_unit("IN"))
            .map_err(|e| Problem::failed(e.to_string()))?;
    }
    recalculate(doc, page, vec![(SheetRef::Shape(at.clone()), CellAddr::direct("PinX")), (SheetRef::Shape(at.clone()), CellAddr::direct("PinY"))])
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/page/drop_scale/tests.rs"]
mod tests;
