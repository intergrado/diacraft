//! The body of a part of a structure that is open until a person gives the part a colour (`docs/commands/themes.md`).
//!
//! The `NoFill` of such a body tells a colour that a person chose from the theme's by the value alone, and **white is what the theme answers with none**. So a colour given to the part writes a plain 0 there, a
//! plain 1 in the bar of its heading, so that the box paints both without a hole, and a plain 1 in a `FillPattern` that asks the same question. What hands the fill back to the theme makes the part a fresh one again.

use diacraft_doc::{Cell, CellAddr, Document, Resolved, Resolver, RowKey, SectionKey, SheetRef};

use super::{Edits, New};
use crate::stencil::container::{Bars, OPEN, STYLE_ROW, StyleSpec, find_style, has_open_body, pattern_of_the_heading};
use crate::stencil::theme_call::{self, Asks};

/// A fill was given to the shape, a colour, a colour of the theme, a pattern or a gradient: its body takes it whatever the theme answers, and its heading shows.
/// The bar of the heading of a pool or a lane takes no fill then, so the box paints heading and body in one.
pub(super) fn fill(doc: &Document, sheet: &SheetRef, edits: &mut Edits) {
    let res = Resolver::new(doc);
    if formula_cell(&res, sheet, &CellAddr::direct("FillPattern")).is_some_and(theme_call::is_pattern_of_the_theme) {
        edits.put(doc, sheet, CellAddr::direct("FillPattern"), &New::whole(1));
    }
    let mut opened = false;
    for (ix, no_fill) in figures(&res, sheet) {
        let addr = CellAddr::in_section("Geometry", ix, "NoFill");
        let open =
            no_fill.formula.cell.is_some_and(theme_call::is_open_body) || edits.planned_cell(sheet, &addr).is_some_and(theme_call::is_open_body);
        if open {
            edits.put(doc, sheet, addr, &New::whole(0));
            opened = true;
        }
    }
    let is_filled = || body(&res, sheet).is_some_and(|(_, no_fill)| plain_zero(&no_fill));
    if is_open_part(&res, sheet)
        && (opened || is_filled())
        && let Some((bar, _)) = figures(&res, sheet).into_iter().next()
    {
        edits.put(doc, sheet, CellAddr::in_section("Geometry", bar, "NoFill"), &New::whole(1));
    }
}

/// Use Default on the fill of a part with a heading for a theme: its cells are again as a fresh part has them. → whether the shape is such a part, and nothing else is to be written for its fill. A part that
/// draws none of it keeps its pattern (`hidden`).
pub(super) fn hand_back(doc: &Document, sheet: &SheetRef, hidden: bool, edits: &mut Edits) -> bool {
    let res = Resolver::new(doc);
    let Some(style) = style_of_a_theme(&res, sheet) else { return false };
    put_formula(&res, doc, sheet, "FillForegnd", &theme_call::call(Asks::Fill, OPEN), edits);
    if !hidden {
        put_formula(&res, doc, sheet, "FillPattern", &pattern_of_the_heading(style), edits);
    }
    edits.remove(doc, sheet, CellAddr::direct("FillGradientEnabled"));
    reopen_with(&res, doc, sheet, edits);
    true
}

/// The theme takes the fill of the shape again (Use Default, a Quick Style): a body that a person's colour filled is open once more, and the bar of the
/// heading holds the `NoFill` a fresh part has.
pub(super) fn reopen(doc: &Document, sheet: &SheetRef, edits: &mut Edits) {
    let res = Resolver::new(doc);
    reopen_with(&res, doc, sheet, edits);
}

/// [`reopen`] with the cells as `res` reads them.
fn reopen_with(res: &Resolver<'_>, doc: &Document, sheet: &SheetRef, edits: &mut Edits) {
    if !style_of_a_theme(res, sheet).is_some_and(has_open_body) {
        return;
    }
    if let Some((bar, _)) = figures(res, sheet).into_iter().next() {
        restore_bar(doc, sheet, bar, edits);
    }
    // A body that a person's colour filled holds a plain 0.
    let Some((ix, no_fill)) = body(res, sheet) else { return };
    if no_fill.formula.cell.and_then(|cell| cell.formula.text()).is_some() || number(&no_fill) != Some(0.0) {
        return;
    }
    let open = theme_call::open_body(OPEN);
    if let (Some(formula), Some(value)) = (open.formula.text(), open.value.as_ref()) {
        let new = New::Formula { formula: formula.to_owned(), value: value.text().to_owned() };
        edits.put(doc, sheet, CellAddr::in_section("Geometry", ix, "NoFill"), &new);
    }
}

/// Puts the bar of the heading back as a fresh part has it: its own plain 0 where it holds an outline of its own, else no cell of its own, so it
/// reads its master's.
fn restore_bar(doc: &Document, sheet: &SheetRef, ix: Option<u32>, edits: &mut Edits) {
    let addr = CellAddr::in_section("Geometry", ix, "NoFill");
    if owns_its_outline(doc, sheet, ix) {
        edits.put(doc, sheet, addr, &New::whole(0));
    } else {
        edits.remove(doc, sheet, addr);
    }
}

