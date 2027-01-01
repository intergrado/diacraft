//! A page of many boxes joined by connectors, made of copies of a page of a few.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Connect, Connects, Document, FormulaSlot, Shape, Value as Held};

/// The room between two blocks, in inches.
const ROOM: f64 = 2.0;

/// `block`, a drawing of one page of `size` boxes (the shapes that `is_box` says are) with the connectors between them, with so many copies of them above each other that the page holds `count`
/// boxes: the last copy holds the first of them that are wanted, and the connectors between those.
pub(super) fn in_blocks(block: &Document, size: usize, count: usize, is_box: fn(&Shape) -> bool) -> Document {
    let mut doc = block.clone();
    let page = Arc::make_mut(doc.pages.get_mut(0).expect("a page"));
    let (shapes, connects) = (page.shapes.clone(), page.connects.clone());
    let edge = |shape: &Shape, side: f64| read(shape, "PinY") + side * read(shape, "Height");
    let boxes = || shapes.iter().filter(|shape| is_box(shape));
    let (low, high) = boxes().fold((f64::MAX, f64::MIN), |(low, high), one| (low.min(edge(one, -0.5)), high.max(edge(one, 0.5))));
    let (rise, ids) = (high - low + ROOM, shapes.iter().map(|shape| highest_id(shape)).max().unwrap_or(0));
    let mut rows: Vec<Connect> = connects.iter().cloned().collect();
    for n in 1..count.div_ceil(size) {
        let wanted: HashSet<u32> = boxes().take(count - n * size).map(|one| one.id).collect();
        let lost: HashSet<u32> = connects.iter().filter(|row| !wanted.contains(&row.to_sheet)).map(|row| row.from_sheet).collect();
        let by = u32::try_from(n).expect("a block") * ids;
        for shape in shapes.iter().filter(|shape| if is_box(shape) { wanted.contains(&shape.id) } else { !lost.contains(&shape.id) }) {
            let mut copy = Shape::clone(shape);
            renumber(&mut copy, by);
            for name in ["PinY", "BeginY", "EndY"] {
                raise(&mut copy, name, n as f64 * rise);
            }
            page.shapes.push(Arc::new(copy));
        }
        let kept = connects.iter().filter(|row| !lost.contains(&row.from_sheet));
        rows.extend(kept.map(|row| Connect { from_sheet: row.from_sheet + by, to_sheet: row.to_sheet + by, ..row.clone() }));
    }
    page.connects = Connects::from_vec(rows);
    doc
}

fn highest_id(shape: &Shape) -> u32 {
    shape.children.iter().map(|member| highest_id(member)).fold(shape.id, u32::max)
}

/// The number in a cell directly under the shape; 0 when it holds none.
fn read(shape: &Shape, name: &str) -> f64 {
    shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(Held::number).unwrap_or(0.0)
}

/// Adds `by` to the number in a cell directly under the shape, if the shape holds one.
fn raise(shape: &mut Shape, name: &str, by: f64) {
    let number = read(shape, name) + by;
    if shape.sheet.cell(name).is_some_and(|cell| cell.value.is_some())
        && let Some(cell) = Arc::make_mut(&mut shape.sheet).cells.get_mut(&CellName::new(name))
    {
        cell.value = Held::from_number(number);
    }
}

/// Adds `by` to the `ID` of the shape and of every shape in it, and to those that the formulas in the cells directly under it name.
fn renumber(shape: &mut Shape, by: u32) {
    shape.id += by;
    let naming: Vec<(CellName, Cell)> = shape
        .sheet
        .cells
        .iter()
        .filter_map(|(name, cell)| match &cell.formula {
            FormulaSlot::Local(formula) if formula.source.contains("Sheet.") => {
                let mut renamed = Cell::with_formula(&renumbered(&formula.source, by), cell.value.clone());
                renamed.unit = cell.unit.clone();
                Some((name.clone(), renamed))
            }
            _ => None,
        })
        .collect();
    if !naming.is_empty() {
        let sheet = Arc::make_mut(&mut shape.sheet);
        for (name, cell) in naming {
            sheet.cells.insert(name, cell);
        }
    }
    for at in 0..shape.children.len() {
        renumber(Arc::make_mut(shape.children.get_mut(at).expect("a member")), by);
    }
}

/// The text of a formula with `by` added to the number of each `Sheet.<number>`.
fn renumbered(source: &str, by: u32) -> String {
    let mut parts = source.split("Sheet.");
    let mut text = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let digits = part.len() - part.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let id: u32 = part[..digits].parse().expect("the ID of a shape");
        write!(text, "Sheet.{}{}", id + by, &part[digits..]).expect("a write to a text");
    }
    text
}
