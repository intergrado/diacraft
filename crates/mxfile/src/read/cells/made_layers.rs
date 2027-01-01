//! The layers the reader makes. A page's root cell is the one with no parent, whatever its id, and its children are its layers. Some programs write
//! their shapes right below the root, with no layer between them, and draw.io shows them. So each run of such shapes and connectors hangs from a layer of its own, in the place the
//! run has among the root's children, so that they are drawn in the order of the file. The made layer has no name, as draw.io's first layer has none, and the runs of one page are one
//! layer: the later ones have the first one's id with `_2`, `_3` and so on, as the parts of a layer have.

use std::collections::HashMap;

use super::{Cell, CellId, Forest};

impl Cell {
    /// Whether the cell is drawn: a vertex or an edge that has a geometry. Below the root, such a cell is a shape or a connector and not a layer.
    pub(super) fn is_drawn(&self) -> bool {
        (self.vertex || self.edge) && self.geometry.is_some()
    }
}

/// Hangs each run of the root's drawn children on a layer of its own making, appended to `cells` and `ids`, and returns how many were made. The id of a made layer is one no cell of the
/// page has, nor can have: it begins with one more `U+0001` than any id does.
pub(super) fn make(cells: &mut Vec<Cell>, forest: &mut Forest, root: usize, ids: &mut HashMap<String, CellId>) -> usize {
    let made = forest.add_layers(root, |i| cells.get(i).is_some_and(Cell::is_drawn));
    if made == 0 {
        return 0;
    }
    let taken = cells.iter().map(|c| c.id.chars().take_while(|c| *c == '\u{1}').count()).max().unwrap_or(0);
    let base = format!("{}layer", "\u{1}".repeat(taken + 1));
    for n in 0..made {
        let mut cell = Cell::blank();
        cell.id = if n == 0 { base.clone() } else { format!("{base}_{}", n + 1) };
        cell.made = true;
        if let Some(at) = CellId::at(cells.len()) {
            ids.insert(cell.id.clone(), at);
        }
        cells.push(cell);
    }
    made
}
