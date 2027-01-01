//! The drawing scale a built-in master is built at (`docs/commands/stencils.md`
//!
//! A master carries its scale on its master page sheet (`PageScale` over `DrawingScale`), and a drop compares it with the page's by the range of
//! eight (`draw/page/drop_scale.rs`). **One table per stencil** ([`StencilScale`], in `scale/table.rs`) gives each unit variant's scale, its [`Grade`],
//! how a family's size reads ([`Basis`]) and the masters that differ ([`MasterScale`]): it is the one
//! place to correct a scale. A fixed length of a scaled master's figure is in drawing units: a family writes a paper
//! length as [`Ratio::drawing_of`] of it and reads the size from [`MasterSpec::size_in`], never `MasterSpec::width`; text sizes and line weights stay
//! on paper. A master of one identity takes the metric scale, and a US scale no source gives is the metric ratio.

mod extent;
mod grade;
mod master_scale;
mod on_paper;
mod page_sides;
mod stencil_scale;
mod table;
mod tables;
mod unit_scale;

use std::sync::{Arc, LazyLock};

use diacraft_doc::{Cell, CellAddr, Shape, Sheet, Value};

use crate::stencil::build::put_cell;
use crate::stencil::meta::Units;
use crate::stencil::model::us_sizes::{self, UsSize};
use crate::stencil::{MasterSpec, put};

use grade::Grade;

pub(crate) use extent::Extent;
pub(crate) use on_paper::sized_on_paper;
pub(crate) use page_sides::PageSides;

pub(crate) use tables::Tables;

pub(crate) use stencil_scale::StencilScale;

use master_scale::MasterScale;
use unit_scale::UnitScale;

pub(crate) use table::TABLE;

/// Millimetres in an inch.
const MM_PER_INCH: f64 = 25.4;

/// A drawing scale: a length on paper and the length in drawing units it stands for, each held in inches with the unit it is shown in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ratio {
    /// `PageScale`, in inches.
    pub paper: f64,
    /// `DrawingScale`, in inches.
    pub drawing: f64,
    /// The unit `PageScale` shows.
    pub paper_unit: &'static str,
    /// The unit `DrawingScale` shows.
    pub drawing_unit: &'static str,
}

/// How a family's size of a master reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Basis {
    /// The size on the master's paper: the build multiplies it by the scale's denominator.
    Paper,
    /// The size in drawing units at the master's scale: the build keeps it.
    Drawing,
}

/// The scale a master is built at for a page of `units`, what it rests on and how its size reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Found {
    pub scale: UnitScale,
    /// The units whose scale it is (metric for a master with one identity).
    pub units: Units,
    /// The size the table gives the master, in millimetres in the basis of its scale.
    pub size: Option<Extent>,
}

impl Ratio {
    /// 1:1, an inch to an inch: the scale of a master no row of the table holds, and of a paper-sized symbol or drawing aid.
    pub(crate) const ONE: Ratio = Ratio { paper: 1.0, drawing: 1.0, paper_unit: "IN", drawing_unit: "IN" };

    /// 1:`denominator` as a metric page writes it: `1000 / denominator` mm on paper to 1,000 mm (1:50 is 20 mm to 1,000 mm).
    pub(crate) const fn metric(denominator: f64) -> Ratio {
        Ratio { paper: 1000.0 / denominator / MM_PER_INCH, drawing: 1000.0 / MM_PER_INCH, paper_unit: "MM", drawing_unit: "MM" }
    }

    /// `inches` on paper to one foot: an architectural scale (1/4 in = 1 ft is 1:48, 1/8 in = 1 ft is 1:96).
    pub(crate) const fn per_foot(inches: f64) -> Ratio {
        Ratio { paper: inches, drawing: 12.0, paper_unit: "IN", drawing_unit: "FT" }
    }

    /// One inch on paper to `feet` feet: a civil engineering scale (1 in = 10 ft is 1:120).
    pub(crate) const fn inch_to_feet(feet: f64) -> Ratio {
        Ratio { paper: 1.0, drawing: feet * 12.0, paper_unit: "IN", drawing_unit: "FT" }
    }

