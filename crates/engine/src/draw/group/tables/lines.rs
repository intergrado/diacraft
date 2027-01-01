//! The lines of a table with a new size: each point stands as far from the row edge and the column edge it stood at as before, so that an end reaches past a corner by as much as it did, whatever a
//! scaling made of the distance.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, MemberMark, RowKey, Shape, ShapeRef, TableMark, Value};

use super::columns;
use super::geometry::{Grid, moved_edge, number};
use crate::draw::{Problem, shape_mut};

/// The column edges from the left and the row edges from the top of a table's group, with its size.
pub(super) struct Edges {
    across: Vec<f64>,
    down: Vec<f64>,
    width: f64,
    height: f64,
}

impl Edges {
    /// The edges of the table's group `group`, whose mark is `mark`.
    pub(super) fn of(group: &Shape, mark: &TableMark) -> Edges {
        let across = columns::edges(group, mark);
        let down = Grid::of(group, mark).edges().to_vec();
        Edges { across, down, width: number(group, "Width"), height: number(group, "Height") }
    }
}

/// Puts each point of the lines of the table at `table` as far from the edges `new` as the same point of `was`, the table's group before the edit, was from the edges `old`.
pub(super) fn keep_distance(next: &mut Document, table: &ShapeRef, was: &Shape, old: &Edges, new: &Edges) -> Result<(), Problem> {
    let page = match table.owner {
        diacraft_doc::Owner::Page(page) => page,
        diacraft_doc::Owner::Master(_) => return Ok(()),
    };
    let before: HashMap<u32, &Arc<Shape>> = was.children.iter().map(|member| (member.id, member)).collect();
    let group = shape_mut(next, page, &table.path).ok_or_else(|| Problem::failed("the table is gone"))?;
    for at in 0..group.children.len() {
        let Some(member) = group.children.get_mut(at) else { continue };
        if !matches!(member.ext.get().and_then(|data| MemberMark::of(&data.odf)), Some(MemberMark::Lines)) {
            continue;
        }
        let Some(old_member) = before.get(&member.id) else { continue };
        let points = moved_points(old_member, old, new);
        let sheet = Arc::make_mut(&mut Arc::make_mut(member).sheet);
        for (addr, cell) in points {
            let _ = sheet.set_cell(&addr, cell);
        }
    }
    Ok(())
}

/// The points of the lines `member`, which spans its group, at their places in a group of the edges `new`: each cell with the address to put it at.
fn moved_points(member: &Shape, old: &Edges, new: &Edges) -> Vec<(CellAddr, Cell)> {
    let share = |at: f64, size: f64| if size > 0.0 { at / size } else { 0.0 };
    let mut points = Vec::new();
    for section in member.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry") {
        for row in &section.rows {
            let Some(ix) = row.ix else { continue };
            let mut put = |name: &str, place: &dyn Fn(f64) -> f64| {
                let Some(cell) = row.cells.get(name) else { return };
                let Some(value) = cell.value.as_ref().and_then(Value::number) else { return };
                let mut cell = cell.clone();
                cell.value = Some(Value::number9(place(value)));
                points.push((CellAddr::in_row("Geometry", section.ix, RowKey::Ix(ix), name), cell));
            };
            put("X", &|x| share(moved_edge(&old.across, &new.across, x * old.width), new.width));
            put("Y", &|y| 1.0 - share(moved_edge(&old.down, &new.down, (1.0 - y) * old.height), new.height));
        }
    }
    points
}
