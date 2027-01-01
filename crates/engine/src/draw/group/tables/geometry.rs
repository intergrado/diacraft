//! Where the rows of a table stand, worked out from its cells, and new row heights written onto the group, the cells and the lines.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, MemberMark, RowKey, Shape, ShapeRef, TableMark, Value};

use crate::draw::{Problem, shape_mut};

/// The rows of a table as they stand, in drawing units.
pub(super) struct Grid {
    height: f64,
    /// The top edge of each row and the bottom of the last, from the top of the table.
    edges: Vec<f64>,
    /// How much words made each row taller than the table had it.
    growth: Vec<f64>,
}

impl Grid {
    /// The rows of the table's group `group`, whose mark is `mark`. A row edge that no cell begins or ends at is put between its neighbours, by the heights of the file.
    pub(super) fn of(group: &Shape, mark: &TableMark) -> Grid {
        let height = number(group, "Height");
        let rows = mark.row_heights.len();
        let mut edges: Vec<Option<f64>> = vec![None; rows.saturating_add(1)];
        for member in group.children.iter() {
            let Some(MemberMark::Cell(cell)) = member.ext.get().and_then(|data| MemberMark::of(&data.odf)) else { continue };
            let top = height - (number(member, "PinY") - number(member, "LocPinY") + number(member, "Height"));
            let ends = [(cell.row, top), (cell.row.saturating_add(cell.rows_spanned), top + number(member, "Height"))];
            for (row, edge) in ends {
                if let Some(slot) = usize::try_from(row).ok().and_then(|row| edges.get_mut(row)) {
                    *slot = Some(edge);
                }
            }
        }
        if let Some(first) = edges.first_mut() {
            *first = Some(0.0);
        }
        if let Some(last) = edges.last_mut() {
            *last = Some(height);
        }
        let edges = filled(&edges, &mark.row_heights);
        let growth = (0..rows).map(|row| mark.row_growth.get(row).copied().unwrap_or(0.0) * height).collect();
        Grid { height, edges, growth }
    }

    /// The top edge of each row and the bottom of the last, from the top of the table.
    pub(super) fn edges(&self) -> &[f64] {
        &self.edges
    }

    /// The height of each row.
    pub(super) fn heights(&self) -> Vec<f64> {
        self.edges.windows(2).map(|pair| pair.last().copied().unwrap_or(0.0) - pair.first().copied().unwrap_or(0.0)).collect()
    }

    /// The height of each row without what words added: what the table shows as the file has it, scaled as the table since.
    pub(super) fn shown(&self) -> Vec<f64> {
        self.heights().iter().zip(&self.growth).map(|(height, growth)| (height - growth).max(0.0)).collect()
    }

    /// The growth of the rows when their heights are `heights`, each as a share of the new table height; empty when no row is taller than the table had it.
    pub(super) fn growth_shares(&self, heights: &[f64]) -> Vec<f64> {
        let total: f64 = heights.iter().sum();
        let growth: Vec<f64> = heights.iter().zip(self.shown()).map(|(new, shown)| (new - shown).max(0.0)).collect();
        if total <= 0.0 || growth.iter().all(|g| *g <= 1e-9) {
            return Vec::new();
        }
        growth.into_iter().map(|g| g / total).collect()
    }
}

/// The edges that are not known put between the known ones around them, in the proportions of `stated`.
pub(super) fn filled(edges: &[Option<f64>], stated: &[f64]) -> Vec<f64> {
    let mut out: Vec<f64> = Vec::with_capacity(edges.len());
    let mut from = 0_usize;
    for (at, edge) in edges.iter().enumerate() {
        let Some(edge) = *edge else { continue };
        let start = out.get(from).copied().unwrap_or(0.0);
        let span: f64 = stated.iter().skip(from).take(at.saturating_sub(from)).sum();
        let mut done = 0.0;
        for (step, row) in (from.saturating_add(1)..at).enumerate() {
            done += stated.get(from.saturating_add(step)).copied().unwrap_or(0.0);
            let count = |rows: usize| u32::try_from(rows).map_or(0.0, f64::from);
            let share = if span > 0.0 { done / span } else { count(row - from) / count(at - from) };
            out.push(start + (edge - start) * share);
        }
        out.push(edge);
        from = at;
    }
    out
}