/// Whether the shape holds the `Geometry` section `ix` of its own, with rows: the bar of a fresh outline of its own holds a plain 0.
fn owns_its_outline(doc: &Document, sheet: &SheetRef, ix: Option<u32>) -> bool {
    doc.sheet_of(sheet).and_then(|held| held.section(&SectionKey::new("Geometry", ix))).is_some_and(|section| !section.rows.is_empty())
}

/// Whether the body of a pool or a lane is open (`true`), as a fresh one is, or filled by what a person gave (`false`). `None` for every other shape.
pub(super) fn is_open(doc: &Document, sheet: &SheetRef) -> Option<bool> {
    let res = Resolver::new(doc);
    if !is_open_part(&res, sheet) {
        return None;
    }
    let (_, no_fill) = body(&res, sheet)?;
    Some(no_fill.formula.cell.is_some_and(theme_call::is_open_body))
}

/// Whether the sheet is a pool or a lane whose body the theme leaves open, so a fill given through a group fills it whole.
pub(super) fn is_open_part(res: &Resolver<'_>, sheet: &SheetRef) -> bool {
    style_of_a_theme(res, sheet).is_some_and(has_open_body) && body(res, sheet).is_some()
}

/// The `IX` and the resolved `NoFill` of each figure of a sheet that has one.
fn figures<'a>(res: &Resolver<'a>, sheet: &SheetRef) -> Vec<(Option<u32>, Resolved<'a>)> {
    let keys = res.effective_sections(sheet, "Geometry").unwrap_or_default();
    keys.into_iter()
        .filter_map(|key| {
            let found = res.resolve(sheet, &CellAddr::in_section("Geometry", key.ix, "NoFill"))?;
            (found.formula.cell.is_some() || found.value.cell.is_some()).then_some((key.ix, found))
        })
        .collect()
}

/// The body of a pool or a lane: the first figure after the bar of the heading that takes a line. (The divider of a pool, a line alone, comes after it.)
fn body<'a>(res: &Resolver<'a>, sheet: &SheetRef) -> Option<(Option<u32>, Resolved<'a>)> {
    figures(res, sheet).into_iter().skip(1).find(|(ix, _)| no_line(res, sheet, *ix) == Some(0.0))
}

/// Whether the sheet is still drawn as a part with a heading: its first figure is the bar of the heading, which takes no line. A shape changed to another one keeps the rows of the part and draws none of its
/// figures.
fn draws_a_bar(res: &Resolver<'_>, sheet: &SheetRef) -> bool {
    figures(res, sheet).first().is_some_and(|(ix, _)| no_line(res, sheet, *ix) == Some(1.0))
}

/// The `NoLine` of the figure `ix`.
fn no_line(res: &Resolver<'_>, sheet: &SheetRef, ix: Option<u32>) -> Option<f64> {
    let found = res.resolve(sheet, &CellAddr::in_section("Geometry", ix, "NoLine"))?;
    number(&found)
}

/// The cell with the formula at `addr` of `sheet`.
fn formula_cell<'a>(res: &Resolver<'a>, sheet: &SheetRef, addr: &CellAddr) -> Option<&'a Cell> {
    res.resolve(sheet, addr)?.formula.cell
}

/// The number that the resolved cell holds.
fn number(found: &Resolved<'_>) -> Option<f64> {
    found.value.cell?.value.as_ref()?.number()
}

/// Whether the resolved cell holds a plain 0, with no formula: as an earlier fill left the body of a pool or a lane.
fn plain_zero(found: &Resolved<'_>) -> bool {
    let Some(cell) = found.formula.cell else { return false };
    cell.formula.text().is_none() && number(found) == Some(0.0)
}

/// The style of the part `sheet` where its heading takes the fill of a theme, `None` for every other shape.
fn style_of_a_theme(res: &Resolver<'_>, sheet: &SheetRef) -> Option<&'static StyleSpec> {
    if !draws_a_bar(res, sheet) {
        return None;
    }
    let row = CellAddr::in_row("User", None, RowKey::name(STYLE_ROW), "Value");
    let id = res.resolve(sheet, &row)?.value.cell?.value.as_ref()?.text();
    find_style(id.trim()).filter(|style| style.bars == Bars::OfTheTheme)
}

/// Plans `cell`'s formula for the cell `name`, unless the shape holds that formula already: a part that nobody gave a colour is not written.
fn put_formula(res: &Resolver<'_>, doc: &Document, sheet: &SheetRef, name: &str, cell: &Cell, edits: &mut Edits) {
    let addr = CellAddr::direct(name);
    let (Some(formula), Some(value)) = (cell.formula.text(), cell.value.as_ref()) else { return };
    if formula_cell(res, sheet, &addr).and_then(|held| held.formula.text()) == Some(formula) {
        return;
    }
    edits.put(doc, sheet, addr, &New::Formula { formula: formula.to_owned(), value: value.text().to_owned() });
}
