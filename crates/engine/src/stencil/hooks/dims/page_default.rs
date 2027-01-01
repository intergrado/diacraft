//! The page default of the dimensions: one precision, one unit and one units display for all dimensions of a page, of both stencils. Three `User`
//! rows of the page hold them, as places in the lists of the Shape Data rows, under the names the reference application uses, so that a default goes along in a file both ways.
//!
//! The masters' Precision and Units Display are formulas that read these rows, so every dimension follows at once, and one with a choice of its own holds that choice over the formula. An angle has no
//! unit of length: the default of its precision is a row of its own.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Owner, RowKey, ShapeRef, SheetRef, Value};

use super::{UNITS, formula_of, master_of, missing, prop_text, user_number};
use crate::draw::actions::Handler;
use crate::draw::{Problem, Reader, settle_pages};
use crate::stencil::{Units, number_text};

/// The `User` rows of the page: the precision, the unit, the units display, and the precision of the angles (ours).
const PRECISION: &str = "LPrec";
const UNIT: &str = "LUnits";
const DISPLAY: &str = "ShowUnits";
const ANGLE_PRECISION: &str = "DiaCraftAnglePrec";

/// The items of the Precision and the Units Display rows, in order (M10).
const PRECISIONS: &str = "0;0.0;0.00;0.000;0.0000";
const DISPLAYS: &str = "Don't Show Units;Show Units";

/// The `User` row of a dimension that takes the page's unit after its own Set As Page Default or Revert To Page Default alone: 1 from then on.
pub(in crate::stencil) const TAKES_PAGE: &str = "TakesPageUnits";

/// The one dimension that holds [`TAKES_PAGE`].
const TAKES_LATER: &str = "dimensioning-architectural.room-measure";

/// The places in the lists that the first dimension of a page brings: two decimals in the page's unit, not shown; and from Dimensioning - Architectural on a page in US units feet and inches, shown.
const ENGINEERING: [u8; 3] = [2, 0, 0];
const ARCHITECTURAL: [u8; 3] = [2, 1, 1];

pub(in crate::stencil) const SET_PAGE_DEFAULT: Handler = Handler { key: "set_as_page_default", word: "set_as_page_default", run: set };

pub(in crate::stencil) const REVERT_TO_PAGE_DEFAULT: Handler = Handler { key: "revert_to_page_default", word: "revert_to_page_default", run: revert };

/// What the first dimension of a page of `units` brings when it comes from `stencil`. On a metric page the two stencils are alike in this too (ours: no metric file of Architectural was read).
fn brought(stencil: &str, units: Units) -> [u8; 3] {
    if stencil == "dimensioning-architectural" && units == Units::Us { ARCHITECTURAL } else { ENGINEERING }
}

/// The formulas of the dimension `id`, built for a page of `units`, that read the page default: its precision, the place of the page's unit (0 for the page's own drawing unit) and its units display. A page with no default, as
/// one that a dimension was pasted on, gives what the dimension's own stencil brings.
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) fn formulas(id: &str, units: Units) -> [String; 3] {
    let [precision, unit, display] = brought(id.split('.').next().unwrap_or_default(), units);
    [
        format!("INDEX(IFERROR(ThePage!User.{PRECISION},{precision}),\"{PRECISIONS}\")"),
        format!("IFERROR(ThePage!User.{UNIT},{unit})"),
        format!("INDEX(IFERROR(ThePage!User.{DISPLAY},{display}),\"{DISPLAYS}\")"),
    ]
}

/// The formula of an angle's precision: the page's for angles, and else one decimal.
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) fn angle_precision() -> String {
    format!("INDEX(IFERROR(ThePage!User.{ANGLE_PRECISION},1),\"{PRECISIONS}\")")
}

/// Whether the master `id` measures a length, whose unit and precision a page default says.
fn measures_a_length(id: &str) -> bool {
    let short = id.strip_prefix("dimensioning-engineering.").or_else(|| id.strip_prefix("dimensioning-architectural."));
    short.is_some_and(|short| !is_angle(id) && !matches!(short, "centerline" | "special-characters"))
}

fn is_angle(id: &str) -> bool {
    id.starts_with("dimensioning-engineering.angle-")
}