/// The number a cell of `shape` holds, 0 when it holds none.
pub(super) fn number(shape: &Shape, name: &str) -> f64 {
    shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number).unwrap_or(0.0)
}

/// Gives the table at `table` rows of `heights`: its frame grows or shrinks with its top left corner where it was, and the cells and the lines take the new places.
pub(super) fn write(next: &mut Document, table: &ShapeRef, grid: &Grid, heights: &[f64]) -> Result<(), Problem> {
    let page = match table.owner {
        diacraft_doc::Owner::Page(page) => page,
        diacraft_doc::Owner::Master(_) => return Ok(()),
    };
    let mut edges = vec![0.0];
    let mut total = 0.0;
    for height in heights {
        total += height;
        edges.push(total);
    }
    crate::draw::checked("height", total)?;
    let group = next.shape(table).ok_or_else(|| Problem::failed("the table is gone"))?;
    let (group_id, moved) = (group.id, frame_of(group, grid.height, total));
    write_frame(next, table, moved)?;
    let group = shape_mut(next, page, &table.path).ok_or_else(|| Problem::failed("the table is gone"))?;
    for at in 0..group.children.len() {
        let Some(member) = group.children.get_mut(at) else { continue };
        match member.ext.get().and_then(|data| MemberMark::of(&data.odf)) {
            Some(MemberMark::Cell(cell)) => {
                let ends = [cell.row, cell.row.saturating_add(cell.rows_spanned)];
                let [top, bottom] = ends.map(|row| usize::try_from(row).ok().and_then(|row| edges.get(row)).copied().unwrap_or(0.0));
                place(Arc::make_mut(member), group_id, total, (top, bottom));
            }
            Some(MemberMark::Lines) => stretch(Arc::make_mut(member), grid, &edges, total),
            None => {}
        }
    }
    Ok(())
}

