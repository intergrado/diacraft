//! **Where the name of a figure stands that hangs under it** (M5 and M5): the top of its text block is on the lower edge of the figure at every size, and its
//! lengths are on paper the same at every size and on every page. The block of an event, a data object and a message is as wide and as high as the words. That of a gateway is 0.8333 by 0.5625 inch,
//! with the words at its top.
//!
//! The block is that of the member that holds the name and, in the same way, that of the group, which shows where the name is. A message is one shape, which holds its own name.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Shape, Value};

use crate::stencil::build::{put_cell, put_shape_cell};
use crate::stencil::group_master::{Factor, drop_factor};
use crate::stencil::{number_text, plain};

/// The masters whose block is as large as their words.
const WORD_SIZED: [&str; 5] = ["bpmn.start-event", "bpmn.intermediate-event", "bpmn.end-event", "bpmn.data-object", "bpmn.message"];

const GATEWAY: &str = "bpmn.gateway";

/// The one master whose margins stay those of every text block.
const MESSAGE: &str = "bpmn.message";

/// The width of the block of a name that has no words yet, in inches on paper: the room to type in.
const TYPING_WIDTH: f64 = 1.0;

/// The width and the height of the block of a gateway's name, in inches on paper.
const GATEWAY_BLOCK: (f64, f64) = (0.8333, 0.5625);

/// The margins of the block, in points.
const MARGIN_PT: f64 = 2.0;

/// Writes the block of the name of the master `id`, for the master whose name hangs under its figure.
pub(super) fn finish(id: &str, shape: &mut Shape) {
    if id != GATEWAY && !WORD_SIZED.contains(&id) {
        return;
    }
    for (name, cell) in cells(id, Factor::Shape) {
        put_shape_cell(shape, &CellAddr::direct(name), cell);
    }
    let Some(label) = shape.children.len().checked_sub(1).and_then(|last| shape.children.get_mut(last)) else { return };
    let sheet = Arc::make_mut(&mut Arc::make_mut(label).sheet);
    for (name, cell) in cells(id, Factor::Group) {
        put_cell(sheet, &CellAddr::direct(name), cell);
    }
}

/// The cells of the block on a shape that reads its drop scale as `of` says.
fn cells(id: &str, of: Factor) -> Vec<(&'static str, Cell)> {
    let factor = drop_factor(of);
    let on_paper = |length: f64| format!("{}*{factor}", number_text(length));
    let (width, height) = if id == GATEWAY {
        (on_paper(GATEWAY_BLOCK.0), on_paper(GATEWAY_BLOCK.1))
    } else {
        let room = on_paper(TYPING_WIDTH);
        (format!("IF(STRSAME(SHAPETEXT(TheText),\"\"),{room},TEXTWIDTH(TheText))"), "TEXTHEIGHT(TheText,TxtWidth)".to_owned())
    };
    let mut block =
        vec![("TxtPinY", formula("Height*0")), ("TxtLocPinY", formula("TxtHeight")), ("TxtWidth", formula(&width)), ("TxtHeight", formula(&height))];
    if id != MESSAGE {
        let margin = Cell::constant(Value::from_text(&number_text(MARGIN_PT / 72.0))).with_unit("PT");
        block.extend(["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"].map(|name| (name, margin.clone())));
    }
    if id == GATEWAY {
        block.push(("VerticalAlign", plain(0.0)));
    }
    block
}

fn formula(text: &str) -> Cell {
    Cell::with_formula(text, None).with_unit("IN")
}