fn row(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

/// The place of the page's row `name`, `None` where the page holds none.
fn held(doc: &Document, page: u32, name: &str) -> Option<f64> {
    let sheet = SheetRef::Page(doc.page(page)?.id);
    let reader = Reader::new(doc);
    reader.is_set(&sheet, &row(name)).then(|| reader.addr_number(&sheet, &row(name)))
}

fn write(doc: &mut Document, page: u32, rows: &[(&str, f64)]) -> Result<(), Problem> {
    let slot = doc.pages.iter().position(|p| p.id == page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let target = doc.pages.get_mut(slot).ok_or_else(|| Problem::failed("the page went away"))?;
    let sheet = Arc::make_mut(&mut Arc::make_mut(target).sheet);
    for (name, place) in rows {
        sheet.set_cell(&row(name), Cell::constant(Value::from_text(&number_text(*place)))).map_err(|e| Problem::failed(e.to_string()))?;
    }
    Ok(())
}

/// Gives a page that holds no default the one that its first dimension brings, `master` dropped from `stencil` (its own where that is not said), before the drop works its number out. It is part of
/// the drop's edit.
pub(crate) fn join(doc: &mut Document, page: u32, master: &str, stencil: Option<&str>) -> Result<(), Problem> {
    if !measures_a_length(master) || doc.page(page).is_none() || [PRECISION, UNIT, DISPLAY].iter().any(|name| held(doc, page, name).is_some()) {
        return Ok(());
    }
    let places = brought(stencil.unwrap_or_else(|| master.split('.').next().unwrap_or_default()), Units::of_page(doc, page));
    let [precision, unit, display] = places.map(f64::from);
    write(doc, page, &[(PRECISION, precision), (UNIT, unit), (DISPLAY, display)])
}

/// The place of `item` in `list`, `None` where it is none of it.
fn place(list: &str, item: &str) -> Option<f64> {
    list.split(';').position(|held| held == item).and_then(|at| u32::try_from(at).ok()).map(f64::from)
}

/// The item of `list` at the place `at`, and the first one where there is none.
fn item(list: &str, at: f64) -> &str {
    let mut items = list.split(';');
    let first = items.next().unwrap_or_default();
    items.zip(1_u32..).find(|(_, place)| (f64::from(*place) - at).abs() < 0.5).map_or(first, |(held, _)| held)
}

/// Shape `id` of `page`, and the id of its master.
fn found(doc: &Document, page: u32, id: u32) -> Result<(ShapeRef, &'static str), Problem> {
    let at = doc.find_shape(Owner::Page(page), id).ok_or_else(|| missing(id, page))?;
    let master = master_of(doc, &at).unwrap_or_default();
    Ok((at, master))
}

/// Set As Page Default: the shape's precision, unit and units display become the page's. One that takes the page's unit leaves that as it is.
fn set(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let (at, master) = found(doc, page, id)?;
    let sheet = SheetRef::Shape(at.clone());
    let precision = place(PRECISIONS, &prop_text(doc, &sheet, "Precision")).unwrap_or(2.0);
    let before = doc.clone();
    if is_angle(master) {
        write(doc, page, &[(ANGLE_PRECISION, precision)])?;
    } else {
        let chosen = user_number(doc, &sheet, "UnitIndex");
        let waits = master == TAKES_LATER && user_number(doc, &sheet, TAKES_PAGE) == 0.0;
        let unit = match chosen {
            chosen if chosen > 0.0 => chosen,
            _ if waits => 0.0,
            _ => held(doc, page, UNIT).unwrap_or(0.0),
        };
        let display = place(DISPLAYS, &prop_text(doc, &sheet, "UnitsDisplay")).unwrap_or(0.0);
        write(doc, page, &[(PRECISION, precision), (UNIT, unit), (DISPLAY, display)])?;
        take_page(doc, page, &at, id)?;
    }
    settle_pages(doc, &before)?;
    crate::stencil::hooks::fields::refresh_page(doc, page);
    Ok(())
}

/// Lets a dimension that holds [`TAKES_PAGE`] take the page's unit from now on.
fn take_page(doc: &mut Document, page: u32, at: &ShapeRef, id: u32) -> Result<(), Problem> {
    if !Reader::new(doc).is_set(&SheetRef::Shape(at.clone()), &row(TAKES_PAGE)) {
        return Ok(());
    }
    let shape = crate::draw::shape_mut(doc, page, &at.path).ok_or_else(|| missing(id, page))?;
    let one = Cell::constant(Value::from_text("1"));
    Arc::make_mut(&mut shape.sheet).set_cell(&row(TAKES_PAGE), one).map_err(|e| Problem::failed(e.to_string()))?;
    Ok(())
}

/// Revert To Page Default: the page's precision and units display become the shape's, and its unit where the shape takes the page's. The Units row is never written, and a dimension whose Units names
/// another unit than the page's stays as it is.
fn revert(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let (at, master) = found(doc, page, id)?;
    let sheet = SheetRef::Shape(at.clone());
    let rows: &[(&str, &str, &str)] = if is_angle(master) {
        &[("Precision", ANGLE_PRECISION, PRECISIONS)]
    } else {
        &[("Precision", PRECISION, PRECISIONS), ("UnitsDisplay", DISPLAY, DISPLAYS)]
    };
    if doc.page(page).is_none() {
        return Err(Problem::bad(format!("there is no page {page}")));
    }
    if !is_angle(master) {
        let Some(unit) = held(doc, page, UNIT) else { return Ok(()) };
        let own = prop_text(doc, &sheet, "Units");
        if !own.is_empty() && own != item(UNITS, 0.0) && own != item(UNITS, unit) {
            // An explicit unit of its own: its text stays as it is.
            return Ok(());
        }
    }
    let before = doc.clone();
    for (prop, name, list) in rows {
        let Some(default) = held(doc, page, name) else { continue };
        let addr = CellAddr::in_row("Property", None, RowKey::name(prop), "Value");
        take_default(doc, (page, id), &at, &addr, item(list, default))?;
    }
    if !is_angle(master) {
        take_page(doc, page, &at, id)?;
    }
    settle_pages(doc, &before)?;
    crate::stencil::hooks::fields::refresh_page(doc, page);
    Ok(())
}

/// Lets the Shape Data value at `addr` of the shape be the page's, `text`: where the master reads the page, the shape takes the master's formula again, and else the value is written.
fn take_default(doc: &mut Document, (page, id): (u32, u32), at: &ShapeRef, addr: &CellAddr, text: &str) -> Result<(), Problem> {
    let shape = crate::draw::shape_mut(doc, page, &at.path).ok_or_else(|| missing(id, page))?;
    Arc::make_mut(&mut shape.sheet).remove_cell(addr);
    let reads_the_page = formula_of(doc, &SheetRef::Shape(at.clone()), addr).is_some_and(|formula| formula.contains("ThePage!User."));
    let value = Cell::constant(Value::from_text(text)).with_unit("STR");
    let cell = if reads_the_page { Cell { formula: FormulaSlot::Inherit, ..value } } else { value };
    let shape = crate::draw::shape_mut(doc, page, &at.path).ok_or_else(|| missing(id, page))?;
    Arc::make_mut(&mut shape.sheet).set_cell(addr, cell).map_err(|e| Problem::failed(e.to_string()))?;
    Ok(())
}
