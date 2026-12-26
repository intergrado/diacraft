//! **The master's own drawing under a figure that follows a datum or a menu** (`assets/stencil-art/`): each path of the drawing is a section as the file has it,
//! hidden while its formula says, and the builder draws what the drawing does not hold, its other states.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Section, Shape, Value};

use super::kit::{Cv, P};
use super::look::Ee;
use crate::stencil::art::{self, Area, Ink};
use crate::stencil::build::put_cell as put;
use crate::stencil::number_text;

/// The member of a group that holds the figure (`look.rs`).
const FIGURE: &str = "Figure";

/// The place `(x, y)` of a drawing whose view box is `view` wide and high, in the canvas's millimetres: the file counts `y` downward, the canvas upward.
pub(in crate::stencil) fn at(c: &Cv, view: (f64, f64), (x, y): (f64, f64)) -> P {
    (x / view.0 * c.w, (1.0 - y / view.1) * c.h)
}

/// Lays the drawing of the master on `shape`, or on its `Figure` member where it is a group: the paths at the places of `hidden` are hidden while their formulas are true.
pub(super) fn lay(ee: &Ee, hidden: &[(usize, String)], shape: &mut Shape) {
    let Some(drawing) = art::of(ee.facts.id) else {
        log::warn!("the master {} has no drawing to lay", ee.facts.id);
        return;
    };
    let target = if ee.group() {
        let Some(figure) = shape.children.iter().position(|member| member.name.as_deref() == Some(FIGURE)) else {
            log::warn!("the master {} has no member {FIGURE} for its drawing", ee.facts.id);
            return;
        };
        let Some(member) = shape.children.get_mut(figure) else { return };
        Arc::make_mut(member)
    } else {
        shape
    };
    let sheet = Arc::make_mut(&mut target.sheet);
    let first = sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").count();
    let sections = art::lines_in(drawing, Area { x: 0.0, y: 0.0, w: 1.0, h: 1.0 }, u32::try_from(first).unwrap_or(0));
    let paths = drawing.layers.iter().flat_map(|layer| layer.paths.iter().map(move |path| (layer.fill == Some(Ink::Line) && path.fill, path.at)));
    let mut solid = false;
    for (mut section, (filled, place)) in sections.into_iter().zip(paths) {
        if filled {
            solid = true;
            flag(&mut section, "NoFill", number(0.0));
        }
        if let Some((_, formula)) = hidden.iter().find(|(at, _)| *at == place) {
            flag(&mut section, "NoShow", Cell::with_formula(formula, None));
        }
        sheet.push_section(Arc::new(section));
    }
    if solid {
        put(sheet, &CellAddr::direct("FillPattern"), number(1.0));
    }
}

/// Sets a flag cell of a `Geometry` section.
fn flag(section: &mut Section, name: &str, cell: Cell) {
    section.cells.insert(CellName::new(name), cell);
}

/// A cell of a plain number.
fn number(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}
