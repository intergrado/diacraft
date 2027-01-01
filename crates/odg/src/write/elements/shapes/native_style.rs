//! The style attributes of a new shape written from its cells.

use diacraft_doc::{Cell, CellAddr, Owner, ShapeRef, Sheet, SheetRef};

use crate::read::values::names::Ns;
use crate::write::elements::frame::Editor;
use crate::write::elements::own::PageTurn;
use crate::write::styling::fx::{self, Fill, Stands};
use crate::write::styling::stylemap::{CellVal, GRAPHIC, Op, StyleEdit, ops_for};
use crate::write::styling::{gradient, see_through};

use super::native;

impl Editor<'_, '_> {
    /// The attributes of the face of a group that draws a figure of its own, whose cells are `sheet`, whose ID is `id` and which is at `at`; `outer` is the turn of the groups round it. A gradient
    /// that the group shows and the figure's own cells do not say is laid out, and turned, for the way the figure stands, and the share of transparency of its stops is said where they all have one.
    pub(super) fn face_figure_ops(&self, sheet: &Sheet, at: Option<&ShapeRef>, id: u32, outer: PageTurn) -> Vec<Op> {
        let page = at.and_then(|at| if let Owner::Page(page) = at.owner { Some(page) } else { None });
        let shown = page.and_then(|page| self.work.shown.figures.get(&(page, id)));
        let held = |name: &str| -> Option<f64> {
            self.resolver.resolve(&SheetRef::Shape(at?.clone()), &CellAddr::direct(name))?.value.cell?.value.as_ref()?.number()
        };
        let stands = Stands::of(outer.then(sheet), sheet, held).with_outline(shown.and_then(|shown| shown.outline));
        let tile = at.and_then(|at| fx::tile_fill(sheet, at, id, false));
        let gradient = gradient::followed(sheet, shown, stands).or_else(|| fx::fill_of_standing(sheet, stands).filter(Fill::is_gradient));
        let fill = tile.or(gradient).or_else(|| fx::fill_of(sheet));
        let mut ops = styled(sheet, &[], false, (true, fill)).1;
        let see_through = shown.and_then(|shown| shown.see_through).filter(|share| !see_through::same(*share, 0.0));
        if gradient.is_some()
            && let Some(val) = see_through.and_then(see_through::opacity)
        {
            ops.retain(|o| !(o.prop == GRAPHIC && o.ns == Ns::Draw && o.local == "opacity"));
            ops.push(Op { prop: GRAPHIC, ns: Ns::Draw, local: "opacity", val });
        }
        ops
    }
}

/// The style edit, the attributes it comes to, and the cells written natively.
pub(super) fn native_style_as(sheet: &Sheet, allowed: &[&str], read: bool, fx: bool) -> (StyleEdit, Vec<Op>, Vec<&'static str>) {
    styled(sheet, allowed, read, (fx, if fx { crate::write::styling::fx::fill_of(sheet) } else { None }))
}

/// [`native_style_as`] with the shape's own gradient laid out, and turned, for the way it stands on the page.
pub(super) fn native_style_standing(sheet: &Sheet, read: bool, stands: Stands) -> (StyleEdit, Vec<Op>, Vec<&'static str>) {
    styled(sheet, &[], read, (true, crate::write::styling::fx::fill_of_standing(sheet, stands)))
}

/// [`native_style_as`] with the display form of the fill given: a gradient that the cells of the sheet do not say.
pub(super) fn native_style_filled(sheet: &Sheet, read: bool, fill: Fill) -> (StyleEdit, Vec<Op>, Vec<&'static str>) {
    styled(sheet, &[], read, (true, Some(fill)))
}

/// [`native_style_as`] with the fill's display form `tile` where there is one, else the one the cells say.
pub(super) fn native_style_tiled(sheet: &Sheet, allowed: &[&str], read: bool, tile: Option<Fill>) -> (StyleEdit, Vec<Op>, Vec<&'static str>) {
    styled(sheet, allowed, read, (true, tile.or_else(|| crate::write::styling::fx::fill_of(sheet))))
}