    /// The scale two measurements of one master give: `paper_mm` on paper (a drop beyond the range of eight on a blank page) to `drawing_mm` in drawing units (a drop within the range on a
    /// template page), shown in millimetres.
    pub(crate) const fn measured(paper_mm: f64, drawing_mm: f64) -> Ratio {
        Ratio { paper: paper_mm / MM_PER_INCH, drawing: drawing_mm / MM_PER_INCH, paper_unit: "MM", drawing_unit: "MM" }
    }

    /// Whether both lengths are finite numbers above 0, the only ratios a master is built at.
    pub(crate) fn is_usable(self) -> bool {
        let usable = |n: f64| n.is_finite() && n > 0.0;
        usable(self.paper) && usable(self.drawing) && usable(self.paper / self.drawing) && usable(self.drawing / self.paper)
    }

    /// Drawing units to a unit on paper: the scale's denominator (1 for a ratio that is not usable).
    pub(crate) fn denominator(self) -> f64 {
        if self.is_usable() { self.drawing / self.paper } else { 1.0 }
    }

    /// Whether the ratio is 1:1 (or not usable, which reads as 1:1).
    pub(crate) fn is_one(self) -> bool {
        (self.denominator() - 1.0).abs() <= 1.0e-12
    }

    /// The length in drawing units that `paper` inches on the master's paper stand for: what a family writes for a fixed length of a scaled master's figure. `paper` itself when the result
    /// would not be a finite number within [`crate::draw::MAX_COORD`].
    pub(crate) fn drawing_of(self, paper: f64) -> f64 {
        let drawing = paper * self.denominator();
        if drawing.is_finite() && drawing.abs() <= crate::draw::MAX_COORD { drawing } else { paper }
    }
}

impl MasterSpec {
    /// The drawing scale this master is built at for a page of `units`: 1:1 for a master no row of the table holds, and for one whose scale is not usable or would make
    /// its size in drawing units no usable number.
    pub(crate) fn master_scale(&self, units: Units) -> Ratio {
        of(self, units).map_or(Ratio::ONE, |found| built(self, units, found).0)
    }
}

/// The table the calling thread's builds read: the shipped one, or the one a test installed.
pub(crate) fn current() -> &'static Tables {
    if let Some(installed) = crate::test_support::scale::installed() {
        return installed;
    }
    shipped()
}

/// The table DiaCraft ships.
pub(crate) fn shipped() -> &'static Tables {
    static SHIPPED: LazyLock<Tables> = LazyLock::new(|| Tables::new(TABLE));
    &SHIPPED
}

/// The scale `spec` is built at for a page of `units`: its own where the table gives one, else its stencil's; `None` for a master whose stencil has no row (1:1).
pub(crate) fn of(spec: &MasterSpec, units: Units) -> Option<Found> {
    let held = current().of_master(spec.id);
    if units == Units::Us
        && let Some(measured) = us_sizes::of(spec.id)
    {
        return measured_scale(measured, held);
    }
    let (row, own) = held?;
    // A master with one identity is one master in a drawing: it takes the metric scale on every page.
    let units = if spec.has_unit_sizes() { units } else { Units::Metric };
    let (scale, size) = match units {
        Units::Metric => (own.and_then(|m| m.metric).unwrap_or(row.metric), own.and_then(|m| m.metric_size)),
        Units::Us => (own.and_then(|m| m.us).unwrap_or(row.us), own.and_then(|m| m.us_size)),
    };
    (!scale.unsaid).then_some(Found { scale, units, size })
}

/// The US scale of a master with a row in the table of US sizes, which wins over the one its stencil has here: the row's ratio, on the kind of master page that `held`, the
/// table's own row, says. `None` for 1:1 where no row holds the stencil. The size is one in drawing units.
fn measured_scale(measured: &UsSize, held: Option<(&StencilScale, Option<&MasterScale>)>) -> Option<Found> {
    let (paper, drawing) = measured.scale;
    let ratio = Ratio { paper, drawing, paper_unit: "IN", drawing_unit: "FT" };
    let ratio = if ratio.is_one() { Ratio::ONE } else { ratio };
    let scale = match held.map(|(row, own)| own.and_then(|m| m.us).unwrap_or(row.us)).filter(|scale| !scale.unsaid) {
        Some(scale) => scale,
        None if ratio == Ratio::ONE => return None,
        None => UnitScale::one(Grade::Measured, ""),
    };
    Some(Found {
        scale: UnitScale { ratio, basis: Basis::Drawing, grade: Grade::Measured, source: "read on a US page", ..scale },
        units: Units::Us,
        size: None,
    })
}

