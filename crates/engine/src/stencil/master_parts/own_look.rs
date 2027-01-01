//! The masters whose look a theme leaves alone, as their specs have it (M13): signs and map marks as a whole, the markings of a car park in part.
//!
//! **A sign or a map mark stays as it is drawn.** It says so with the cells of the theme itself, on its shape and on every member (`docs/commands/themes.md`): it selects no theme (0 in
//! the five scheme cells and the two of the variant), and the locks of the colours and of the effects keep these numbers when a page takes a theme. So its fill, its lines, its corners, its shadow and its
//! gradient are those of no theme, whichever variant the page has. Whole stencils do so ([`STENCILS`]), so that no mark of one looks unlike its neighbours.
//!
//! **A marking of Parking and Roads keeps the colours that its row does not name**: its words follow the theme, so it holds a colour of its own for its lines, and for its fill where that stays too.
//!
//! A colour that a person gives either is a cell of its own and is kept.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Cells, Shape};

use super::solid::stay_white;
use crate::stencil::{plain, put};

/// The stencils whose masters all stay as they are drawn, as the ids of their masters begin.
const STENCILS: [&str; 5] = ["directional-map-3d", "metro-shapes", "road-shapes", "symbols", "transportation-shapes"];

/// The masters of other stencils that do.
const MASTERS: [&str; 10] = [
    "landmark-shapes.scale",
    "recreation-shapes.boat-launch",
    "recreation-shapes.downhill-skiing",
    "recreation-shapes.hiking",
    "recreation-shapes.horseback-riding",
    "recreation-shapes.kayaking",
    "recreation-shapes.skating",
    "recreation-shapes.snowboarding",
    "recreation-shapes.volleyball",
    "ui-cursors.background",
];

/// The locks that they hold.
const LOCKS: [&str; 2] = ["LockThemeColors", "LockThemeEffects"];

/// The cells that select a theme and its variant.
const SELECTORS: [&str; 7] =
    ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex", "VariationColorIndex", "VariationStyleIndex"];

/// The two stencils of Parking and Roads.
const PARKING: [&str; 2] = ["parking-roads", "parking-roads-classic"];

/// The hatched one among the markings below: its fill has the two colours of its hatch, so only its lines need keeping.
const HATCHED_ISLAND: &str = "parking-roads.end-island-2";

/// Their markings whose lines and fill a theme leaves alone, but for the hatched island.
const LINES_AND_FILL: [&str; 7] =
    ["end-island-2", "parking-stall-1", "parking-stall-2", "parking-strip-1", "parking-strip-2", "radial-strip-1", "radial-strip-2"];

/// Their markings whose lines a theme leaves alone, and whose fill, where they have one, follows it or has colours of its own.
const LINES: [&str; 7] = ["corner-curb-1", "corner-curb-2", "corner-curb-3", "curb-with-ramp", "end-island-1", "intersection", "wrap-around-island"];

/// Has the master `id` keep what its spec says a theme leaves alone.
pub(super) fn keep(id: &str, shape: &mut Shape) {
    let Some((stencil, name)) = id.split_once('.') else { return };
    if STENCILS.contains(&stencil) || MASTERS.contains(&id) {
        each(shape, &select_no_theme);
    } else if PARKING.contains(&stencil) && LINES_AND_FILL.contains(&name) && id != HATCHED_ISLAND {
        each(shape, &|cells| {
            own_line(cells);
            stay_white(cells);
        });
    } else if PARKING.contains(&stencil) && (LINES.contains(&name) || id == HATCHED_ISLAND) {
        each(shape, &own_line);
    }
}

/// Writes on `shape` and on its members, to any depth: a member that says nothing itself reads the page's theme, since a group hands down no 0.
fn each(shape: &mut Shape, write: &dyn Fn(&mut Cells)) {
    write(&mut Arc::make_mut(&mut shape.sheet).cells);
    for at in 0..shape.children.len() {
        if let Some(member) = shape.children.get_mut(at) {
            each(Arc::make_mut(member), write);
        }
    }
}

fn select_no_theme(cells: &mut Cells) {
    for (names, number) in [(&LOCKS[..], 1.0), (&SELECTORS[..], 0.0)] {
        for name in names {
            put(cells, name, plain(number));
        }
    }
}

/// Black lines under every theme, on a shape that does not name a colour of its own (the yellow of a curb's stripe).
fn own_line(cells: &mut Cells) {
    let named = cells.get(&CellName::new("LineColor")).and_then(|cell| cell.formula.text()).is_some_and(|text| text.starts_with("RGB("));
    if !named {
        put(cells, "LineColor", Cell::with_formula("RGB(0,0,0)", None));
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/master_parts/own_look/tests.rs"]
mod tests;
