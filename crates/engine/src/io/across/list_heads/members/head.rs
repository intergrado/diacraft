//! The box of the title of a shape, and the member that has it.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Links, RowKey, Shape, ShapeRef, ShapeType, SheetRef, Value};

use super::super::{EDGE, HEADING, STRUCTURE};
use crate::draw::Reader;
use crate::stencil::container::Side;
use crate::stencil::{length_formula, plain, text_cell};

/// Two lengths closer than this are the same: another program rounds what it writes.
const SAME: f64 = 1.0e-6;

/// What says how high the box of a title at the top is.
#[derive(Clone, Copy, Debug)]
pub(super) enum Tall {
    /// `User.HdrHgt` of the shape.
    Row,
    /// This many inches on the paper, on the scale of the drop.
    Inches(&'static str),
    /// The block of the shape's own words: the title ends where it does. One that stands on the box, as a package's tab does, is the title's box as it is.
    Words,
}

/// The box of the title of a shape: the cells of the member that has it, and the edge of it that faces the inside.
pub(super) struct Head {
    /// The `ID` of the shape, which the formulas name.
    id: u32,
    cells: [(&'static str, Cell); 7],
    edge: &'static str,
}

impl Head {
    /// The box of the title of the shape `id` at `at`, on `side`. One that is not at the top is where the block of its words is, a quarter turned at the left and at the right.
    pub(super) fn of(reader: &Reader<'_>, at: &ShapeRef, id: u32, (tall, side): (Tall, Side)) -> Head {
        let sheet = SheetRef::Shape(at.clone());
        let own = |formula: &str| formula.replace('#', &format!("Sheet.{id}!"));
        let number = |cell: &str| reader.number(&sheet, cell);
        let (wide, high) = (number("Width"), number("Height"));
        let (pin_x, pin_y, half) = (number("TxtPinX"), number("TxtPinY"), number("TxtLocPinY"));
        let factor = number("DropOnPageScale");
        // A block that stands on the box and not in it.
        let above = side == Side::Top && matches!(tall, Tall::Words) && pin_y - half >= high - SAME;
        let row = || reader.addr_number(&sheet, &CellAddr::in_row("User", None, RowKey::name("HdrHgt"), "Value"));
        // The formula of the box's depth from its side to the inside, and its value.
        let within = |formula: &str, extent: &str| format!("MAX(0,MIN(#{extent},{formula}))");
        let (depth, deep) = match (side, tall) {
            (Side::Top, Tall::Row) => ("#User.HdrHgt".to_owned(), row()),
            (Side::Top, Tall::Inches(inches)) => (
                format!("{inches}*IF(#DropOnPageScale>0,#DropOnPageScale,1)"),
                inches.parse::<f64>().unwrap_or(0.0) * if factor > 0.0 { factor } else { 1.0 },
            ),
            (Side::Top, Tall::Words) if above => ("#TxtHeight".to_owned(), number("TxtHeight").max(0.0)),
            (Side::Top, Tall::Words) => (within("#Height-#TxtPinY+#TxtLocPinY", "Height"), (high - pin_y + half).clamp(0.0, high.max(0.0))),
            (Side::Bottom, _) => {
                (within("#TxtPinY-#TxtLocPinY+#TxtHeight", "Height"), (pin_y - half + number("TxtHeight")).clamp(0.0, high.max(0.0)))
            }
            (Side::Left, _) => (within("#TxtPinX+#TxtLocPinY", "Width"), (pin_x + half).clamp(0.0, wide.max(0.0))),
            (Side::Right, _) => (within("#Width-#TxtPinX+#TxtLocPinY", "Width"), (wide - pin_x + half).clamp(0.0, wide.max(0.0))),
        };
        let ((x, y), (width, height), (w, h), edge) = match side {
            Side::Top if above => (("#Width*0.5", "#Height+Height*0.5"), ("#Width*1", depth.as_str()), (wide, deep), "Bottom"),
            Side::Top => (("#Width*0.5", "#Height-Height*0.5"), ("#Width*1", depth.as_str()), (wide, deep), "Bottom"),
            Side::Bottom => (("#Width*0.5", "Height*0.5"), ("#Width*1", depth.as_str()), (wide, deep), "Top"),
            Side::Left => (("Width*0.5", "#Height*0.5"), (depth.as_str(), "#Height*1"), (deep, high), "Right"),
            Side::Right => (("#Width-Width*0.5", "#Height*0.5"), (depth.as_str(), "#Height*1"), (deep, high), "Left"),
        };
        let across = if side == Side::Right { wide - w / 2.0 } else { w / 2.0 };
        let up = match side {
            Side::Top if above => high + h / 2.0,
            Side::Top => high - h / 2.0,
            _ => h / 2.0,
        };
        Head {
            id,
            cells: [
                ("PinX", length_formula(&own(x), across)),
                ("PinY", length_formula(&own(y), up)),
                ("Width", length_formula(&own(width), w)),
                ("Height", length_formula(&own(height), h)),
                ("LocPinX", length_formula("Width*0.5", w / 2.0)),
                ("LocPinY", length_formula("Height*0.5", h / 2.0)),
                ("Angle", plain(0.0)),
            ],
            edge,
        }
    }

    /// The member `id` that has the box. One that is `named` stands for that member of the master of its shape.
    pub(super) fn member(&self, id: u32, named: Option<u32>) -> Shape {
        let mut member = Shape::new(id);
        member.kind = ShapeType::Shape;
        member.master_shape = named;
        let sheet = Arc::make_mut(&mut member.sheet);
        if named.is_none() {
            sheet.links = Links { line: Some(0), fill: Some(0), text: Some(0) };
        }
        for (name, cell) in &self.cells {
            sheet.cells.put(name, cell.clone());
        }
        for (name, value) in [("FillPattern", 0.0), ("LinePattern", 0.0), ("ObjType", 4.0)] {
            sheet.cells.put(name, plain(value));
        }
        for (row, word) in [(STRUCTURE, HEADING), (EDGE, self.edge)] {
            // (The address of a cell of a row is one the sheet takes.)
            let _ = sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name(row), "Value"), text_cell(word));
        }
        member
    }

    /// Whether `member` has the box. `by_master` is the member of the master that it stands for, in the shape of that number: a cell that the member does not hold is that one's, and with the same formula it
    /// follows its own shape. (A program that saves a file leaves out what a member inherits.)
    pub(super) fn is_at(&self, member: &Shape, by_master: Option<(&Shape, u32)>) -> bool {
        let number = |cell: Option<&Cell>| cell.and_then(|cell| cell.value.as_ref()).and_then(Value::number);
        let formula = |cell: &Cell, group: u32| cell.formula.text().map(|text| text.replace(&format!("Sheet.{group}!"), "Sheet.0!"));
        self.cells.iter().all(|(name, wanted)| {
            let own = member.sheet.cell(name).filter(|cell| cell.value.is_some());
            let theirs = by_master.filter(|_| own.is_none()).and_then(|(held, group)| Some((held.sheet.cell(name)?, group)));
            if theirs.is_some_and(|(cell, group)| cell.formula.text().is_some() && formula(cell, group) == formula(wanted, self.id)) {
                return true;
            }
            match (number(own.or(theirs.map(|(cell, _)| cell))), number(Some(wanted))) {
                (Some(held), Some(wanted)) => (held - wanted).abs() <= SAME * wanted.abs().max(1.0),
                _ => false,
            }
        })
    }
}