/// `declared`, the size a family gives `spec` for a page of `units` (inches), as the master holds it in drawing units: times the denominator of its scale for a size on paper,
/// as it is for a size in drawing units or a master no row holds. The declared size where the result would not be a finite number within [`crate::draw::MAX_COORD`].
pub(crate) fn drawing_size(spec: &MasterSpec, units: Units, declared: (f64, f64)) -> (f64, f64) {
    match of(spec, units) {
        Some(found) => built_size(found, declared).unwrap_or(declared),
        None => declared,
    }
}

/// The size in drawing units of a master whose family declares `declared` and whose table entry is `found`: `None` where the scale changes nothing (a size in drawing units, 1:1, a scale that is
/// not usable) and where the result would not be a finite number within [`crate::draw::MAX_COORD`].
fn built_size(found: Found, declared: (f64, f64)) -> Option<(f64, f64)> {
    let ratio = found.scale.ratio;
    if found.scale.basis != Basis::Paper || !ratio.is_usable() || ratio.is_one() {
        return None;
    }
    let k = ratio.denominator();
    let fits = |n: f64| n.is_finite() && n.abs() <= crate::draw::MAX_COORD;
    let (width, height) = (declared.0 * k, declared.1 * k);
    (fits(width) && fits(height)).then_some((width, height))
}

/// The scale `spec` is built at for `units` with its table entry `found`, and whether the build changes its declared size: the table's ratio; 1:1 where the ratio is not usable, or where a
/// size on paper would make a size in drawing units that is no usable number, so that the scale and the size always agree.
fn built(spec: &MasterSpec, units: Units, found: Found) -> (Ratio, bool) {
    let ratio = found.scale.ratio;
    if !ratio.is_usable() {
        return (Ratio::ONE, false);
    }
    if found.scale.basis == Basis::Paper && !ratio.is_one() {
        return match built_size(found, spec.declared_size_in(units)) {
            Some(_) => (ratio, true),
            None => (Ratio::ONE, false),
        };
    }
    (ratio, false)
}

/// Whether the build changes the size `spec` declares for `units` (a size on paper of a scaled master): its cells are then written with all their digits and its formulas worked out again.
pub(crate) fn rescales(spec: &MasterSpec, units: Units) -> bool {
    of(spec, units).is_some_and(|found| built(spec, units, found).1)
}

/// A length cell of a scale, with all its digits and the unit it shows.
fn scale_cell(inches: f64, unit: &'static str) -> Cell {
    Cell::constant(Value::from_number(inches).unwrap_or_else(|| Value::from_text("1"))).with_unit(unit)
}

/// `shape`, the own shape of `spec`'s master for a page of `units`, holding the `DropOnPageScale` the table gives a thing drawn at its real size; as it is for every other
/// master.
pub(crate) fn holding_factor(spec: &MasterSpec, units: Units, mut shape: Shape) -> Shape {
    if let Some(factor) = of(spec, units).and_then(|found| found.scale.factor) {
        put_cell(Arc::make_mut(&mut shape.sheet), &CellAddr::direct("DropOnPageScale"), crate::draw::drop_scale::factor_cell(factor));
    }
    shape
}

/// Writes the master page sheet's `PageScale` and `DrawingScale` for `spec` on a page of `units`: the table's scale. → whether it wrote them; `false` for a master no row holds, whose
/// page sheet the build writes at 1:1.
pub(crate) fn put_page_scale(spec: &MasterSpec, units: Units, page_sheet: &mut Sheet) -> bool {
    let Some(found) = of(spec, units) else { return false };
    let (ratio, _) = built(spec, units, found);
    put(&mut page_sheet.cells, "PageScale", scale_cell(ratio.paper, ratio.paper_unit));
    put(&mut page_sheet.cells, "DrawingScale", scale_cell(ratio.drawing, ratio.drawing_unit));
    if let Some(kind) = found.scale.scale_type.and_then(Value::from_number) {
        put(&mut page_sheet.cells, "DrawingScaleType", Cell::constant(kind));
    }
    true
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/model/scale/tests.rs"]
mod tests;
