//! A master whose box is never lower than its words need at their width: on a page to scale the words, whose size is one on paper, are larger in drawing units than the box, and a
//! Note of UML whose height is a length on paper takes more for more words.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, FormulaSlot, Shape, Value};

use crate::stencil::build::put_cell;
use crate::stencil::group_master::{Factor, drop_factor, member_id};
use crate::stencil::number_text;

/// The most height the bound lets through: more than any page.
const MOST: &str = "1000000 in";

/// What the words of a shape need at its width, nought while there are none: a box that is dropped without words keeps its height on every page.
const OWN: &str = "IF(STRSAME(SHAPETEXT(TheText),\"\"),0,TEXTHEIGHT(TheText,Width))";

/// Millimetres in an inch.
const MM_PER_INCH: f64 = 25.4;

/// The masters whose box follows their words.
const MASTERS: [(&str, Words); 10] = [
    ("idef0.activity-box", Words::Member { place: 1, share: 0.7 }),
    ("space-plan-resources.asset", Words::Own),
    ("space-plan-resources.computer", Words::Own),
    ("space-plan-resources.person", Words::Own),
    ("space-plan-resources.printer", Words::Own),
    ("uml-activity.note", Words::Own),
    ("uml-class.note", Words::Own),
    ("uml-component.note", Words::Own),
    ("uml-deployment.note", Words::Own),
    ("uml-state.note", Words::Own),
];

/// Where a master's words stand: in the shape itself, or in the member at a place of a group, whose block takes a share of the group's height.
enum Words {
    Own,
    Member { place: usize, share: f64 },
}

/// `shape`, the own shape of the master `id`, with its `Height` as a `BOUND`: its first argument is the height it holds, which a resize writes over, and its least is what its words need
/// at their width. A height in the drawing is written times the factor of a drop: the boxes hold a `LockHeight`, so a drop beyond the range keeps a formula height as it is and the
/// formula has to read the factor itself. As it is for every other master.
pub(crate) fn follow(id: &str, mut shape: Shape) -> Shape {
    let Some((_, words)) = MASTERS.iter().find(|(held, _)| *held == id) else { return shape };
    let need = match words {
        Words::Own => OWN.to_owned(),
        // The name of an Activity box is a field, of which `SHAPETEXT` says nothing: it is measured as it is drawn.
        Words::Member { place, share } => {
            let sheet = format!("Sheet.{}!", member_id(*place));
            format!("TEXTHEIGHT({sheet}TheText,{sheet}Width)/{}", number_text(*share))
        }
    };
    let sheet = Arc::make_mut(&mut shape.sheet);
    let Some((height, unit)) = sheet.cell("Height").and_then(|cell| Some((cell.value.as_ref()?.number()?, cell.unit.clone()))) else { return shape };
    let formula = sheet.cell("Height").and_then(|cell| match &cell.formula {
        FormulaSlot::Local(formula) => Some(formula.source.to_string()),
        _ => None,
    });
    let held = formula.unwrap_or_else(|| {
        let length = match unit.as_deref() {
            Some("MM") => format!("{} mm", number_text(height * MM_PER_INCH)),
            _ => format!("{} in", number_text(height)),
        };
        format!("{length}*{}", drop_factor(Factor::Shape))
    });
    let bound = Cell::with_formula(&format!("BOUND({held},0,FALSE,{need},{MOST})"), Value::from_number(height));
    put_cell(sheet, &CellAddr::direct("Height"), Cell { unit, ..bound });
    shape
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/model/words_height/tests.rs"]
mod tests;
