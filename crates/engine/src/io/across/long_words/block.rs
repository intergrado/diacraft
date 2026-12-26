//! The cells that make a label's block wider, put on a shape and read back from one.

use diacraft_doc::{Cell, CellAddr, FormulaSlot, Shape};

use super::formats::{CELLS, Own, Side, is_in_the_middle, length, pins_of_the_box};

/// The cells of a wider block. None for a label that has no word longer than its block.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Block(Vec<(&'static str, Cell)>);

/// What a wider block is made from.
pub(super) struct Wider<'a> {
    pub own: &'a Own,
    /// The formula and the value of `TxtWidth`.
    pub formula: String,
    pub width: f64,
    /// How wide the label's own block is.
    pub was: f64,
    pub side: Side,
    /// The block is the shape's own box: not turned, not mirrored, and with no pin cell.
    pub is_the_box: bool,
    /// How wide the shape is.
    pub shape_width: f64,
}

impl Block {
    /// The cells of `wider` for `shape`.
    pub(super) fn of(shape: &Shape, wider: &Wider<'_>) -> Block {
        let &Wider { own, ref formula, width, was, side, is_the_box, shape_width } = wider;
        let mut cells = vec![("TxtWidth", length(shape, "TxtWidth", formula, width))];
        let pin = match side {
            Side::Left => was * 0.5,
            Side::Middle => width * 0.5,
            Side::Right => width - was * 0.5,
        };
        match pins_of_the_box(side).filter(|_| is_the_box) {
            Some((on_shape, in_block)) => {
                let (at, own_pin) = if side == Side::Right { (shape_width, width) } else { (0.0, 0.0) };
                cells.push(("TxtPinX", length(shape, "TxtPinX", on_shape, at)));
                cells.push(("TxtLocPinX", length(shape, "TxtLocPinX", in_block, own_pin)));
            }
            // The middle of a wider block is said as that of the label's own, by the cell as it is written or by none. A pin that is not in the middle is a person's.
            None if side == Side::Middle => {
                let own_pin = shape.sheet.cell("TxtLocPinX").and_then(|cell| cell.formula.text());
                if let Some(text) = own_pin.filter(|text| is_in_the_middle(text)) {
                    cells.push(("TxtLocPinX", length(shape, "TxtLocPinX", text, pin)));
                }
            }
            None => cells.push(("TxtLocPinX", length(shape, "TxtLocPinX", &own.pin(side), pin))),
        }
        Block(cells)
    }

    /// These cells with the pin in the block that `shape` takes from its master, at the middle of a block `width` wide: the formula stays the master's, and its value is of the shape's own width.
    pub(super) fn with_the_masters_pin(mut self, shape: &Shape, width: f64) -> Block {
        self.0.push(("TxtLocPinX", Cell { formula: FormulaSlot::Inherit, ..length(shape, "TxtLocPinX", "", width * 0.5) }));
        self
    }

    /// The cells of the wider block that `held`, a shape of a file, has.
    pub(super) fn held_by(held: &Shape) -> Block {
        Block(CELLS.into_iter().filter_map(|name| Some((name, held.sheet.cell(name)?.clone()))).collect())
    }

    /// `shape` with these cells; `None` when there are none, or its sheet has no place for them.
    pub(super) fn put_on(self, shape: &Shape) -> Option<Shape> {
        if self.0.is_empty() {
            return None;
        }
        let mut own = shape.clone();
        let mut sheet = own.counted_sheet();
        for (name, cell) in self.0 {
            sheet.set_cell(&CellAddr::direct(name), cell).ok()?;
        }
        Some(own)
    }
}