/// Writes the values `cells` into the cells of the table's group at `table`.
pub(super) fn write_frame(next: &mut Document, table: &ShapeRef, cells: Vec<(&'static str, f64)>) -> Result<(), Problem> {
    let sheet = diacraft_doc::SheetRef::Shape(table.clone());
    for (name, value) in cells {
        // A cell that a GUARD holds keeps its place: the table grows about it.
        let _ = diacraft_calc::write_value(next, &sheet, &CellAddr::direct(name), &length(value), diacraft_doc::WriteOrigin::Drawing)?;
    }
    Ok(())
}

/// The cells of the group that change with a new width `width`, with their new values: the top left corner keeps its place.
pub(super) fn frame_wide(group: &Shape, width: f64) -> Vec<(&'static str, f64)> {
    let (old, loc_x) = (number(group, "Width"), number(group, "LocPinX"));
    let new_loc_x = if old > 0.0 { loc_x * width / old } else { width / 2.0 };
    let angle = number(group, "Angle");
    let flip = if number(group, "FlipX") == 0.0 { 1.0 } else { -1.0 };
    let by = (new_loc_x - loc_x) * flip;
    let mut cells = vec![("Width", width)];
    cells.push(("PinX", number(group, "PinX") + angle.cos() * by));
    cells.push(("PinY", number(group, "PinY") + angle.sin() * by));
    // A pin in the middle is a formula that follows the width by itself.
    if group.sheet.cell("LocPinX").is_none_or(|cell| !matches!(cell.formula, diacraft_doc::FormulaSlot::Local(_))) {
        cells.push(("LocPinX", new_loc_x));
    }
    cells
}

/// The cells of the group that change with a new height `total`, from the height `old`, with their new values.
pub(crate) fn frame_of(group: &Shape, old: f64, total: f64) -> Vec<(&'static str, f64)> {
    let loc_y = number(group, "LocPinY");
    let new_loc_y = if old > 0.0 { loc_y * total / old } else { total / 2.0 };
    let angle = number(group, "Angle");
    let flip = if number(group, "FlipY") == 0.0 { 1.0 } else { -1.0 };
    // The top left corner keeps its place: the pin moves by what the corner would move against it.
    let by = (old - loc_y - (total - new_loc_y)) * flip;
    let mut cells = vec![("Height", total)];
    cells.push(("PinX", number(group, "PinX") - angle.sin() * by));
    cells.push(("PinY", number(group, "PinY") + angle.cos() * by));
    // A pin in the middle is a formula that follows the height by itself.
    if group.sheet.cell("LocPinY").is_none_or(|cell| !matches!(cell.formula, diacraft_doc::FormulaSlot::Local(_))) {
        cells.push(("LocPinY", new_loc_y));
    }
    cells
}

/// A length in inches as a cell takes it.
fn length(inches: f64) -> diacraft_units::Quantity {
    diacraft_units::Quantity::new(inches, diacraft_units::Unit::Inch)
}

/// Puts the cell `member` of the group `group`, `total` high, between `top` and `bottom` from the top of the table: its shares of the group's height.
fn place(member: &mut Shape, group: u32, total: f64, (top, bottom): (f64, f64)) {
    let height = bottom - top;
    let center = total - (top + bottom) / 2.0;
    tie(member, group, "Height", total, [("PinY", center), ("Height", height)], ("LocPinY", height / 2.0));
}

/// Ties the cells `shares` of `member`, each with its value, to the `size` (`Width` or `Height`) of the group `group`, which is `total`, and gives `middle` its value.
pub(super) fn tie(member: &mut Shape, group: u32, size: &str, total: f64, shares: [(&str, f64); 2], middle: (&str, f64)) {
    let share = |value: f64| if total > 0.0 { value / total } else { 0.0 };
    let sheet = Arc::make_mut(&mut member.sheet);
    // A cell more than a sheet may hold is refused, and the member then keeps the place it had.
    for (name, value) in shares {
        let formula = format!("Sheet.{group}!{size}*{}", share(value));
        let _ = sheet.set_cell(&CellAddr::direct(name), Cell::with_formula(&formula, Some(Value::number9(value))).with_unit("IN"));
    }
    if let Some(mut cell) = sheet.cell(middle.0).cloned() {
        cell.value = Some(Value::number9(middle.1));
        let _ = sheet.set_cell(&CellAddr::direct(middle.0), cell);
    }
}

/// Moves the points of the lines: each stays at its distance from the row edge next to it.
fn stretch(member: &mut Shape, grid: &Grid, edges: &[f64], total: f64) {
    let mut points: Vec<(CellAddr, Cell)> = Vec::new();
    for section in member.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry") {
        for row in &section.rows {
            let (Some(ix), Some(cell)) = (row.ix, row.cells.get("Y")) else { continue };
            let Some(share) = cell.value.as_ref().and_then(Value::number) else { continue };
            let from_top = (1.0 - share) * grid.height;
            let moved = moved_edge(&grid.edges, edges, from_top);
            let share = if total > 0.0 { 1.0 - moved / total } else { 0.0 };
            let mut cell = cell.clone();
            cell.value = Some(Value::number9(share));
            points.push((CellAddr::in_row("Geometry", section.ix, RowKey::Ix(ix), "Y"), cell));
        }
    }
    let sheet = Arc::make_mut(&mut member.sheet);
    for (addr, cell) in points {
        let _ = sheet.set_cell(&addr, cell);
    }
}

/// Where a point that was `at` from the start of the edges `old`, which rise, stands among the edges `new`: as far from the nearest edge as it was. The edges are searched by halves, since a table's lines
/// hold thousands of points.
pub(super) fn moved_edge(old: &[f64], new: &[f64], at: f64) -> f64 {
    let above = old.partition_point(|edge| *edge < at);
    let distance = |place: usize| old.get(place).map(|edge| (edge - at).abs());
    let nearest = match above.checked_sub(1) {
        Some(below) if distance(above).is_none_or(|far| distance(below).is_some_and(|near| near <= far)) => below,
        _ => above,
    };
    match old.get(nearest).zip(new.get(nearest)) {
        Some((edge, new)) => new + (at - edge),
        None => at,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/group/tables/geometry/tests.rs"]
mod tests;