fn styled(sheet: &Sheet, allowed: &[&str], read: bool, (fx, fill): (bool, Option<Fill>)) -> (StyleEdit, Vec<Op>, Vec<&'static str>) {
    let mut edit = StyleEdit { fx: fill, ..StyleEdit::default() };
    let mut carried: Vec<&'static str> = Vec::new();
    cells(sheet, allowed, read, &mut edit, &mut carried);
    in_the_picture(&mut edit);
    sizes_without_end(sheet, &mut edit);
    inner_shadow(sheet, &mut edit, &mut carried);
    shadow_visible(&mut edit);
    let mut ops = line_ends_and_ops(sheet, &mut edit);
    fill_display(&edit, &mut ops);
    shadow_blur(sheet, fx, &mut ops);
    let names = edit.changes.iter().map(|(c, _)| *c).filter(|c| !carried.contains(c)).collect();
    (edit, ops, names)
}

/// The transparencies of a fill whose pattern is a picture are in its pixels: no attribute says them, and DiaCraft's data holds them.
fn in_the_picture(edit: &mut StyleEdit) {
    if matches!(edit.fx, Some(Fill::Tile { .. })) {
        edit.changes.retain(|(c, _)| !matches!(*c, "FillForegndTrans" | "FillBkgndTrans"));
    }
}

/// The style cells of a new shape as changes of its style, with those that no attribute says whole named in `carried`.
fn cells(sheet: &Sheet, allowed: &[&str], read: bool, edit: &mut StyleEdit, carried: &mut Vec<&'static str>) {
    for (name, cell) in &sheet.cells {
        let n = name.as_str();
        if super::POSE_CELLS.contains(&n) || allowed.contains(&n) {
            continue;
        }
        let Some(c) = super::static_cell(n) else { continue };
        if crate::write::styling::stylemap::is_custom_end(n, cell) {
            edit.changes.push((c, Some(CellVal::stand_in())));
            carried.push(c);
            continue;
        }
        // A line whose pattern is a master (254) is a solid stroke for another program, and the cell is tier 2.
        if crate::ext::fingerprint::is_custom_line_pattern(n, cell) {
            edit.changes.push((c, Some(CellVal { text: "1".to_owned(), number: Some(1.0), unit: None, automatic: false })));
            carried.push(c);
            continue;
        }
        let reproduced = if read { native::style_reproduced_read(n, cell) } else { native::style_reproduced(n, cell) };
        // A cell with a formula of its own is written with the value it was worked out to, and its formula rides beside it (`native::rebuilt` gives the reader's constant for it).
        // So is a constant colour of a shape an `.odg` reader made that the reader gives back in another form ([`recast`]).
        let value = if reproduced { CellVal::of(cell).ok() } else { CellVal::cached(cell).or_else(|| recast(cell, read)) };
        let Some(value) = value else { continue };
        // A line end that is no number, as one the theme gives, has no marker and no attribute: DiaCraft's data holds the cell.
        if value.number.is_none() && crate::write::styling::stylemap::ARROW_CELLS.contains(&c) {
            carried.push(c);
        }
        edit.changes.push((c, Some(value)));
    }
    for (name, _) in crate::write::styling::stylemap::MARGINS {
        let Some(cell) = sheet.cells.get(name) else { continue };
        let value = if cell.formula == diacraft_doc::FormulaSlot::Inherit {
            // A padding draws the cached length. An ODF reader rebuilds a constant from it, so the inherited cell belongs in the extension.
            carried.push(name);
            CellVal::cached(cell).filter(|v| v.number.is_some())
        } else {
            // A margin with a formula is written with the value it comes to, its formula beside it, as `cells` has it; one with no value the attribute can
            // say stays in the extension.
            CellVal::of(cell).ok().or_else(|| CellVal::cached(cell).filter(|v| v.number.is_some()))
        };
        if let Some(value) = value {
            edit.margins.push((name, Some(value)));
        }
    }
}

/// The value of a constant colour, of a shape an `.odg` reader made, that is not in capitals: the attribute says it for every program, and the cell, which the reader gives back in capitals, is
/// carried against that form (`fx::display_of`). Nothing for a cell that holds an error or another file's content, which is carried whole.
fn recast(cell: &Cell, read: bool) -> Option<CellVal> {
    if !read || cell.extra.is_some() || !cell.raw.is_empty() {
        return None;
    }
    CellVal::of(cell).ok()
}

