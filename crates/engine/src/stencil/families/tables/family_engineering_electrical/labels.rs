//! **The names of the Inductor and the Fuse, kept clear of their figures**: the Inductor's rises as far as the highest part that shows above its turns, and both keep the gap
//! to their figures that a square box has, in a flatter box too; the Fuse's stays beside its case in a box lower than its pin. A plain drop on a metric page leaves both
//! where they stand.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Shape};

use super::coil;
use super::look::Ee;
use crate::stencil::MASTER_SHAPE_ID;
use crate::stencil::build::put_cell as put;
use crate::stencil::family_general::figure::mm_member;

/// The member of a group that holds the master's words (`look.rs`).
const TEXT: &str = "Text";
/// The gaps of a square box of 13 mm: the Inductor's, from the top of its turns to its name's pin, and the Fuse's, from the right side of its case to the middle of its name.
const INDUCTOR_GAP_MM: f64 = 5.2;
const FUSE_GAP_MM: f64 = 4.329;
/// Where a drop holds the two names, as their handles write it: a fixed length past the box, not a share of it, over the top of the Inductor's and inside the right side of the
/// Fuse's. A flat box has to be measured from there.
const INDUCTOR_OVER_MM: f64 = 0.52;
const FUSE_INSIDE_MM: f64 = 0.585;
/// How high a drop holds the pin of the Fuse's name, whose block hangs from it: the middle of a 13 mm box, a fixed length too.
const FUSE_PIN_MM: f64 = 6.5;

/// Moves the name of the part of `ee` on `shape` clear of its figure.
pub(super) fn clear(ee: &Ee, shape: &mut Shape) {
    match ee.facts.id {
        "ee-fundamental-items.inductor" => {
            // The name stands just over the box, and higher in a box so flat that its turns come nearer to it than on a square one.
            let (top, gap, over) = (coil::turns_top(), mm_member(INDUCTOR_GAP_MM), mm_member(INDUCTOR_OVER_MM));
            add(shape, "TxtPinY", &format!("MAX(0,{top}+{gap}-(Height+{over}))+{}", coil::rise()));
        }
        // The case is the drawing's, a share of the width (0.622 to its right side).
        "ee-switches-relays.fuse" => {
            let (gap, inside) = (mm_member(FUSE_GAP_MM), mm_member(FUSE_INSIDE_MM));
            add(shape, "TxtPinX", &format!("MAX(0,{gap}-(Width-{inside}-Width*0.622))"));
            // In a box too low for that pin, the middle of the name comes down to the middle of the case, which is the middle of the box.
            add(shape, "TxtPinY", &format!("MIN(0,Height*0.5+TxtHeight*0.5-{})", mm_member(FUSE_PIN_MM)));
        }
        _ => {}
    }
}

/// Adds `more` to the formula of the cell `name` of the member that holds the words.
fn add(shape: &mut Shape, name: &str, more: &str) {
    let Some(at) = shape.children.iter().position(|member| member.name.as_deref() == Some(TEXT)) else {
        log::warn!("the part has no member {TEXT} for its name");
        return;
    };
    let Some(member) = shape.children.get_mut(at) else { return };
    let sheet = Arc::make_mut(&mut Arc::make_mut(member).sheet);
    let Some(held) = sheet.cell(name).and_then(|cell| cell.formula.text()).map(str::to_owned) else {
        log::warn!("the name of the part has no formula in {name}");
        return;
    };
    let group = format!("Sheet.{MASTER_SHAPE_ID}!");
    let more = more.replace("Prop.", &format!("{group}Prop."));
    put(sheet, &CellAddr::direct(name), Cell::with_formula(&format!("{held}+{more}"), None).with_unit("IN"));
}