/// A size beside no end is no attribute: the markers say how big an end is, and a file with no end says nothing of its size, so the reader gives the cell back as none. It is
/// tier 2, as every cell the markup cannot say is (it was counted as written and dropped without a word).
fn sizes_without_end(sheet: &Sheet, edit: &mut StyleEdit) {
    edit.changes.retain(|(c, _)| !sizes_nothing(sheet, c));
}

/// Whether the style cell `name` is a line end's size that no end stands beside in `sheet`: the end's cell is none, or is the number 0 (no end). The file's markers cannot say
/// such a size, so it is not a cell written natively.
fn sizes_nothing(sheet: &Sheet, name: &str) -> bool {
    let end = match name {
        "BeginArrowSize" => "BeginArrow",
        "EndArrowSize" => "EndArrow",
        _ => return false,
    };
    sheet.cell(end).and_then(|c| c.value.as_ref()?.number()).is_none_or(|n| n == 0.0)
}

/// An inner shadow is written hidden, since ODF has none: the pattern the model holds is carried.
fn inner_shadow(sheet: &Sheet, edit: &mut StyleEdit, carried: &mut Vec<&'static str>) {
    if crate::write::styling::fx::inner_shadow(sheet) && crate::write::styling::fx::shadow_on(sheet) {
        for (cell, value) in edit.changes.iter_mut().filter(|(c, _)| *c == "ShdwPattern") {
            *value = Some(crate::write::styling::fx::hidden_shadow());
            carried.push(*cell);
        }
    }
}

/// The shadow is visible in the file when the cell that says so is written natively as 1: only then does the reader give `ShapeShdwType` 1 (`stylemap`).
fn shadow_visible(edit: &mut StyleEdit) {
    edit.shadow_visible = Some(edit.changes.iter().any(|(c, v)| *c == "ShdwPattern" && v.as_ref().and_then(|v| v.number) == Some(1.0)));
}

/// A new shape holds every cell it has (the engine's save gives it constants), so a line end is worked out from its own cells; and every change comes to attributes, or its whole group
/// is left out as tier 2.
fn line_ends_and_ops(sheet: &Sheet, edit: &mut StyleEdit) -> Vec<Op> {
    super::line_end_numbers(edit, sheet);
    let mut ops: Vec<Op>;
    loop {
        ops = Vec::new();
        let mut failed: Option<&'static str> = None;
        for (cell, value) in &edit.changes {
            match ops_for(cell, value.as_ref(), edit) {
                Ok(more) => ops.extend(more),
                Err(_) => {
                    failed = Some(*cell);
                    break;
                }
            }
        }
        let Some(bad) = failed else { break };
        let group: &[&str] = if crate::write::styling::stylemap::MARGINS.iter().any(|(m, _)| *m == bad) {
            &["TopMargin", "BottomMargin", "LeftMargin", "RightMargin"]
        } else if crate::write::styling::stylemap::ARROW_CELLS.contains(&bad) {
            &crate::write::styling::stylemap::ARROW_CELLS
        } else {
            &[]
        };
        edit.changes.retain(|(c, _)| *c != bad && !group.contains(c));
        if group.contains(&"TopMargin") {
            edit.margins.clear();
        }
        super::line_end_numbers(edit, sheet);
    }
    ops
}

/// The display form of the fill, after the cells' own attributes: what it writes for an attribute takes the place of theirs.
fn fill_display(edit: &StyleEdit, ops: &mut Vec<Op>) {
    let said = edit.fx_ops();
    ops.retain(|o| !said.iter().any(|s| s.prop == o.prop && s.ns == o.ns && s.local == o.local));
    ops.extend(said);
}

/// The blur of a visible shadow, for the programs that draw it.
fn shadow_blur(sheet: &Sheet, fx: bool, ops: &mut Vec<Op>) {
    if fx && let Some(blur) = crate::write::styling::fx::shadow_blur_op(sheet, ops) {
        ops.push(blur);
    }
}
